use app::http::handlers::{orders, sessions};
use app::models::{Holding, Order, OrderStatus, Stock, User};
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::civil::{DateTime, date};

fn form(stock: &Stock, side: &str, price: &str, quantity: &str) -> [(&'static str, String); 4] {
    [
        ("stock_id", stock.id.to_string()),
        ("side", side.to_owned()),
        ("price", price.to_owned()),
        ("quantity", quantity.to_owned()),
    ]
}

#[laravel::test]
async fn guests_cannot_order(app: Application) -> laravel::Result<()> {
    let stock = Stock::factory().create().await?;

    for uri in ["/orders", "/order-previews"] {
        app.post(uri)
            .form(form(&stock, "buy", "100", "1000"))
            .await
            .assert_redirect_to(route!(sessions::create)?);
    }

    app.assert_database_count("orders", 0).await;

    Ok(())
}

#[laravel::test]
async fn an_order_is_previewed_before_it_is_placed(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let stock = Stock::factory().create().await?;
    app.travel_to(date(2026, 12, 2).at(8, 0, 0, 0).in_tz("Asia/Taipei")?);

    app.post("/order-previews")
        .acting_as(&user)
        .from("/stocks")
        .form(form(&stock, "buy", "100.5", "1000"))
        .follow_redirects()
        .await
        .assert_inertia()
        .flash(
            "preview",
            json!({
                "stock_id": stock.id,
                "side": "buy",
                "price": "100.5",
                "quantity": 1_000,
                "amount": 100_500,
                "fee": 143,
                "tax": 0,
                "trade_date": "2026-12-02",
            }),
        );

    app.assert_database_count("orders", 0).await;

    Ok(())
}

#[laravel::test]
async fn placing_a_buy_order_holds_the_cash_it_could_cost(app: Application) -> laravel::Result<()> {
    let mut user = User::factory().create().await?;
    let stock = Stock::factory().create().await?;

    app.post("/orders")
        .acting_as(&user)
        .form(form(&stock, "buy", "100", "1000"))
        .await
        .assert_redirect_to(route!(orders::index)?);

    user.refresh().await?;
    assert_eq!(user.cash, 1_000_000 - 100_142);

    app.assert_database_has(
        "orders",
        json!({ "user_id": user.id, "stock_id": stock.id, "status": "pending", "reserved": 100_142 }),
    )
    .await;

    app.get("/orders")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("orders/Index")
        .has_count("orders.data", 1)
        .equals("orders.data.0.stock.code", stock.code.as_str());

    Ok(())
}

#[laravel::test]
async fn orders_join_the_next_session_that_has_not_opened(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let stock = Stock::factory().create().await?;

    let wednesday: DateTime = date(2026, 12, 2).at(8, 59, 59, 0);
    let friday = date(2026, 12, 4);
    let monday = "2026-12-07";

    for (placed_at, trade_date) in [
        (wednesday, "2026-12-02"),
        (date(2026, 12, 2).at(9, 0, 0, 0), "2026-12-03"),
        (friday.at(9, 0, 0, 0), monday),
        (friday.tomorrow()?.at(8, 0, 0, 0), monday),
        (date(2026, 12, 6).at(23, 0, 0, 0), monday),
    ] {
        app.travel_to(placed_at.in_tz("Asia/Taipei")?);

        app.post("/orders")
            .acting_as(&user)
            .form(form(&stock, "buy", "10", "1000"))
            .await
            .assert_redirect_to(route!(orders::index)?);

        let order = Order::query().order_by(Order::id.desc()).first_or_fail().await?;

        assert_eq!(order.trade_date.to_string(), trade_date, "placed at {placed_at}");
    }

    Ok(())
}

#[laravel::test]
async fn orders_follow_the_exchanges_rules(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let stock = Stock::factory().create().await?;

    for (side, price, quantity, field) in [
        ("", "100", "1000", "side"),
        ("short", "100", "1000", "side"),
        ("buy", "", "1000", "price"),
        ("buy", "0", "1000", "price"),
        ("buy", "100.505", "1000", "price"),
        ("buy", "100.3", "1000", "price"),
        ("buy", "100", "", "quantity"),
        ("buy", "100", "0", "quantity"),
        ("buy", "100", "1500", "quantity"),
        ("buy", "1", "500000", "quantity"),
    ] {
        for uri in ["/order-previews", "/orders"] {
            app.post(uri)
                .acting_as(&user)
                .from("/stocks")
                .form(form(&stock, side, price, quantity))
                .await
                .assert_redirect_back_with_errors(&[field]);
        }
    }

    app.assert_database_count("orders", 0).await;

    Ok(())
}

#[laravel::test]
async fn cash_cannot_be_spent_twice(app: Application) -> laravel::Result<()> {
    let mut user = create!(User::factory() { cash: 150_000 }).await?;
    let stock = Stock::factory().create().await?;

    app.post("/orders")
        .acting_as(&user)
        .form(form(&stock, "buy", "100", "1000"))
        .await
        .assert_redirect_to(route!(orders::index)?);

    app.post("/orders")
        .acting_as(&user)
        .from("/stocks")
        .form(form(&stock, "buy", "100", "1000"))
        .await
        .assert_redirect_back_with_errors(&["quantity"]);

    user.refresh().await?;
    assert_eq!(user.cash, 150_000 - 100_142);
    app.assert_database_count("orders", 1).await;

    Ok(())
}

#[laravel::test]
async fn shares_cannot_be_sold_twice(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let stock = Stock::factory().create().await?;
    create!(Holding::factory() { user: &user, stock: &stock, quantity: 1_500 }).await?;

    app.post("/orders")
        .acting_as(&user)
        .form(form(&stock, "sell", "100", "1000"))
        .await
        .assert_redirect_to(route!(orders::index)?);

    app.post("/orders")
        .acting_as(&user)
        .from("/stocks")
        .form(form(&stock, "sell", "100", "501"))
        .await
        .assert_redirect_back_with_errors(&["quantity"]);

    app.post("/orders")
        .acting_as(&user)
        .form(form(&stock, "sell", "100", "500"))
        .await
        .assert_redirect_to(route!(orders::index)?);

    Ok(())
}

#[laravel::test]
async fn cancelling_before_the_open_returns_the_cash(app: Application) -> laravel::Result<()> {
    let mut user = create!(User::factory() { cash: 0 }).await?;
    let mut order = create!(Order::factory() { user: &user, trade_date: date(2026, 12, 2) }).await?;
    app.travel_to(date(2026, 12, 2).at(8, 59, 0, 0).in_tz("Asia/Taipei")?);

    for _ in 0..2 {
        app.delete(&route!(orders::destroy, &order)?)
            .acting_as(&user)
            .from("/orders")
            .await
            .assert_redirect_back();
    }

    order.refresh().await?;
    user.refresh().await?;
    assert_eq!(order.status, OrderStatus::Cancelled);
    assert_eq!(user.cash, 100_142);

    Ok(())
}

#[laravel::test]
async fn an_order_cannot_be_cancelled_once_its_session_opens(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let mut order = create!(Order::factory() { user: &user, trade_date: date(2026, 12, 2) }).await?;
    app.travel_to(date(2026, 12, 2).at(9, 0, 0, 0).in_tz("Asia/Taipei")?);

    app.delete(&route!(orders::destroy, &order)?)
        .acting_as(&user)
        .from("/orders")
        .await
        .assert_redirect_back();

    order.refresh().await?;
    assert_eq!(order.status, OrderStatus::Pending);

    Ok(())
}

#[laravel::test]
async fn orders_are_private(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let mut order = Order::factory().create().await?;

    app.get("/orders")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("orders.data", 0);

    app.delete(&route!(orders::destroy, &order)?)
        .acting_as(&user)
        .await
        .assert_not_found();

    order.refresh().await?;
    assert_eq!(order.status, OrderStatus::Pending);

    Ok(())
}
