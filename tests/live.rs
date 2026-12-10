use app::http::handlers::orders;
use app::models::{Charges, DailyPrice, Holding, Order, OrderStatus, Side, Stock, StockKind, User};
use laravel::http::client;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::{Date, date};
use serde_json::Value;

const MONDAY: Date = date(2026, 12, 7);

/// Opens at 100, trades between 95 and 105, and closes at 102.
const TSMC: &str =
    r#""1151207","2330","台積電","30000000","3060000000","100.00","105.00","95.00","102.00","2.0000","10000""#;

fn live() -> Application {
    app::testing::configure().with_env("FUGLE_API_KEY", "test-key").create()
}

fn monday(hour: i8, minute: i8, second: i8) -> laravel::Result<Timestamp> {
    Ok(MONDAY.at(hour, minute, second, 0).in_tz("Asia/Taipei")?.timestamp())
}

fn decimal(text: &str) -> Decimal {
    text.parse().unwrap()
}

fn cost(price: &str, quantity: i64) -> i64 {
    Charges::taiwan(Side::Buy, StockKind::Common, &decimal(price), quantity).cost()
}

fn form(stock: &Stock, side: &str, price: &str, quantity: &str) -> [(&'static str, String); 4] {
    [
        ("stock_id", stock.id.to_string()),
        ("side", side.to_owned()),
        ("price", price.to_owned()),
        ("quantity", quantity.to_owned()),
    ]
}

/// 富果's quote for 2330 at 10:00 on Monday, with sizes in board lots, and `changes` applied.
fn quote(changes: Value) -> Value {
    let mut quote = json!({
        "date": "2026-12-07",
        "symbol": "2330",
        "referencePrice": 100,
        "openPrice": 100,
        "highPrice": 101,
        "lowPrice": 99,
        "lastPrice": 100.5,
        "change": 0.5,
        "changePercent": 0.5,
        "bids": [{ "price": 100, "size": 3 }],
        "asks": [{ "price": 100.5, "size": 2 }],
        "total": { "tradeVolume": 120 },
        "isClose": false,
        "lastUpdated": 1_796_608_800_000_000_i64,
    });

    for (key, value) in changes.as_object().unwrap() {
        quote[key] = value.clone();
    }

    quote
}

/// A minute of 2330's trades on Monday, with its volume counted as 富果 counts it for the market.
fn candle(minute: &str, open: impl Into<f64>, low: impl Into<f64>, high: impl Into<f64>, volume: i64) -> Value {
    let open = open.into();

    json!({
        "date": format!("2026-12-07T{minute}:00.000+08:00"),
        "open": open,
        "high": high.into(),
        "low": low.into(),
        "close": open,
        "volume": volume,
        "average": open,
    })
}

fn candles(data: &[Value]) -> Value {
    json!({ "date": "2026-12-07", "symbol": "2330", "timeframe": "1", "data": data })
}

fn price_file(rows: &[&str]) -> String {
    let header = "日期,證券代號,證券名稱,成交股數,成交金額,開盤價,最高價,最低價,收盤價,漲跌價差,成交筆數";

    format!("{header}\r\n{}\r\n", rows.join("\r\n"))
}

#[laravel::test(app = live)]
async fn a_board_lot_buy_takes_the_asks_it_needs_at_once(app: Application) -> laravel::Result<()> {
    let mut user = User::factory().create().await?;
    let stock = create!(Stock::factory() { code: "2330" }).await?;
    app.travel_to(monday(10, 0, 0)?);

    let http = client::fake()
        .with(
            "intraday/quote/2330",
            quote(json!({
                "asks": [
                    { "price": 100.5, "size": 1 },
                    { "price": 101, "size": 2 },
                    { "price": 101.5, "size": 5 },
                ],
            })),
        )
        .prevent_stray_requests();

    app.post("/orders")
        .acting_as(&user)
        .form(form(&stock, "buy", "101", "2000"))
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("toast", "已成交，成交價 101.00 元。");

    let order = Order::query().first_or_fail().await?;
    assert_eq!(order.status, OrderStatus::Filled);
    assert_eq!(order.filled_price, Some(decimal("101.00")));
    assert_eq!(order.settled_on, Some(MONDAY));

    user.refresh().await?;
    assert_eq!(user.cash, 1_000_000 - cost("101", 2_000));

    let holding = Holding::query()
        .filter(Holding::user_id.eq(user.id))
        .first_or_fail()
        .await?;
    assert_eq!((holding.stock_id, holding.quantity), (stock.id, 2_000));

    http.assert_sent(|request| request.has_header("x-api-key", "test-key"));

    Ok(())
}

#[laravel::test(app = live)]
async fn a_board_lot_sell_takes_the_best_bid_at_once(app: Application) -> laravel::Result<()> {
    let mut user = User::factory().create().await?;
    let stock = create!(Stock::factory() { code: "2330" }).await?;
    create!(Holding::factory() { user: &user, stock: &stock, quantity: 1_000 }).await?;
    app.travel_to(monday(10, 0, 0)?);

    let _http = client::fake()
        .with("intraday/quote/2330", quote(json!({})))
        .prevent_stray_requests();

    app.post("/orders")
        .acting_as(&user)
        .form(form(&stock, "sell", "99.5", "1000"))
        .await
        .assert_redirect_to(route!(orders::index)?);

    let order = Order::query().first_or_fail().await?;
    assert_eq!(order.status, OrderStatus::Filled);
    assert_eq!(order.filled_price, Some(decimal("100.00")));

    user.refresh().await?;
    let proceeds = Charges::taiwan(Side::Sell, StockKind::Common, &decimal("100"), 1_000).proceeds();
    assert_eq!(user.cash, 1_000_000 + proceeds);
    app.assert_database_count("holdings", 0).await;

    Ok(())
}

#[laravel::test(app = live)]
async fn an_order_the_book_cannot_fill_waits_for_trades_at_its_price(app: Application) -> laravel::Result<()> {
    let mut user = User::factory().create().await?;
    let stock = create!(Stock::factory() { code: "2330" }).await?;
    app.travel_to(monday(10, 0, 30)?);

    let _http = client::fake()
        .with("intraday/quote/2330", quote(json!({ "lowPrice": 98 })))
        .with(
            "intraday/candles/2330?timeframe=1",
            client::sequence()
                .push(candles(&[candle("10:00", 98.5, 98, 99, 10)]))
                .push(candles(&[
                    candle("10:00", 98.5, 98, 99, 10),
                    candle("10:01", 99.5, 99.2, 100, 10),
                    candle("10:02", 98.8, 98.5, 99, 10),
                ])),
        )
        .prevent_stray_requests();

    app.post("/orders")
        .acting_as(&user)
        .form(form(&stock, "buy", "99", "1000"))
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("toast", "委託已送出，價格到了就會成交。");

    // The minute that began before the order doesn't count.
    assert_eq!(Order::query().first_or_fail().await?.status, OrderStatus::Pending);

    app.travel_to(monday(10, 3, 0)?);
    app.get("/orders").acting_as(&user).await.assert_ok();

    let order = Order::query().first_or_fail().await?;
    assert_eq!(order.status, OrderStatus::Filled);
    assert_eq!(order.filled_price, Some(decimal("98.80")));

    user.refresh().await?;
    assert_eq!(user.cash, 1_000_000 - cost("98.8", 1_000));

    Ok(())
}

#[laravel::test(app = live)]
async fn orders_placed_before_the_open_trade_from_the_first_minute(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let stock = create!(Stock::factory() { code: "2330" }).await?;
    create!(Holding::factory() { user: &user, stock: &stock, quantity: 1_000 }).await?;
    app.travel_to(monday(8, 0, 0)?);
    create!(Order::factory().sell() {
        user: &user,
        stock: &stock,
        price: decimal("102"),
        trade_date: MONDAY,
    })
    .await?;
    app.travel_to(monday(9, 30, 0)?);

    let _http = client::fake()
        .with("intraday/quote/2330", quote(json!({ "highPrice": 103 })))
        .with(
            "intraday/candles/2330?timeframe=1",
            candles(&[
                candle("09:00", 101, 100.5, 101.5, 30),
                candle("09:01", 101.5, 101, 102.5, 10),
            ]),
        )
        .prevent_stray_requests();

    let proceeds = Charges::taiwan(Side::Sell, StockKind::Common, &decimal("102"), 1_000).proceeds();

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("cash", 1_000_000 + proceeds)
        .has_count("holdings", 0)
        .has_count("orders", 0);

    Ok(())
}

#[laravel::test(app = live)]
async fn a_stock_locked_at_its_upper_limit_all_session_cannot_be_bought(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let stock = create!(Stock::factory() { code: "2330" }).await?;
    app.travel_to(monday(8, 30, 0)?);
    let mut order = create!(Order::factory() {
        user: &user,
        stock: &stock,
        price: decimal("110"),
        reserved: cost("110", 1_000),
        trade_date: MONDAY,
    })
    .await?;
    app.travel_to(monday(10, 0, 0)?);

    let _http = client::fake()
        .with(
            "intraday/quote/2330",
            quote(json!({
                "openPrice": 110,
                "highPrice": 110,
                "lowPrice": 110,
                "lastPrice": 110,
                "change": 10,
                "asks": [],
            })),
        )
        .with(
            "intraday/candles/2330?timeframe=1",
            candles(&[candle("09:00", 110, 110, 110, 500)]),
        )
        .prevent_stray_requests();

    app.get("/orders").acting_as(&user).await.assert_ok();

    order.refresh().await?;
    assert_eq!(order.status, OrderStatus::Pending);

    Ok(())
}

#[laravel::test(app = live)]
async fn odd_lots_wait_for_enough_shares_in_their_own_market(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let stock = create!(Stock::factory() { code: "2330" }).await?;
    app.travel_to(monday(10, 0, 30)?);

    let http = client::fake()
        .with("intraday/quote/2330?type=oddlot", quote(json!({})))
        .with(
            "intraday/candles/2330?timeframe=1&type=oddlot",
            client::sequence()
                .push(candles(&[candle("10:01", 99.5, 99, 100, 60)]))
                .push(candles(&[
                    candle("10:01", 99.5, 99, 100, 60),
                    candle("10:02", 100, 99.5, 100, 40),
                ])),
        )
        .prevent_stray_requests();

    app.post("/orders")
        .acting_as(&user)
        .form(form(&stock, "buy", "100", "100"))
        .await
        .assert_redirect_to(route!(orders::index)?);

    // The odd-lot market matches once a minute, so nothing fills an order the moment it's placed.
    http.assert_nothing_sent();

    app.travel_to(monday(10, 2, 0)?);
    app.get("/orders").acting_as(&user).await.assert_ok();
    assert_eq!(Order::query().first_or_fail().await?.status, OrderStatus::Pending);

    app.travel_to(monday(10, 3, 0)?);
    app.get("/orders").acting_as(&user).await.assert_ok();

    let order = Order::query().first_or_fail().await?;
    assert_eq!(order.status, OrderStatus::Filled);
    assert_eq!(order.filled_price, Some(decimal("99.50")));

    Ok(())
}

#[laravel::test(app = live)]
async fn orders_join_the_session_until_it_closes(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let stock = create!(Stock::factory() { code: "2330" }).await?;
    let http = client::fake().prevent_stray_requests();

    // Before the open and during the closing auction, nothing fills an order the moment it's placed.
    for (placed_at, trade_date) in [
        (monday(8, 59, 59)?, "2026-12-07"),
        (monday(13, 25, 0)?, "2026-12-07"),
        (monday(13, 29, 59)?, "2026-12-07"),
        (monday(13, 30, 0)?, "2026-12-08"),
    ] {
        app.travel_to(placed_at);

        app.post("/orders")
            .acting_as(&user)
            .form(form(&stock, "buy", "100", "1000"))
            .await
            .assert_redirect_to(route!(orders::index)?);

        let order = Order::query().order_by(Order::id.desc()).first_or_fail().await?;
        assert_eq!(order.trade_date.to_string(), trade_date, "placed at {placed_at}");
        assert_eq!(order.status, OrderStatus::Pending);
    }

    http.assert_nothing_sent();

    Ok(())
}

#[laravel::test(app = live)]
async fn a_waiting_order_can_be_cancelled_until_the_close(app: Application) -> laravel::Result<()> {
    let mut user = create!(User::factory() { cash: 0 }).await?;
    let stock = create!(Stock::factory() { code: "2330" }).await?;
    app.travel_to(monday(10, 0, 0)?);
    let mut order = create!(Order::factory() { user: &user, stock: &stock, trade_date: MONDAY }).await?;
    app.travel_to(monday(13, 29, 0)?);

    let _http = client::fake()
        .with("intraday/quote/2330", quote(json!({ "lowPrice": 100.5 })))
        .prevent_stray_requests();

    app.delete(&route!(orders::destroy, &order)?)
        .acting_as(&user)
        .from("/orders")
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("toast", "委託已取消。");

    order.refresh().await?;
    user.refresh().await?;
    assert_eq!(order.status, OrderStatus::Cancelled);
    assert_eq!(user.cash, 100_142);

    Ok(())
}

#[laravel::test(app = live)]
async fn an_order_that_has_traded_cannot_be_cancelled(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let stock = create!(Stock::factory() { code: "2330" }).await?;
    app.travel_to(monday(10, 0, 0)?);
    let mut order = create!(Order::factory() { user: &user, stock: &stock, trade_date: MONDAY }).await?;
    app.travel_to(monday(10, 5, 0)?);

    let _http = client::fake()
        .with("intraday/quote/2330", quote(json!({})))
        .with(
            "intraday/candles/2330?timeframe=1",
            candles(&[candle("10:02", 100, 99.5, 100, 5)]),
        )
        .prevent_stray_requests();

    app.delete(&route!(orders::destroy, &order)?)
        .acting_as(&user)
        .from("/orders")
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("toast", "這筆委託已經成交了。");

    order.refresh().await?;
    assert_eq!(order.status, OrderStatus::Filled);
    assert_eq!(order.filled_price, Some(decimal("100.00")));

    Ok(())
}

#[laravel::test(app = live)]
async fn an_order_is_not_cancelled_while_its_trades_cannot_be_checked(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let stock = create!(Stock::factory() { code: "2330" }).await?;
    app.travel_to(monday(10, 0, 0)?);
    let mut order = create!(Order::factory() { user: &user, stock: &stock, trade_date: MONDAY }).await?;
    app.travel_to(monday(10, 5, 0)?);

    let _http = client::fake().with("intraday/quote/2330", 503).prevent_stray_requests();

    app.delete(&route!(orders::destroy, &order)?)
        .acting_as(&user)
        .from("/orders")
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("toast", "現在查不到即時行情，不知道這筆委託成交了沒有，請稍後再取消。");

    order.refresh().await?;
    assert_eq!(order.status, OrderStatus::Pending);

    Ok(())
}

#[laravel::test(app = live)]
async fn an_order_waits_when_the_quote_cannot_be_fetched(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let stock = create!(Stock::factory() { code: "2330" }).await?;
    app.travel_to(monday(10, 0, 0)?);

    let _http = client::fake()
        .with("intraday/quote/2330", client::failed_connection())
        .prevent_stray_requests();

    app.post("/orders")
        .acting_as(&user)
        .form(form(&stock, "buy", "100", "1000"))
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("toast", "委託已送出，價格到了就會成交。")
        .has_count("orders.data", 1);

    let order = Order::query().first_or_fail().await?;
    assert_eq!((order.status, order.trade_date), (OrderStatus::Pending, MONDAY));

    Ok(())
}

#[laravel::test(app = live)]
async fn the_closing_import_settles_orders_with_the_days_trades_first(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let stock = create!(Stock::factory() { code: "2330" }).await?;
    app.travel_to(monday(10, 0, 0)?);
    let mut order = create!(Order::factory() {
        user: &user,
        stock: &stock,
        price: decimal("99"),
        reserved: cost("99", 1_000),
        trade_date: MONDAY,
    })
    .await?;
    app.travel_to(monday(16, 0, 0)?);

    let _http = client::fake()
        .with("www.twse.com.tw/*", price_file(&[TSMC]))
        .with("intraday/quote/2330", quote(json!({ "lowPrice": 98, "isClose": true })))
        .with(
            "intraday/candles/2330?timeframe=1",
            candles(&[candle("10:01", 98.6, 98.5, 99, 5)]),
        )
        .prevent_stray_requests();

    app.command("prices:import").await.assert_successful();

    // The close of 102 alone wouldn't have filled it.
    order.refresh().await?;
    assert_eq!(order.status, OrderStatus::Filled);
    assert_eq!(order.filled_price, Some(decimal("98.60")));

    Ok(())
}

#[laravel::test(app = live)]
async fn without_the_days_trades_orders_placed_during_the_session_get_the_close(
    app: Application,
) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let stock = create!(Stock::factory() { code: "2330" }).await?;
    let reserved = cost("103", 1_000);
    app.travel_to(monday(8, 0, 0)?);
    let mut before_the_open = create!(Order::factory() {
        user: &user,
        stock: &stock,
        price: decimal("103"),
        reserved,
        trade_date: MONDAY,
    })
    .await?;
    app.travel_to(monday(10, 0, 0)?);
    let mut during_the_session = create!(Order::factory() {
        user: &user,
        stock: &stock,
        price: decimal("103"),
        reserved,
        trade_date: MONDAY,
    })
    .await?;
    app.travel_to(monday(16, 0, 0)?);

    let _http = client::fake()
        .with("www.twse.com.tw/*", price_file(&[TSMC]))
        .with("intraday/quote/2330", 503)
        .prevent_stray_requests();

    app.command("prices:import").await.assert_successful();

    before_the_open.refresh().await?;
    during_the_session.refresh().await?;
    assert_eq!(before_the_open.filled_price, Some(decimal("100.00")));
    assert_eq!(during_the_session.filled_price, Some(decimal("102.00")));

    Ok(())
}

#[laravel::test(app = live)]
async fn the_stock_page_shows_the_live_quote(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    create!(Stock::factory() { code: "2330" }).await?;
    app.travel_to(monday(10, 0, 0)?);

    let _http = client::fake()
        .with("intraday/quote/2330", quote(json!({})))
        .prevent_stray_requests();

    let page = app.get("/stocks/2330").acting_as(&user).await.assert_inertia();

    page.equals("live", true)
        .equals("quote.last_price", "100.5")
        .equals("quote.asks", json!([{ "price": "100.5", "size": 2_000 }]))
        .equals("quote.total.trade_volume", 120_000)
        .equals("quote.last_updated", "2026-12-07T02:00:00Z");

    page.reload_only(&["quote"])
        .await
        .equals("quote.bids", json!([{ "price": "100", "size": 3_000 }]))
        .missing("prices");

    Ok(())
}

#[laravel::test(app = live)]
async fn the_stock_page_loads_the_years_history_after_it_renders(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    create!(Stock::factory() { code: "2330" }).await?;
    app.travel_to(monday(10, 0, 0)?);

    let history = json!({
        "symbol": "2330",
        "timeframe": "D",
        "data": [
            { "date": "2026-12-03", "open": 99, "high": 101, "low": 98.5, "close": 100, "volume": 25_137_280, "change": 1 },
            { "date": "2026-12-04", "open": 100, "high": 100.5, "low": 97, "close": 97.5, "volume": 29_037_807, "change": -2.5 },
        ],
        "sort": "asc",
    });

    let http = client::fake()
        .with("intraday/quote/2330", quote(json!({})))
        .with("historical/candles/2330?*", history)
        .prevent_stray_requests();

    let page = app.get("/stocks/2330").acting_as(&user).await.assert_inertia();

    page.missing("history")
        .deferred("default", &["history"])
        .missing("intraday");

    page.load_deferred_props()
        .await
        .has_count("history", 2)
        .equals("history.1.date", "2026-12-04")
        .equals("history.1.low", "97")
        .equals("history.1.change", "-2.5")
        .equals("history.1.volume", 29_037_807);

    // 富果 refuses a range of a whole year.
    http.assert_sent(|request| {
        request.url().contains("historical/candles/2330?")
            && request.url().contains("from=2025-12-08&to=2026-12-07")
            && request.has_header("x-api-key", "test-key")
    });

    Ok(())
}

#[laravel::test(app = live)]
async fn without_the_history_the_stock_page_keeps_the_imported_prices(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let stock = create!(Stock::factory() { code: "2330" }).await?;
    create!(DailyPrice::factory() { stock: &stock, date: date(2026, 12, 4) }).await?;
    app.travel_to(monday(10, 0, 0)?);

    let _http = client::fake()
        .with("intraday/quote/2330", quote(json!({})))
        .with("historical/candles/2330?*", 503)
        .prevent_stray_requests();

    app.get("/stocks/2330")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("prices", 1)
        .load_deferred_props()
        .await
        .equals("history", Value::Null);

    Ok(())
}

#[laravel::test(app = live)]
async fn a_stock_that_has_not_traded_all_year_has_no_history(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    create!(Stock::factory() { code: "2330" }).await?;
    app.travel_to(monday(10, 0, 0)?);

    let _http = client::fake()
        .with("intraday/quote/2330", quote(json!({})))
        .with("historical/candles/2330?*", 404)
        .prevent_stray_requests();

    app.get("/stocks/2330")
        .acting_as(&user)
        .await
        .assert_inertia()
        .load_deferred_props()
        .await
        .equals("history", json!([]));

    Ok(())
}

#[laravel::test(app = live)]
async fn the_stock_page_sends_minute_candles_when_the_chart_asks(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    create!(Stock::factory() { code: "2330" }).await?;
    app.travel_to(monday(10, 3, 0)?);

    let _http = client::fake()
        .with("intraday/quote/2330", quote(json!({})))
        .with(
            "intraday/candles/2330?timeframe=1",
            candles(&[
                candle("09:00", 101, 100.5, 101.5, 30),
                candle("09:01", 101.5, 101, 102.5, 10),
            ]),
        )
        .prevent_stray_requests();

    let page = app.get("/stocks/2330").acting_as(&user).await.assert_inertia();

    page.missing("intraday");

    page.reload_only(&["intraday"])
        .await
        .equals("intraday.date", "2026-12-07")
        .has_count("intraday.candles", 2)
        .equals("intraday.candles.1.date", "2026-12-07T01:01:00Z")
        .equals("intraday.candles.1.close", "101.5")
        .equals("intraday.candles.1.volume", 10_000)
        .missing("quote");

    Ok(())
}

#[laravel::test]
async fn without_a_key_orders_wait_for_the_closing_prices(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let stock = create!(Stock::factory() { code: "2330" }).await?;
    app.travel_to(monday(10, 0, 0)?);
    let http = client::fake();

    app.get("/stocks/2330")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("live", false)
        .equals("quote", Value::Null);

    app.post("/orders")
        .acting_as(&user)
        .form(form(&stock, "buy", "100", "1000"))
        .await
        .assert_redirect_to(route!(orders::index)?);

    let order = Order::query().first_or_fail().await?;
    assert_eq!(
        (order.status, order.trade_date),
        (OrderStatus::Pending, date(2026, 12, 8))
    );

    http.assert_nothing_sent();

    Ok(())
}
