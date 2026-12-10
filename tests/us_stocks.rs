use app::actions::{orders, us_prices};
use app::http::handlers::orders as order_handlers;
use app::models::{Charges, DailyPrice, Holding, Market, Order, OrderStatus, Stock, User};
use laravel::http::client;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::{Date, date};
use serde_json::Value;

const MONDAY: Date = date(2026, 12, 7);
const TUESDAY: Date = date(2026, 12, 8);
const WEDNESDAY: Date = date(2026, 12, 9);

fn us() -> Application {
    app::testing::configure()
        .with_env("MASSIVE_API_KEY", "test-key")
        .create()
}

/// Massive's free plan, which allows five requests a minute.
fn us_free_plan() -> Application {
    app::testing::configure()
        .with_envs([("MASSIVE_API_KEY", "test-key"), ("MASSIVE_REQUESTS_PER_MINUTE", "5")])
        .create()
}

/// A time in New York in the week of Monday 2026-12-07.
fn new_york(day: i8, hour: i8, minute: i8) -> laravel::Result<Timestamp> {
    Ok(date(2026, 12, day)
        .at(hour, minute, 0, 0)
        .in_tz("America/New_York")?
        .timestamp())
}

fn decimal(text: &str) -> Decimal {
    text.parse().unwrap()
}

fn form(stock: &Stock, side: &str, price: &str, quantity: &str) -> [(&'static str, String); 4] {
    [
        ("stock_id", stock.id.to_string()),
        ("side", side.to_owned()),
        ("price", price.to_owned()),
        ("quantity", quantity.to_owned()),
    ]
}

async fn us_stock(code: &str) -> laravel::Result<Stock> {
    create!(Stock::factory().us() { code }).await
}

/// A page of Massive's listings of one type.
fn listing(tickers: &[(&str, &str)]) -> Value {
    let results: Vec<Value> = tickers
        .iter()
        .map(|(ticker, name)| json!({ "ticker": ticker, "name": name, "market": "stocks", "locale": "us", "active": true }))
        .collect();

    json!({ "results": results, "status": "OK", "count": tickers.len() })
}

/// A day's bar for `ticker` in Massive's grouped bars, which count fractions of shares.
fn bar(ticker: &str, open: f64, high: f64, low: f64, close: f64, volume: f64) -> Value {
    json!({ "T": ticker, "o": open, "h": high, "l": low, "c": close, "v": volume, "vw": close, "t": 1_796_864_400_000_i64, "n": 1_000 })
}

fn grouped(bars: &[Value]) -> Value {
    json!({ "queryCount": bars.len(), "resultsCount": bars.len(), "adjusted": false, "results": bars, "status": "OK" })
}

/// What Massive answers for a day the market was closed.
fn closed() -> Value {
    json!({ "queryCount": 0, "resultsCount": 0, "adjusted": false, "status": "OK" })
}

fn no_splits() -> Value {
    json!({ "results": [], "status": "OK" })
}

/// A day in a ticker's aggregates, which Massive stamps with the midnight that starts it in New York.
fn history_bar(day: Date, close: f64) -> laravel::Result<Value> {
    Ok(aggregate(
        day.at(0, 0, 0, 0).in_tz("America/New_York")?.timestamp(),
        close,
    ))
}

/// One of the latest days in a ticker's aggregates, which Massive stamps with 02:00 UTC that day: the evening before
/// in New York.
fn latest_history_bar(day: Date, close: f64) -> laravel::Result<Value> {
    Ok(aggregate(day.at(2, 0, 0, 0).in_tz("UTC")?.timestamp(), close))
}

fn aggregate(start: Timestamp, close: f64) -> Value {
    json!({ "o": close, "h": close, "l": close, "c": close, "v": 1_000_000, "vw": close, "t": start.as_millisecond(), "n": 10 })
}

#[laravel::test(app = us)]
async fn the_first_import_lists_us_stocks_and_saves_the_past_week(app: Application) -> laravel::Result<()> {
    app.travel_to(new_york(9, 21, 0)?);

    let http = client::fake()
        .with(
            "v3/reference/tickers?*type=CS&*",
            listing(&[
                ("AAPL", "Apple Inc."),
                ("BRK.B", "Berkshire Hathaway Inc."),
                ("PENY", "Penny Co."),
            ]),
        )
        .with(
            "v3/reference/tickers?*type=ADRC&*",
            listing(&[("TSM", "Taiwan Semiconductor Manufacturing")]),
        )
        .with(
            "v3/reference/tickers?*type=ETF&*",
            listing(&[("SPY", "SPDR S&P 500 ETF Trust")]),
        )
        .with("v3/reference/tickers?*", listing(&[]))
        .with("v3/reference/splits?*", no_splits())
        .with(
            "grouped/locale/us/market/stocks/2026-12-08?*",
            grouped(&[bar("AAPL", 350.0, 352.0, 348.0, 350.5, 25_000_000.0)]),
        )
        .with(
            "grouped/locale/us/market/stocks/2026-12-09?*",
            grouped(&[
                bar("AAPL", 353.5612, 353.85, 348.14, 352.27, 31_715_296.4),
                bar("TSM", 290.0, 295.0, 289.0, 294.0, 12_000_000.0),
                bar("SPY", 680.0, 684.0, 679.0, 683.0, 60_000_000.0),
                bar("PENY", 0.004, 0.004, 0.004, 0.004, 9_000_000.0),
                bar("AAPLW", 1.0, 1.0, 1.0, 1.0, 100.0),
            ]),
        )
        .with("grouped/locale/us/market/stocks/*", closed())
        .prevent_stray_requests();

    app.command("us-prices:import")
        .await
        .assert_successful()
        .assert_error_output_contains("2026-12-08")
        .assert_error_output_contains("2026-12-09");

    http.assert_sent(|request| request.has_header("authorization", "Bearer test-key"));
    http.assert_sent(|request| request.url().contains("stocks/2026-12-02?adjusted=false"));

    app.assert_database_has(
        "stocks",
        json!({ "code": "AAPL", "name": "Apple Inc.", "kind": "common", "market": "us" }),
    )
    .await;
    app.assert_database_has("stocks", json!({ "code": "TSM", "kind": "common", "market": "us" }))
        .await;
    app.assert_database_has("stocks", json!({ "code": "SPY", "kind": "etf", "market": "us" }))
        .await;
    app.assert_database_missing("stocks", json!({ "code": "AAPLW" })).await;

    let aapl = Stock::first_where(Stock::code.eq("AAPL")).await?.unwrap();
    let wednesday = DailyPrice::first_where(DailyPrice::stock_id.eq(aapl.id) & DailyPrice::date.eq(WEDNESDAY))
        .await?
        .unwrap();

    assert_eq!(wednesday.open.to_string(), "353.56");
    assert_eq!(wednesday.close.to_string(), "352.27");
    assert_eq!(wednesday.change.to_string(), "1.77");
    assert_eq!(wednesday.volume, 31_715_296);

    // AAPL on both days, TSM and SPY on Wednesday, and nothing for a price that rounds to no cents.
    app.assert_database_count("daily_prices", 4).await;

    Ok(())
}

#[laravel::test(app = us)]
async fn an_import_waits_until_massive_publishes_the_day(app: Application) -> laravel::Result<()> {
    let stock = us_stock("AAPL").await?;
    create!(DailyPrice::factory() { stock: &stock, date: TUESDAY }).await?;
    app.travel_to(new_york(9, 20, 30)?);

    let _http = client::fake()
        .with("v3/reference/tickers?*type=CS&*", listing(&[("AAPL", "Apple Inc.")]))
        .with("v3/reference/tickers?*", listing(&[]))
        .with("v3/reference/splits?*", no_splits())
        .with(
            "grouped/locale/us/market/stocks/2026-12-09?*",
            client::response().status(403).json(json!({
                "status": "NOT_AUTHORIZED",
                "message": "Attempted to request today's data before end of day.",
            })),
        )
        .prevent_stray_requests();

    app.command("us-prices:import")
        .await
        .assert_successful()
        .assert_error_output_contains("還沒有新的美股收盤價");

    app.assert_database_count("daily_prices", 1).await;

    Ok(())
}

#[laravel::test(app = us)]
async fn an_import_is_due_once_the_days_bars_should_be_out(app: Application) -> laravel::Result<()> {
    let stock = us_stock("AAPL").await?;
    create!(DailyPrice::factory() { stock: &stock, date: TUESDAY }).await?;

    app.travel_to(new_york(9, 19, 59)?);
    assert!(!us_prices::are_due().await?);

    app.travel_to(new_york(9, 20, 0)?);
    assert!(us_prices::are_due().await?);

    Ok(())
}

#[laravel::test(app = us)]
async fn taiwans_prices_do_not_count_as_the_us_ones(app: Application) -> laravel::Result<()> {
    let aapl = us_stock("AAPL").await?;
    create!(DailyPrice::factory() { stock: &aapl, date: TUESDAY }).await?;
    create!(DailyPrice::factory() { date: date(2026, 12, 10) }).await?;
    app.travel_to(new_york(9, 20, 0)?);

    assert!(us_prices::are_due().await?);

    Ok(())
}

#[laravel::test]
async fn without_a_key_no_us_import_is_due(app: Application) -> laravel::Result<()> {
    app.travel_to(new_york(9, 21, 0)?);

    assert!(!us_prices::are_due().await?);

    Ok(())
}

#[laravel::test(app = us)]
async fn a_split_converts_holdings_and_cancels_waiting_orders(app: Application) -> laravel::Result<()> {
    let mut user = create!(User::factory() { usd_cash: 1_000_000 }).await?;
    let nvda = us_stock("NVDA").await?;
    let odds = us_stock("ODDS").await?;
    create!(DailyPrice::factory() { stock: &nvda, date: TUESDAY, close: decimal("100") }).await?;
    create!(DailyPrice::factory() { stock: &odds, date: TUESDAY, close: decimal("100") }).await?;
    create!(Holding::factory() { user: &user, stock: &nvda, quantity: 3, cost: 30_000 }).await?;
    create!(Holding::factory() { user: &user, stock: &odds, quantity: 3, cost: 30_000 }).await?;
    let waiting = create!(Order::factory() {
        user: &user,
        stock: &nvda,
        price: decimal("100"),
        quantity: 2,
        reserved: 20_000,
        trade_date: date(2026, 12, 10),
    })
    .await?;
    app.travel_to(new_york(9, 21, 0)?);

    let _http = client::fake()
        .with(
            "v3/reference/tickers?*type=CS&*",
            listing(&[("NVDA", "NVIDIA Corp."), ("ODDS", "Odds Inc.")]),
        )
        .with("v3/reference/tickers?*", listing(&[]))
        .with(
            "v3/reference/splits?*",
            json!({ "status": "OK", "results": [
                { "execution_date": "2026-12-09", "split_from": 1, "split_to": 2, "ticker": "NVDA", "id": "E1" },
                { "execution_date": "2026-12-09", "split_from": 2, "split_to": 1, "ticker": "ODDS", "id": "E2" },
            ] }),
        )
        .with(
            "grouped/locale/us/market/stocks/2026-12-09?*",
            grouped(&[
                bar("NVDA", 50.0, 52.0, 49.0, 51.0, 1_000_000.0),
                bar("ODDS", 200.0, 210.0, 199.0, 210.0, 1_000_000.0),
            ]),
        )
        .prevent_stray_requests();

    app.command("us-prices:import").await.assert_successful();

    let holding = |stock: &Stock| Holding::query().filter(Holding::stock_id.eq(stock.id)).first_or_fail();
    let (nvda_holding, odds_holding) = (holding(&nvda).await?, holding(&odds).await?);

    assert_eq!((nvda_holding.quantity, nvda_holding.cost), (6, 30_000));
    // 1.5 shares after the reverse split: one share keeps two thirds of the cost, and half a share is paid out.
    assert_eq!((odds_holding.quantity, odds_holding.cost), (1, 20_000));

    user.refresh().await?;
    assert_eq!(user.usd_cash, 1_000_000 + 20_000 + 10_500);
    assert_eq!(Order::find_or_fail(waiting.id).await?.status, OrderStatus::Cancelled);

    // The change is from the close before, as the split converts it: 100 for one share is 50 for two.
    app.assert_database_has(
        "daily_prices",
        json!({ "stock_id": nvda.id, "date": "2026-12-09", "change": "1.00" }),
    )
    .await;

    Ok(())
}

#[laravel::test(app = us)]
async fn placing_a_us_order_holds_dollars_without_fees(app: Application) -> laravel::Result<()> {
    let mut user = User::factory().create().await?;
    let stock = us_stock("AAPL").await?;
    app.travel_to(new_york(9, 9, 29)?);

    app.post("/orders")
        .acting_as(&user)
        .form(form(&stock, "buy", "100.25", "3"))
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("toast", "委託已送出，美東時間 2026-12-09 開盤後生效。");

    user.refresh().await?;
    assert_eq!(user.usd_cash, 3_000_000 - 30_075);
    assert_eq!(user.cash, 1_000_000);

    app.assert_database_has(
        "orders",
        json!({ "stock_id": stock.id, "quantity": 3, "reserved": 30_075, "trade_date": "2026-12-09" }),
    )
    .await;

    Ok(())
}

#[laravel::test(app = us)]
async fn us_orders_are_for_the_next_session_that_has_not_opened_in_new_york(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let stock = us_stock("AAPL").await?;

    for (placed_at, trade_date) in [
        (new_york(9, 9, 29)?, "2026-12-09"),
        (new_york(9, 9, 30)?, "2026-12-10"),
        // New York opens at 22:30 in Taipei while it keeps standard time.
        (
            date(2026, 12, 10).at(22, 29, 0, 0).in_tz("Asia/Taipei")?.timestamp(),
            "2026-12-10",
        ),
        (
            date(2026, 12, 10).at(22, 30, 0, 0).in_tz("Asia/Taipei")?.timestamp(),
            "2026-12-11",
        ),
        (new_york(11, 9, 30)?, "2026-12-14"),
    ] {
        app.travel_to(placed_at);

        app.post("/orders")
            .acting_as(&user)
            .form(form(&stock, "buy", "10", "1"))
            .await
            .assert_redirect_to(route!(order_handlers::index)?);

        let order = Order::query().order_by(Order::id.desc()).first_or_fail().await?;

        assert_eq!(order.trade_date.to_string(), trade_date, "placed at {placed_at}");
    }

    Ok(())
}

#[laravel::test(app = us)]
async fn us_orders_take_any_number_of_shares_and_need_enough_dollars(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { usd_cash: 10_000 }).await?;
    let stock = us_stock("AAPL").await?;

    app.post("/order-previews")
        .acting_as(&user)
        .from("/stocks/AAPL")
        .form(form(&stock, "buy", "10", "7"))
        .await
        .assert_redirect_back_without_errors();

    app.post("/order-previews")
        .acting_as(&user)
        .from("/stocks/AAPL")
        .form(form(&stock, "buy", "100.01", "1"))
        .follow_redirects()
        .await
        .assert_inertia()
        .equals("errors.quantity", "現金不足，需要 100.01 美元。");

    Ok(())
}

#[laravel::test]
async fn us_stocks_cannot_be_ordered_while_us_stocks_are_off(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let stock = us_stock("AAPL").await?;

    app.post("/orders")
        .acting_as(&user)
        .from("/stocks/AAPL")
        .form(form(&stock, "buy", "10", "1"))
        .await
        .assert_redirect_back_with_errors(&["quantity"]);

    app.assert_database_count("orders", 0).await;

    Ok(())
}

#[laravel::test]
async fn us_orders_settle_with_the_days_prices_in_cents(app: Application) -> laravel::Result<()> {
    let mut user = User::factory().create().await?;
    let aapl = us_stock("AAPL").await?;
    let tsmc = Stock::factory().create().await?;

    // Opens at 100, trades between 95 and 105, and closes at 102.
    for stock in [&aapl, &tsmc] {
        create!(DailyPrice::factory() { stock, date: WEDNESDAY }).await?;
    }

    let order = create!(Order::factory() {
        user: &user,
        stock: &aapl,
        price: decimal("101"),
        quantity: 3,
        reserved: 30_300,
        trade_date: WEDNESDAY,
    })
    .await?;
    let taiwanese = create!(Order::factory() { user: &user, stock: &tsmc, trade_date: WEDNESDAY }).await?;

    assert_eq!(orders::settle(Market::Us, WEDNESDAY).await?, 1);

    let order = Order::find_or_fail(order.id).await?;
    assert_eq!(order.status, OrderStatus::Filled);
    assert_eq!((order.amount, order.fee, order.tax), (30_000, 0, 0));
    assert_eq!(Order::find_or_fail(taiwanese.id).await?.status, OrderStatus::Pending);

    user.refresh().await?;
    assert_eq!(user.usd_cash, 3_000_000 + 30_300 - 30_000);
    assert_eq!(user.cash, 1_000_000);

    app.assert_database_has(
        "holdings",
        json!({ "user_id": user.id, "stock_id": aapl.id, "quantity": 3, "cost": 30_000 }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn us_stocks_have_no_price_limits_to_lock_them(_app: Application) -> laravel::Result<()> {
    let stock = us_stock("AAPL").await?;
    create!(DailyPrice::factory() {
        stock: &stock,
        date: WEDNESDAY,
        open: decimal("120"),
        high: decimal("120"),
        low: decimal("120"),
        close: decimal("120"),
        change: decimal("20"),
    })
    .await?;
    let order = create!(Order::factory() { stock: &stock, price: decimal("120"), quantity: 1, reserved: 12_000, trade_date: WEDNESDAY })
        .await?;

    orders::settle(Market::Us, WEDNESDAY).await?;

    assert_eq!(Order::find_or_fail(order.id).await?.status, OrderStatus::Filled);

    Ok(())
}

#[laravel::test(app = us)]
async fn the_us_account_is_counted_in_dollars_apart_from_taiwans(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let aapl = us_stock("AAPL").await?;
    let tsmc = Stock::factory().create().await?;

    for stock in [&aapl, &tsmc] {
        create!(DailyPrice::factory() { stock, date: WEDNESDAY }).await?;
    }

    create!(Holding::factory() { user: &user, stock: &aapl, quantity: 10, cost: 100_000 }).await?;
    create!(Holding::factory() { user: &user, stock: &tsmc, quantity: 1_000, cost: 100_000 }).await?;

    app.get("/dashboard?market=us")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("market", "us")
        .equals("cash", 3_000_000)
        .equals("value", 102_000)
        .equals("profit", 102_000)
        .has_count("holdings", 1)
        .equals("holdings.0.stock.code", "AAPL")
        .equals("usMarket", true);

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("market", "tw")
        .equals("cash", 1_000_000)
        .has_count("holdings", 1)
        .equals("holdings.0.value", 102_000);

    Ok(())
}

#[laravel::test]
async fn without_a_key_the_pages_stay_on_taiwan(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    us_stock("AAPL").await?;

    app.get("/dashboard?market=us")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("market", "tw")
        .equals("usMarket", false);

    app.get("/stocks?market=us")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("filters.market", "tw")
        .has_count("stocks.data", 0);

    Ok(())
}

#[laravel::test(app = us)]
async fn each_market_lists_its_own_stocks_by_its_latest_days_volume(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let quiet = us_stock("QUIE").await?;
    let busy = us_stock("BUSY").await?;
    let tsmc = create!(Stock::factory() { name: "台積電" }).await?;

    for (stock, day, volume) in [
        (&quiet, WEDNESDAY, 1_000),
        (&busy, WEDNESDAY, 9_000_000),
        (&tsmc, date(2026, 12, 10), 5_000),
    ] {
        create!(DailyPrice::factory() { stock, date: day, volume }).await?;
    }

    app.get("/stocks?market=us")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("filters.market", "us")
        .has_count("stocks.data", 2)
        .equals("stocks.data.0.code", "BUSY")
        .equals("stocks.data.1.code", "QUIE");

    app.get("/stocks")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("stocks.data", 1)
        .equals("stocks.data.0.name", "台積電");

    Ok(())
}

#[laravel::test(app = us)]
async fn the_us_stock_page_loads_a_year_of_split_adjusted_days(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    us_stock("AAPL").await?;
    app.travel_to(new_york(9, 10, 0)?);

    let http = client::fake()
        .with(
            "v2/aggs/ticker/AAPL/range/1/day/*",
            json!({ "ticker": "AAPL", "adjusted": true, "status": "OK", "results": [
                history_bar(MONDAY, 350.0)?,
                latest_history_bar(TUESDAY, 352.5)?,
            ] }),
        )
        .prevent_stray_requests();

    let page = app.get("/stocks/AAPL").acting_as(&user).await.assert_inertia();

    page.equals("cash", 3_000_000)
        .equals("quote", Value::Null)
        .missing("history")
        .missing("intraday")
        .deferred("default", &["history"]);

    page.load_deferred_props()
        .await
        .has_count("history", 2)
        .equals("history.0.date", "2026-12-07")
        .equals("history.1.date", "2026-12-08")
        .equals("history.1.close", "352.50");

    http.assert_sent(|request| {
        request
            .url()
            .contains("ticker/AAPL/range/1/day/2025-12-09/2026-12-08?adjusted=true")
    });

    Ok(())
}

#[laravel::test(app = us_free_plan)]
async fn a_page_does_not_wait_for_a_free_request(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    us_stock("AAPL").await?;
    us_stock("MSFT").await?;
    app.travel_to(new_york(9, 10, 0)?);

    let http = client::fake()
        .with(
            "v2/aggs/ticker/*",
            json!({ "status": "OK", "results": [history_bar(TUESDAY, 100.0)?] }),
        )
        .prevent_stray_requests();

    app.get("/stocks/AAPL")
        .acting_as(&user)
        .await
        .assert_inertia()
        .load_deferred_props()
        .await
        .has_count("history", 1);

    app.get("/stocks/MSFT")
        .acting_as(&user)
        .await
        .assert_inertia()
        .load_deferred_props()
        .await
        .equals("history", Value::Null);

    http.assert_sent_count(1);

    // Requests are 13 seconds apart, so five never fall within a minute.
    app.travel(13.seconds());

    app.get("/stocks/MSFT")
        .acting_as(&user)
        .await
        .assert_inertia()
        .load_deferred_props()
        .await
        .has_count("history", 1);

    http.assert_sent_count(2);

    Ok(())
}

#[test]
fn us_trades_are_in_cents_without_fees_or_tax() {
    let charges = Charges::us(&decimal("100.25"), 3);

    assert_eq!((charges.amount, charges.fee, charges.tax), (30_075, 0, 0));
    assert_eq!((charges.cost(), charges.proceeds()), (30_075, 30_075));
}
