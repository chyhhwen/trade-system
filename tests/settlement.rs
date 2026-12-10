use app::actions::orders;
use app::models::{Charges, DailyPrice, Holding, Market, Order, OrderStatus, Side, Stock, StockKind, User};
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use laravel::time::civil::{Date, date};

const TODAY: Date = date(2026, 12, 2);

fn decimal(text: &str) -> Decimal {
    text.parse().unwrap()
}

/// Opens at 100, trades between 95 and 105, and closes at 102.
async fn traded_stock() -> laravel::Result<Stock> {
    let stock = Stock::factory().create().await?;
    create!(DailyPrice::factory() { stock: &stock, date: TODAY }).await?;

    Ok(stock)
}

#[laravel::test]
async fn a_buy_order_fills_at_the_open_when_that_is_cheaper_than_the_limit(_app: Application) -> laravel::Result<()> {
    let mut user = create!(User::factory() { cash: 0 }).await?;
    let stock = traded_stock().await?;
    let mut order = create!(Order::factory() {
        user: &user,
        stock: &stock,
        price: decimal("103"),
        reserved: 103_146,
        trade_date: TODAY,
    })
    .await?;

    orders::settle(Market::Tw, TODAY).await?;

    order.refresh().await?;
    assert_eq!(order.status, OrderStatus::Filled);
    assert_eq!(order.filled_price, Some(decimal("100.00")));
    assert_eq!((order.amount, order.fee, order.tax), (100_000, 142, 0));
    assert_eq!(order.settled_on, Some(TODAY));
    assert_eq!(order.reserved, 0);

    user.refresh().await?;
    assert_eq!(user.cash, 103_146 - 100_142);

    let holding = Holding::query()
        .filter(Holding::user_id.eq(user.id))
        .first_or_fail()
        .await?;
    assert_eq!(
        (holding.stock_id, holding.quantity, holding.cost),
        (stock.id, 1_000, 100_142)
    );

    Ok(())
}

#[laravel::test]
async fn orders_fill_at_their_limit_when_the_price_only_reached_it_later(_app: Application) -> laravel::Result<()> {
    let stock = traded_stock().await?;
    let holding = create!(Holding::factory() { stock: &stock }).await?;
    let mut buy = create!(Order::factory() { stock: &stock, price: decimal("96"), trade_date: TODAY }).await?;
    let mut sell = create!(Order::factory().sell() {
        user_id: holding.user_id,
        stock: &stock,
        price: decimal("104.5"),
        trade_date: TODAY,
    })
    .await?;

    orders::settle(Market::Tw, TODAY).await?;

    buy.refresh().await?;
    sell.refresh().await?;
    assert_eq!(buy.filled_price, Some(decimal("96.00")));
    assert_eq!(sell.filled_price, Some(decimal("104.50")));

    Ok(())
}

#[laravel::test]
async fn an_order_the_price_never_reached_expires_and_returns_its_cash(_app: Application) -> laravel::Result<()> {
    let mut user = create!(User::factory() { cash: 5_000 }).await?;
    let stock = traded_stock().await?;
    let mut order = create!(Order::factory() {
        user: &user,
        stock: &stock,
        price: decimal("94.9"),
        reserved: 95_035,
        trade_date: TODAY,
    })
    .await?;

    orders::settle(Market::Tw, TODAY).await?;
    orders::settle(Market::Tw, TODAY).await?;

    order.refresh().await?;
    user.refresh().await?;
    assert_eq!(order.status, OrderStatus::Expired);
    assert_eq!(order.settled_on, Some(TODAY));
    assert_eq!(user.cash, 100_035);

    Ok(())
}

#[laravel::test]
async fn an_order_expires_when_its_stock_did_not_trade(_app: Application) -> laravel::Result<()> {
    let mut order = create!(Order::factory() { trade_date: TODAY }).await?;

    orders::settle(Market::Tw, TODAY).await?;

    order.refresh().await?;
    assert_eq!(order.status, OrderStatus::Expired);

    Ok(())
}

#[laravel::test]
async fn an_order_for_a_later_session_waits(_app: Application) -> laravel::Result<()> {
    let stock = traded_stock().await?;
    let mut order = create!(Order::factory() { stock: &stock, trade_date: date(2026, 12, 3) }).await?;

    orders::settle(Market::Tw, TODAY).await?;

    order.refresh().await?;
    assert_eq!(order.status, OrderStatus::Pending);

    Ok(())
}

#[laravel::test]
async fn an_order_for_a_holiday_settles_with_the_next_prices(_app: Application) -> laravel::Result<()> {
    let stock = traded_stock().await?;
    let mut order = create!(Order::factory() { stock: &stock, trade_date: date(2026, 11, 30) }).await?;

    orders::settle(Market::Tw, TODAY).await?;

    order.refresh().await?;
    assert_eq!(order.status, OrderStatus::Filled);
    assert_eq!(order.settled_on, Some(TODAY));

    Ok(())
}

#[laravel::test]
async fn selling_pays_the_proceeds_and_leaves_the_remaining_shares_at_cost(_app: Application) -> laravel::Result<()> {
    let mut user = create!(User::factory() { cash: 0 }).await?;
    let stock = traded_stock().await?;
    let mut holding = create!(Holding::factory() {
        user: &user,
        stock: &stock,
        quantity: 3_000,
        cost: 270_000,
    })
    .await?;
    create!(Order::factory().sell() {
        user: &user,
        stock: &stock,
        price: decimal("100"),
        trade_date: TODAY,
    })
    .await?;

    orders::settle(Market::Tw, TODAY).await?;

    user.refresh().await?;
    holding.refresh().await?;
    assert_eq!(user.cash, 100_000 - 142 - 300);
    assert_eq!((holding.quantity, holding.cost), (2_000, 180_000));

    Ok(())
}

#[laravel::test]
async fn selling_every_share_removes_the_holding(app: Application) -> laravel::Result<()> {
    let stock = traded_stock().await?;
    let holding = create!(Holding::factory() { stock: &stock, quantity: 1_000 }).await?;
    create!(Order::factory().sell() { user_id: holding.user_id, stock: &stock, trade_date: TODAY }).await?;

    orders::settle(Market::Tw, TODAY).await?;

    app.assert_model_missing(&holding).await;

    Ok(())
}

#[laravel::test]
async fn buying_more_of_a_stock_adds_to_the_holding(_app: Application) -> laravel::Result<()> {
    let stock = traded_stock().await?;
    let mut holding = create!(Holding::factory() { stock: &stock, quantity: 2_000, cost: 190_000 }).await?;
    create!(Order::factory() { user_id: holding.user_id, stock: &stock, trade_date: TODAY }).await?;

    orders::settle(Market::Tw, TODAY).await?;

    holding.refresh().await?;
    assert_eq!((holding.quantity, holding.cost), (3_000, 290_142));

    Ok(())
}

#[laravel::test]
async fn nobody_can_buy_a_stock_locked_at_its_upper_limit(_app: Application) -> laravel::Result<()> {
    let stock = Stock::factory().create().await?;
    create!(DailyPrice::factory() {
        stock: &stock,
        date: TODAY,
        open: decimal("110"),
        high: decimal("110"),
        low: decimal("110"),
        close: decimal("110"),
        change: decimal("10"),
    })
    .await?;
    let mut order = create!(Order::factory() { stock: &stock, price: decimal("110"), trade_date: TODAY }).await?;

    orders::settle(Market::Tw, TODAY).await?;

    order.refresh().await?;
    assert_eq!(order.status, OrderStatus::Expired);

    Ok(())
}

#[laravel::test]
async fn an_order_bigger_than_the_days_volume_does_not_fill(_app: Application) -> laravel::Result<()> {
    let stock = Stock::factory().create().await?;
    create!(DailyPrice::factory() { stock: &stock, date: TODAY, volume: 999 }).await?;
    let mut order = create!(Order::factory() { stock: &stock, trade_date: TODAY }).await?;

    orders::settle(Market::Tw, TODAY).await?;

    order.refresh().await?;
    assert_eq!(order.status, OrderStatus::Expired);

    Ok(())
}

#[test]
fn charges_follow_the_exchanges_rates() {
    let charges =
        |side, kind, price: &str, quantity| Charges::taiwan(side, kind, &price.parse::<Decimal>().unwrap(), quantity);

    let buy = charges(Side::Buy, StockKind::Common, "600", 1_000);
    assert_eq!((buy.amount, buy.fee, buy.tax, buy.cost()), (600_000, 855, 0, 600_855));

    let sell = charges(Side::Sell, StockKind::Common, "610", 1_000);
    assert_eq!(
        (sell.amount, sell.fee, sell.tax, sell.proceeds()),
        (610_000, 869, 1_830, 607_301)
    );

    let etf = charges(Side::Sell, StockKind::Etf, "97.3", 1_000);
    assert_eq!((etf.amount, etf.fee, etf.tax), (97_300, 138, 97));

    assert_eq!(charges(Side::Buy, StockKind::Common, "10", 1_000).fee, 20);
    assert_eq!(charges(Side::Buy, StockKind::Common, "10", 10).fee, 1);
}
