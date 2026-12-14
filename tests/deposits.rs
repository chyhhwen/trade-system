use app::http::handlers::sessions;
use app::models::{DailyPrice, Deposit, Holding, Order, Stock, User};
use laravel::model::{create, update};
use laravel::testing::prelude::*;

fn us() -> Application {
    app::testing::configure()
        .with_env("MASSIVE_API_KEY", "test-key")
        .create()
}

fn form(market: &str, amount: &str) -> [(&'static str, String); 2] {
    [("market", market.to_owned()), ("amount", amount.to_owned())]
}

#[laravel::test]
async fn guests_cannot_deposit(app: Application) -> laravel::Result<()> {
    app.post("/deposits")
        .form(form("tw", "1000"))
        .await
        .assert_redirect_to(route!(sessions::create)?);

    app.assert_database_count("deposits", 0).await;

    Ok(())
}

#[laravel::test]
async fn a_deposit_adds_cash_and_keeps_the_loss(app: Application) -> laravel::Result<()> {
    let mut user = create!(User::factory() { cash: 400_000 }).await?;

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("profit", -600_000)
        .equals("deposited", 0);

    app.post("/deposits")
        .acting_as(&user)
        .from("/dashboard")
        .form(form("tw", "600000"))
        .await
        .assert_redirect_back_without_errors();

    user.refresh().await?;

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("cash", 1_000_000)
        .equals("profit", -600_000)
        .equals("deposited", 600_000);

    app.assert_database_has(
        "deposits",
        json!({ "user_id": user.id, "market": "tw", "amount": 600_000 }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn an_account_at_a_loss_can_add_any_amount_again_and_again(app: Application) -> laravel::Result<()> {
    let mut user = create!(User::factory() { cash: 999_999 }).await?;

    for amount in ["5000000", "1000000000000"] {
        app.post("/deposits")
            .acting_as(&user)
            .from("/dashboard")
            .form(form("tw", amount))
            .await
            .assert_redirect_back_without_errors();
    }

    user.refresh().await?;

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("cash", 1_000_005_999_999_i64)
        .equals("profit", -1)
        .equals("deposited", 1_000_005_000_000_i64);

    Ok(())
}

#[laravel::test]
async fn an_account_without_a_loss_cannot_be_topped_up(app: Application) -> laravel::Result<()> {
    let even = create!(User::factory() { cash: 1_000_000 }).await?;
    let ahead = create!(User::factory() { cash: 1_500_001 }).await?;
    create!(Deposit::factory() { user: &ahead, amount: 500_000 }).await?;

    for user in [even, ahead] {
        app.post("/deposits")
            .acting_as(&user)
            .from("/dashboard")
            .form(form("tw", "1000"))
            .await
            .assert_redirect_back_with_errors(&["amount"]);
    }

    app.assert_database_count("deposits", 1).await;

    Ok(())
}

#[laravel::test]
async fn shares_and_cash_held_by_orders_count_before_calling_it_a_loss(app: Application) -> laravel::Result<()> {
    let mut user = create!(User::factory() { cash: 1_000_000 - 2_000 * 102 - 100_142 }).await?;
    let stock = Stock::factory().create().await?;
    create!(DailyPrice::factory() { stock: &stock }).await?;
    create!(Holding::factory() { user: &user, stock: &stock, quantity: 2_000 }).await?;
    create!(Order::factory() { user: &user, stock: &stock, reserved: 100_142 }).await?;

    app.post("/deposits")
        .acting_as(&user)
        .from("/dashboard")
        .form(form("tw", "1000"))
        .await
        .assert_redirect_back_with_errors(&["amount"]);

    update!(user { cash -= 1 }).await?;

    app.post("/deposits")
        .acting_as(&user)
        .from("/dashboard")
        .form(form("tw", "1000"))
        .await
        .assert_redirect_back_without_errors();

    app.assert_database_count("deposits", 1).await;

    Ok(())
}

#[laravel::test]
async fn a_deposit_needs_a_whole_positive_amount(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { cash: 0 }).await?;

    for (amount, message) in [
        ("", "填寫"),
        ("0", "大於 0"),
        ("-1000", "大於 0"),
        ("0.5", "整數"),
        ("1000.5", "整數"),
        ("一千", "整數"),
    ] {
        app.post("/deposits")
            .acting_as(&user)
            .from("/dashboard")
            .form(form("tw", amount))
            .await
            .assert_redirect_back_with_errors(&["amount"])
            .assert_invalid_messages(&[("amount", message)]);
    }

    app.assert_database_count("deposits", 0).await;

    Ok(())
}

#[laravel::test(app = us)]
async fn only_amounts_browsers_cannot_count_exactly_are_too_large(app: Application) -> laravel::Result<()> {
    let mut user = create!(User::factory() { cash: 0, usd_cash: 0 }).await?;

    for (market, amount) in [
        ("tw", "9007199253740992"),
        ("tw", "99999999999999999999"),
        ("us", "90071992517410"),
        ("us", "92233720368547759"),
    ] {
        app.post("/deposits")
            .acting_as(&user)
            .from("/dashboard")
            .form(form(market, amount))
            .await
            .assert_invalid_messages(&[("amount", "金額太大")]);
    }

    app.post("/deposits")
        .acting_as(&user)
        .from("/dashboard")
        .form(form("tw", "9007199253740991"))
        .await
        .assert_redirect_back_without_errors();

    app.post("/deposits")
        .acting_as(&user)
        .from("/dashboard")
        .form(form("tw", "1"))
        .await
        .assert_invalid_messages(&[("amount", "金額太大")]);

    user.refresh().await?;
    assert_eq!(user.cash, 9_007_199_253_740_991);
    assert_eq!(user.usd_cash, 0);

    Ok(())
}

#[laravel::test]
async fn only_the_users_own_deposits_come_off_their_profit(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    create!(Deposit::factory() { user: &user, amount: 200_000 }).await?;
    create!(Deposit::factory() { user: &user, amount: 100_000 }).await?;
    Deposit::factory().create().await?;

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("cash", 1_000_000)
        .equals("deposited", 300_000)
        .equals("profit", -300_000);

    Ok(())
}

#[laravel::test(app = us)]
async fn us_deposits_are_in_dollars_and_leave_taiwans_account_alone(app: Application) -> laravel::Result<()> {
    let mut user = create!(User::factory() { cash: 900_000, usd_cash: 1_000_050 }).await?;

    app.post("/deposits")
        .acting_as(&user)
        .from("/dashboard?market=us")
        .form(form("us", "50000"))
        .await
        .assert_redirect_back_without_errors();

    user.refresh().await?;

    app.get("/dashboard?market=us")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("cash", 6_000_050)
        .equals("profit", -1_999_950)
        .equals("deposited", 5_000_000);

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("cash", 900_000)
        .equals("profit", -100_000)
        .equals("deposited", 0);

    Ok(())
}

#[laravel::test]
async fn the_us_account_cannot_be_topped_up_while_us_stocks_are_off(app: Application) -> laravel::Result<()> {
    let mut user = create!(User::factory() { usd_cash: 0 }).await?;

    app.post("/deposits")
        .acting_as(&user)
        .from("/dashboard")
        .form(form("us", "1000"))
        .await
        .assert_redirect_back_with_errors(&["amount"]);

    user.refresh().await?;
    assert_eq!(user.usd_cash, 0);
    app.assert_database_count("deposits", 0).await;

    Ok(())
}
