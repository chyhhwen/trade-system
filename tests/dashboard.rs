use app::http::handlers::sessions;
use app::models::{DailyPrice, Holding, Order, Stock, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_are_sent_to_the_login_page(app: Application) -> laravel::Result<()> {
    app.get("/dashboard")
        .await
        .assert_redirect_to(route!(sessions::create)?);

    Ok(())
}

#[laravel::test]
async fn the_dashboard_shows_the_user_without_secrets(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Dashboard")
        .equals("auth.user.name", user.name.as_str())
        .missing("auth.user.password")
        .missing("auth.user.remember_token");

    Ok(())
}

#[laravel::test]
async fn new_accounts_start_with_virtual_cash(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("cash", 1_000_000)
        .equals("profit", 0)
        .has_count("holdings", 0)
        .has_count("orders", 0);

    Ok(())
}

#[laravel::test]
async fn the_dashboard_adds_up_cash_held_cash_and_holdings(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { cash: 700_000 }).await?;
    let stock = Stock::factory().create().await?;
    create!(DailyPrice::factory() { stock: &stock }).await?;
    create!(Holding::factory() { user: &user, stock: &stock, quantity: 2_000, cost: 190_000 }).await?;
    create!(Order::factory() { user: &user, stock: &stock, reserved: 100_142 }).await?;
    Holding::factory().create().await?;

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("reserved", 100_142)
        .equals("value", 204_000)
        .equals("profit", 700_000 + 100_142 + 204_000 - 1_000_000)
        .has_count("orders", 1)
        .has_count("holdings", 1)
        .equals("holdings.0.value", 204_000)
        .equals("holdings.0.stock.code", stock.code.as_str());

    Ok(())
}
