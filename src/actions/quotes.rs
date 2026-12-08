use laravel::http::client::{self, PendingRequest};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::{Deserialize, Deserializer, Serialize};

use crate::config::services::Fugle;

const QUOTE: &str = "https://api.fugle.tw/marketdata/v1.0/stock/intraday/quote/{symbol}";
const CANDLES: &str = "https://api.fugle.tw/marketdata/v1.0/stock/intraday/candles/{symbol}";
const HISTORY: &str = "https://api.fugle.tw/marketdata/v1.0/stock/historical/candles/{symbol}";

/// A price in the order book and the shares waiting at it.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Level {
    pub price: Decimal,
    pub size: i64,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all(deserialize = "camelCase"))]
pub struct Total {
    #[serde(default)]
    pub trade_volume: i64,
}

/// A stock's latest session so far. The prices are missing until it trades.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all(deserialize = "camelCase"))]
pub struct Quote {
    pub date: Date,
    pub reference_price: Option<Decimal>,
    pub open_price: Option<Decimal>,
    pub high_price: Option<Decimal>,
    pub low_price: Option<Decimal>,
    pub last_price: Option<Decimal>,
    pub change: Option<Decimal>,
    pub change_percent: Option<Decimal>,
    #[serde(default)]
    pub bids: Vec<Level>,
    #[serde(default)]
    pub asks: Vec<Level>,
    pub total: Option<Total>,
    #[serde(default)]
    pub is_close: bool,
    #[serde(default, deserialize_with = "microseconds")]
    pub last_updated: Option<Timestamp>,
}

impl Quote {
    /// Like [`crate::models::DailyPrice::is_locked_up`], for the session so far.
    pub fn is_locked_up(&self) -> bool {
        self.trades_at_one_price() && self.change.as_ref().is_some_and(|change| change > &Decimal::from(0))
    }

    /// Like [`crate::models::DailyPrice::is_locked_down`], for the session so far.
    pub fn is_locked_down(&self) -> bool {
        self.trades_at_one_price() && self.change.as_ref().is_some_and(|change| change < &Decimal::from(0))
    }

    fn trades_at_one_price(&self) -> bool {
        self.high_price.is_some() && self.high_price == self.low_price
    }
}

/// The trades of one minute, starting at `start`.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Candle {
    #[serde(rename = "date")]
    pub start: Timestamp,
    pub open: Decimal,
    pub high: Decimal,
    pub low: Decimal,
    pub close: Decimal,
    pub volume: i64,
}

/// A session's candles, one for each minute that traded.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Intraday {
    pub date: Date,
    #[serde(default, rename(deserialize = "data"))]
    pub candles: Vec<Candle>,
}

/// One day's trades in the history, like a [`crate::models::DailyPrice`].
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Day {
    pub date: Date,
    pub open: Decimal,
    pub high: Decimal,
    pub low: Decimal,
    pub close: Decimal,
    #[serde(default)]
    pub change: Option<Decimal>,
    /// Shares, odd lots included.
    pub volume: i64,
}

/// Whether live quotes are on. Without them, orders wait for the day's closing prices.
pub fn enabled() -> bool {
    laravel::config().section::<Fugle>().api_key.is_some()
}

/// Fetches `code`'s quote, from the odd-lot market when `odd_lot` is set. Sizes and volumes come back in shares.
pub async fn quote(code: &str, odd_lot: bool) -> laravel::Result<Quote> {
    let mut quote: Quote = request(QUOTE, code, odd_lot, vec![])?.await?.json()?;
    let shares = shares_per_unit(odd_lot);

    // Market orders wait in the book without a price during the auctions.
    quote.bids.retain(|level| level.price > Decimal::from(0));
    quote.asks.retain(|level| level.price > Decimal::from(0));

    for level in quote.bids.iter_mut().chain(&mut quote.asks) {
        level.size *= shares;
    }

    if let Some(total) = &mut quote.total {
        total.trade_volume *= shares;
    }

    Ok(quote)
}

/// Fetches a candle for each minute `code` traded in its latest session, with volumes in shares.
pub async fn intraday(code: &str, odd_lot: bool) -> laravel::Result<Intraday> {
    let mut intraday: Intraday = request(CANDLES, code, odd_lot, vec![("timeframe", "1")])?
        .await?
        .json()?;

    for candle in &mut intraday.candles {
        candle.volume *= shares_per_unit(odd_lot);
    }

    Ok(intraday)
}

/// Like [`intraday`], for `date`'s session. Fails when the latest session is another day's.
pub async fn candles(code: &str, odd_lot: bool, date: Date) -> laravel::Result<Vec<Candle>> {
    let intraday = intraday(code, odd_lot).await?;

    if intraday.date != date {
        return Err(laravel::Error::msg(format!(
            "{code}'s candles are for {}, not {date}",
            intraday.date
        )));
    }

    Ok(intraday.candles)
}

/// Fetches the days `code` traded in the year up to `to`, oldest first.
pub async fn history(code: &str, to: Date) -> laravel::Result<Vec<Day>> {
    #[derive(Deserialize)]
    struct History {
        #[serde(default)]
        data: Vec<Day>,
    }

    // 富果 serves less than a year at a time.
    let from = to.checked_sub(1.year())?.tomorrow()?;

    let days = request(HISTORY, code, false, vec![])?.query([
        ("from", from.to_string()),
        ("to", to.to_string()),
        ("fields", "open,high,low,close,volume,change".to_owned()),
        ("sort", "asc".to_owned()),
    ]);

    match days.await {
        // 富果 answers 404 when no day in the range traded.
        Err(client::Error::Status(response)) if response.status() == 404 => Ok(Vec::new()),
        response => Ok(response?.json::<History>()?.data),
    }
}

/// The board market counts in lots of 1,000 shares, and the odd-lot market in shares.
fn shares_per_unit(odd_lot: bool) -> i64 {
    if odd_lot { 1 } else { 1_000 }
}

fn request(
    url: &str,
    code: &str,
    odd_lot: bool,
    mut query: Vec<(&'static str, &'static str)>,
) -> laravel::Result<PendingRequest> {
    let config = laravel::config();
    let key = config
        .section::<Fugle>()
        .api_key
        .as_deref()
        .ok_or_else(|| laravel::Error::msg("FUGLE_API_KEY isn't set"))?;

    if odd_lot {
        query.push(("type", "oddlot"));
    }

    Ok(client::get(url)
        .url_parameters([("symbol", code)])
        .query(query)
        .header("X-API-KEY", key)
        .timeout(5.seconds())
        .ensure_successful())
}

/// Reads 富果's times, which count microseconds since the Unix epoch.
fn microseconds<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<Timestamp>, D::Error> {
    Option::<i64>::deserialize(deserializer)?
        .map(Timestamp::from_microsecond)
        .transpose()
        .map_err(serde::de::Error::custom)
}
