use app::http::handlers::{sessions, stocks};
use app::models::{DailyPrice, Holding, Order, Stock, User};
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::civil::date;

#[laravel::test]
async fn guests_are_sent_to_the_login_page(app: Application) -> laravel::Result<()> {
    let stock = Stock::factory().create().await?;

    for uri in [route!(stocks::index)?, route!(stocks::show, &stock)?] {
        app.get(&uri).await.assert_redirect_to(route!(sessions::create)?);
    }

    Ok(())
}

#[laravel::test]
async fn stocks_are_listed_by_the_latest_days_volume(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let quiet = create!(Stock::factory() { name: "冷門股" }).await?;
    let busy = create!(Stock::factory() { name: "熱門股" }).await?;
    let untraded = create!(Stock::factory() { name: "沒成交股" }).await?;

    for (stock, day, volume) in [
        (&quiet, 1, 9_000_000),
        (&quiet, 2, 1_000),
        (&busy, 2, 5_000_000),
        (&untraded, 1, 8_000_000),
    ] {
        create!(DailyPrice::factory() { stock, date: date(2026, 12, day), volume }).await?;
    }

    app.get("/stocks")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("stocks/Index")
        .has_count("stocks.data", 3)
        .equals("stocks.data.0.name", "熱門股")
        .equals("stocks.data.1.name", "冷門股")
        .equals("stocks.data.1.latest_price.date", "2026-12-02")
        .equals("stocks.data.2.name", "沒成交股")
        .equals("stocks.data.2.latest_price.date", "2026-12-01");

    Ok(())
}

#[laravel::test]
async fn stocks_can_be_searched_by_code_or_name(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    create!(Stock::factory() { code: "2330", name: "台積電" }).await?;
    create!(Stock::factory() { code: "2317", name: "鴻海" }).await?;

    for query in ["2330", "積電"] {
        app.get(format!("/stocks?q={query}"))
            .acting_as(&user)
            .await
            .assert_inertia()
            .has_count("stocks.data", 1)
            .equals("stocks.data.0.code", "2330")
            .equals("filters.q", query);
    }

    Ok(())
}

#[laravel::test]
async fn a_stock_page_shows_recent_prices_and_what_can_be_sold(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let stock = Stock::factory().create().await?;

    for day in [1, 2] {
        create!(DailyPrice::factory() { stock: &stock, date: date(2026, 12, day) }).await?;
    }

    create!(Holding::factory() { user: &user, stock: &stock, quantity: 3_000 }).await?;
    create!(Order::factory().sell() { user: &user, stock: &stock, quantity: 1_000 }).await?;
    create!(Order::factory() { user: &user, stock: &stock, quantity: 1_000 }).await?;

    app.get(&route!(stocks::show, &stock)?)
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("stocks/Show")
        .equals("stock.code", stock.code.as_str())
        .has_count("prices", 2)
        .equals("prices.0.date", "2026-12-02")
        .equals("cash", 1_000_000)
        .equals("sellable", 2_000)
        .equals("watched", false)
        // 富果's history and minute candles are only for live mode.
        .missing("history")
        .missing("intraday");

    Ok(())
}

#[laravel::test]
async fn watched_stocks_are_kept_for_each_user(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let stock = Stock::factory().create().await?;
    create!(Stock::factory() { name: "其他股" }).await?;

    for _ in 0..2 {
        app.post(&route!(stocks::watch::store, &stock)?)
            .acting_as(&user)
            .from("/stocks")
            .await
            .assert_redirect_back();
    }

    app.get("/stocks?watched=true")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("stocks.data", 1)
        .equals("stocks.data.0.code", stock.code.as_str())
        .equals("watched", json!([stock.id]));

    let other_user = User::factory().create().await?;

    app.get("/stocks?watched=true")
        .acting_as(&other_user)
        .await
        .assert_inertia()
        .has_count("stocks.data", 0);

    app.delete(&route!(stocks::watch::destroy, &stock)?)
        .acting_as(&user)
        .from("/stocks")
        .await
        .assert_redirect_back();

    app.assert_database_count("stock_user", 0).await;

    Ok(())
}
