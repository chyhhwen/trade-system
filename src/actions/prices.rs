use std::collections::HashMap;

use laravel::http::client;
use laravel::model::row;
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::civil::Date;
use serde::Deserialize;

use crate::models::{DailyPrice, Stock, StockKind};

/// The exchange's open data file. It holds one day, which is a day fresher here than on openapi.twse.com.tw.
const SOURCE: &str = "https://www.twse.com.tw/exchangeReport/STOCK_DAY_ALL?response=open_data";

// The fields stay text because the csv crate reads numbers as floats, which can't hold every price exactly.
#[derive(Deserialize)]
struct Quote {
    #[serde(rename = "日期")]
    date: String,
    #[serde(rename = "證券代號")]
    code: String,
    #[serde(rename = "證券名稱")]
    name: String,
    #[serde(rename = "成交股數")]
    volume: String,
    #[serde(rename = "開盤價")]
    open: String,
    #[serde(rename = "最高價")]
    high: String,
    #[serde(rename = "最低價")]
    low: String,
    #[serde(rename = "收盤價")]
    close: String,
    #[serde(rename = "漲跌價差")]
    change: String,
}

/// Saves the latest closing prices and returns the day they're for.
pub async fn import() -> laravel::Result<Date> {
    let response = client::get(SOURCE)
        .timeout(30.seconds())
        .retry(3, 1.seconds())
        .ensure_successful()
        .await?;

    let mut quotes = Vec::new();

    for quote in csv::Reader::from_reader(response.text().as_bytes()).deserialize::<Quote>() {
        let quote = quote.context("the price file isn't in the expected format")?;

        if let Some(kind) = StockKind::from_code(&quote.code) {
            quotes.push((quote, kind));
        }
    }

    let Some((first, _)) = quotes.first() else {
        return Err(laravel::Error::msg("the price file has no stocks"));
    };

    let date = parse_date(&first.date)?;

    let stocks = quotes.iter().map(|(quote, kind)| {
        row!(Stock {
            code: &quote.code,
            name: &quote.name,
            kind: *kind
        })
    });

    Stock::upsert(stocks, [Stock::code], (Stock::name, Stock::kind)).await?;

    let ids: HashMap<String, i64> = Stock::query()
        .get()
        .await?
        .into_iter()
        .map(|stock| (stock.code, stock.id))
        .collect();

    let mut prices = Vec::new();

    for (quote, _) in quotes.iter().filter(|(quote, _)| !quote.close.is_empty()) {
        let price = |text: &str| {
            text.parse::<Decimal>()
                .with_context(|| format!("{} has a bad price", quote.code))
        };

        prices.push(row!(DailyPrice {
            stock_id: ids[&quote.code],
            date: date,
            open: price(&quote.open)?,
            high: price(&quote.high)?,
            low: price(&quote.low)?,
            close: price(&quote.close)?,
            // The change is only shown, or used to tell a locked stock, so an odd one shouldn't stop everyone's orders.
            change: quote.change.parse::<Decimal>().unwrap_or_default(),
            volume: quote.volume.parse::<i64>()?,
        }));
    }

    DailyPrice::upsert(
        prices,
        (DailyPrice::stock_id, DailyPrice::date),
        (
            DailyPrice::open,
            DailyPrice::high,
            DailyPrice::low,
            DailyPrice::close,
            DailyPrice::change,
            DailyPrice::volume,
        ),
    )
    .await?;

    Ok(date)
}

/// Reads a date with a Minguo year, such as `1151202` for 2026-12-02.
fn parse_date(text: &str) -> laravel::Result<Date> {
    let number: i32 = text.parse().with_context(|| format!("{text:?} isn't a date"))?;

    Ok(Date::new(
        i16::try_from(number / 10_000 + 1911)?,
        i8::try_from(number / 100 % 100)?,
        i8::try_from(number % 100)?,
    )?)
}
