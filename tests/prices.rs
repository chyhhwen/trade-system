use app::actions::prices;
use app::models::{DailyPrice, Stock, StockKind};
use laravel::http::client;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::date;

const TSMC: &str =
    r#""1151202","2330","台積電","30189343","69851855069","2340.00","2350.00","2280.00","2310.00","-30.0000","83523""#;
const ETF: &str =
    r#""1151202","0050","元大台灣50","81234567","7900000000","97.00","97.90","96.50","97.30","0.3000","60123""#;
const UNTRADED: &str = r#""1151202","2321","東訊","1046","30333","","","","","0.0000","23""#;
const TDR: &str = r#""1151202","9103","美德醫療-DR","1000","3000","3.00","3.00","3.00","3.00","0.0000","1""#;

fn price_file(rows: &[&str]) -> String {
    let header = "日期,證券代號,證券名稱,成交股數,成交金額,開盤價,最高價,最低價,收盤價,漲跌價差,成交筆數";

    format!("{header}\r\n{}\r\n", rows.join("\r\n"))
}

#[laravel::test]
async fn prices_are_imported(app: Application) -> laravel::Result<()> {
    let _http = client::fake().with("www.twse.com.tw/*", price_file(&[ETF, UNTRADED, TSMC, TDR]));

    app.command("prices:import")
        .await
        .assert_successful()
        .assert_error_output_contains("2026-12-02");

    let tsmc = Stock::query().filter(Stock::code.eq("2330")).first_or_fail().await?;
    let price = DailyPrice::query()
        .filter(DailyPrice::stock_id.eq(tsmc.id))
        .first_or_fail()
        .await?;

    assert_eq!(tsmc.name, "台積電");
    assert_eq!(tsmc.kind, StockKind::Common);
    assert_eq!(price.date.to_string(), "2026-12-02");
    assert_eq!(price.open.to_string(), "2340.00");
    assert_eq!(price.high.to_string(), "2350.00");
    assert_eq!(price.low.to_string(), "2280.00");
    assert_eq!(price.close.to_string(), "2310.00");
    assert_eq!(price.change.to_string(), "-30.00");
    assert_eq!(price.volume, 30_189_343);

    app.assert_database_has("stocks", json!({ "code": "0050", "kind": "etf" }))
        .await;
    app.assert_database_has("stocks", json!({ "code": "2321" })).await;
    app.assert_database_missing("stocks", json!({ "code": "9103" })).await;
    app.assert_database_count("daily_prices", 2).await;

    Ok(())
}

#[laravel::test]
async fn importing_the_same_day_again_updates_it(app: Application) {
    let correction = TSMC.replace("2310.00", "2315.00").replace("台積電", "台積");
    let _http = client::fake().with(
        "www.twse.com.tw/*",
        client::sequence()
            .push(price_file(&[TSMC]))
            .push(price_file(&[&correction])),
    );

    for _ in 0..2 {
        app.command("prices:import").await.assert_successful();
    }

    app.assert_database_count("stocks", 1).await;
    app.assert_database_count("daily_prices", 1).await;
    app.assert_database_has("stocks", json!({ "code": "2330", "name": "台積" }))
        .await;
    app.assert_database_has("daily_prices", json!({ "close": "2315.00" }))
        .await;
}

#[laravel::test]
async fn an_unreadable_change_does_not_stop_the_import(app: Application) {
    let ex_dividend = ETF.replace("\"0.3000\"", "\"X0.0000\"");
    let _http = client::fake().with("www.twse.com.tw/*", price_file(&[&ex_dividend]));

    app.command("prices:import").await.assert_successful();

    app.assert_database_has("daily_prices", json!({ "close": "97.30", "change": "0.00" }))
        .await;
}

#[laravel::test]
async fn an_unreadable_price_file_changes_nothing(app: Application) {
    for contents in ["<html><body>系統維護中</body></html>", ""] {
        let _http = client::fake().with("www.twse.com.tw/*", contents);

        app.command("prices:import").await.assert_failed();
    }

    app.assert_database_count("stocks", 0).await;
}

/// A time in Taipei in the week of Monday 2026-12-07.
fn taipei(day: i8, hour: i8, minute: i8) -> laravel::Result<Timestamp> {
    Ok(date(2026, 12, day)
        .at(hour, minute, 0, 0)
        .in_tz("Asia/Taipei")?
        .timestamp())
}

async fn store_prices_for(day: i8) -> laravel::Result<()> {
    create!(DailyPrice::factory() { date: date(2026, 12, day) }).await?;

    Ok(())
}

#[laravel::test]
async fn an_import_is_due_once_the_days_file_should_be_out(app: Application) -> laravel::Result<()> {
    store_prices_for(4).await?;

    app.travel_to(taipei(7, 15, 59)?);
    assert!(!prices::are_due().await?);

    app.travel_to(taipei(7, 16, 0)?);
    assert!(prices::are_due().await?);

    Ok(())
}

#[laravel::test]
async fn a_site_started_after_a_missed_day_imports_at_once(app: Application) -> laravel::Result<()> {
    store_prices_for(3).await?;
    app.travel_to(taipei(7, 9, 0)?);

    assert!(prices::are_due().await?);

    Ok(())
}

#[laravel::test]
async fn an_empty_database_imports_at_once(app: Application) -> laravel::Result<()> {
    app.travel_to(taipei(7, 9, 0)?);

    assert!(prices::are_due().await?);

    Ok(())
}

#[laravel::test]
async fn weekends_bring_no_new_file(app: Application) -> laravel::Result<()> {
    store_prices_for(4).await?;

    for (day, hour) in [(5, 20), (6, 20), (7, 12)] {
        app.travel_to(taipei(day, hour, 0)?);

        assert!(!prices::are_due().await?, "2026-12-{day:02} {hour}:00");
    }

    Ok(())
}

#[laravel::test]
async fn tries_are_an_hour_apart_while_the_file_is_late(app: Application) -> laravel::Result<()> {
    store_prices_for(4).await?;

    app.travel_to(taipei(7, 16, 0)?);
    assert!(prices::are_due().await?);

    app.travel_to(taipei(7, 16, 59)?);
    assert!(!prices::are_due().await?);

    app.travel_to(taipei(7, 17, 0)?);
    assert!(prices::are_due().await?);

    Ok(())
}

#[test]
fn stock_codes_tell_what_can_be_traded() {
    for code in ["1101", "2330", "8996"] {
        assert_eq!(StockKind::from_code(code), Some(StockKind::Common), "{code}");
    }

    for code in ["0050", "006208", "00400A", "00631L", "00632R", "00635U", "00981T"] {
        assert_eq!(StockKind::from_code(code), Some(StockKind::Etf), "{code}");
    }

    for code in [
        "9103", "910322", "2881A", "2887Z1", "01001T", "020011", "02001L", "00625K", "00710B", "00982D",
    ] {
        assert_eq!(StockKind::from_code(code), None, "{code}");
    }
}
