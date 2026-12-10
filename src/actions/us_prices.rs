use std::collections::HashMap;

use laravel::cache;
use laravel::db;
use laravel::http::client::{self, PendingRequest};
use laravel::model::{row, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::task;
use laravel::time::civil::{Date, Time, time};
use laravel::time::{ExactDuration, Timestamp};
use serde::Deserialize;
use serde::de::DeserializeOwned;

use crate::actions::quotes::Day;
use crate::actions::{orders, prices};
use crate::config::services::Massive;
use crate::models::{DailyPrice, Holding, Market, Stock, StockKind, User};

const GROUPED: &str = "https://api.massive.com/v2/aggs/grouped/locale/us/market/stocks/{date}";
const TICKERS: &str = "https://api.massive.com/v3/reference/tickers";
const SPLITS: &str = "https://api.massive.com/v3/reference/splits";
const HISTORY: &str = "https://api.massive.com/v2/aggs/ticker/{ticker}/range/1/day/{from}/{to}";

/// By then a day's bars are complete, after-hours trades included.
const PUBLISHED_AT: Time = time(20, 0, 0, 0);

/// The listings that trade here, by Massive's types: common stocks and ADRs of them, and ETFs, exchange-traded
/// vehicles such as gold trusts, and single-stock ETFs.
const TYPES: [(&str, StockKind); 5] = [
    ("CS", StockKind::Common),
    ("ADRC", StockKind::Common),
    ("ETF", StockKind::Etf),
    ("ETV", StockKind::Etf),
    ("ETS", StockKind::Etf),
];

/// Set for a week after the listings are saved, so new ones show up within a week.
const LISTED: &str = "us-prices:listed";

/// One day's trades in an aggregate. The grouped one names its ticker.
#[derive(Deserialize)]
struct Bar {
    #[serde(rename = "T", default)]
    ticker: String,
    #[serde(rename = "t")]
    start: i64,
    #[serde(rename = "o")]
    open: Option<Decimal>,
    #[serde(rename = "h")]
    high: Option<Decimal>,
    #[serde(rename = "l")]
    low: Option<Decimal>,
    #[serde(rename = "c")]
    close: Option<Decimal>,
    #[serde(rename = "v")]
    volume: Option<Decimal>,
}

impl Bar {
    /// The bar as `date`'s, with its prices in cents and whole shares, or `None` when a price is missing, rounds to
    /// nothing, or doesn't fit the price columns.
    fn day(&self, date: Date) -> Option<Day> {
        let cents = |price: &Option<Decimal>| {
            let price = price.as_ref()?.round(2);

            (price > Decimal::from(0) && price < Decimal::from(1_000_000)).then_some(price)
        };

        Some(Day {
            date,
            open: cents(&self.open)?,
            high: cents(&self.high)?,
            low: cents(&self.low)?,
            close: cents(&self.close)?,
            change: None,
            volume: self.volume.as_ref()?.to_i64()?,
        })
    }

    /// The session of a bar in a ticker's aggregates. Massive stamps most with the midnight that starts it in New
    /// York, but its latest few with 02:00 UTC that day, which is still the evening before in New York: the date in
    /// UTC is right for both.
    fn session(&self) -> Option<Date> {
        Some(Timestamp::from_millisecond(self.start).ok()?.in_tz("UTC").ok()?.date())
    }
}

/// A split taking effect at `execution_date`'s open, which turns `split_from` shares into `split_to`.
#[derive(Deserialize)]
struct Split {
    execution_date: Date,
    split_from: Decimal,
    split_to: Decimal,
    ticker: String,
}

/// Whether US stocks are on. Without a Massive key they don't show, and orders for them wait.
pub fn enabled() -> bool {
    laravel::config().section::<Massive>().api_key.is_some()
}

/// Whether an import could bring newer prices: US stocks are on, the stored prices are older than the last weekday
/// whose bars should be out by now, and no import was tried in the past hour. Holidays look like trading days here,
/// so during one this tries once an hour until the next trading day's bars come out.
pub async fn are_due() -> laravel::Result<bool> {
    if !enabled() {
        return Ok(false);
    }

    let expected = Market::Us.last_weekday_by(PUBLISHED_AT)?;
    let stored = prices::latest_date(Market::Us).await?;

    Ok(stored.is_none_or(|date| date < expected) && cache::add("us-prices:import-tried", true, 1.hour()).await?)
}

/// Saves the bars of each weekday after the stored ones that Massive has published, then takes the day's splits and
/// settles the orders that waited for it. The first import starts a week back. Returns the days it saved, each with
/// how many orders it settled; a weekday without bars was a holiday.
pub async fn import() -> laravel::Result<Vec<(Date, usize)>> {
    let listed = Stock::query().filter(Stock::market.eq(Market::Us)).exists().await?;

    if !listed || !cache::has(LISTED).await? {
        list_stocks().await?;
        cache::put(LISTED, true, 7.days()).await?;
    }

    let expected = Market::Us.last_weekday_by(PUBLISHED_AT)?;
    let mut date = match prices::latest_date(Market::Us).await? {
        Some(stored) => stored.tomorrow()?,
        None => expected.checked_sub(1.week())?,
    };

    if date > expected {
        return Ok(Vec::new());
    }

    let stocks = Stock::query()
        .filter(Stock::market.eq(Market::Us))
        .with(Stock::latest_price)
        .get()
        .await?;
    let ids: HashMap<&str, i64> = stocks.iter().map(|stock| (stock.code.as_str(), stock.id)).collect();
    let mut closes: HashMap<i64, Decimal> = stocks
        .iter()
        .filter_map(|stock| Some((stock.id, stock.latest_price.as_ref()?.close.clone())))
        .collect();

    let splits = splits(date, expected).await?;
    let mut imported = Vec::new();

    while date <= expected {
        if date.is_weekend() {
            date = date.tomorrow()?;
            continue;
        }

        let Some(bars) = grouped(date).await? else {
            break;
        };

        if !bars.is_empty() {
            let splitting: Vec<&Split> = splits
                .iter()
                .filter(|split| split.execution_date == date && ids.contains_key(split.ticker.as_str()))
                .collect();

            save(date, &bars, &ids, &mut closes, &splitting).await?;

            for split in splitting {
                apply(
                    split,
                    ids[split.ticker.as_str()],
                    closes.get(&ids[split.ticker.as_str()]),
                )
                .await?;
            }

            imported.push((date, orders::settle(Market::Us, date).await?));
        }

        date = date.tomorrow()?;
    }

    Ok(imported)
}

/// The year of days up to yesterday for `code`'s chart, adjusted for splits, or `None` when they can't be fetched
/// right now: a page doesn't wait for a free request, so the chart shows the imported prices alone until one is.
pub async fn history(code: &str) -> laravel::Result<Option<Vec<Day>>> {
    #[derive(Deserialize)]
    struct History {
        #[serde(default)]
        results: Vec<Bar>,
    }

    let to = Market::Us.today()?.yesterday()?;
    let key = format!("us-prices:history:{code}:{to}");

    if let Some(days) = cache::get(&key).await? {
        return Ok(Some(days));
    }

    if take_turn().await?.is_some() {
        return Ok(None);
    }

    let from = to.checked_sub(1.year())?.tomorrow()?;
    let (from, to) = (from.to_string(), to.to_string());

    let history = request(HISTORY)?
        .url_parameters([("ticker", code), ("from", &from), ("to", &to)])
        .query([("adjusted", "true"), ("sort", "asc"), ("limit", "5000")])
        .await;

    match history
        .map_err(laravel::Error::from)
        .and_then(|response| Ok(response.json::<History>()?))
    {
        Ok(history) => {
            let days: Vec<Day> = history
                .results
                .iter()
                .filter_map(|bar| bar.day(bar.session()?))
                .collect();

            cache::put(&key, &days, 12.hours()).await?;

            Ok(Some(days))
        }
        Err(error) => {
            tracing::warn!(%error, code, "The US price history couldn't be fetched");

            Ok(None)
        }
    }
}

/// Saves the stocks and ETFs listed in the US, which the grouped bars name only by ticker.
async fn list_stocks() -> laravel::Result<()> {
    #[derive(Deserialize)]
    struct Listing {
        ticker: String,
        #[serde(default)]
        name: String,
    }

    for (code, kind) in TYPES {
        let first = request(TICKERS)?.query([
            ("market", "stocks"),
            ("type", code),
            ("active", "true"),
            ("limit", "1000"),
        ]);

        let listings: Vec<Listing> = every_page(first).await?;

        for listings in listings.chunks(1_000) {
            let stocks = listings
                .iter()
                .filter(|listing| listing.ticker.len() <= 10)
                .map(|listing| {
                    row!(Stock {
                        code: &listing.ticker,
                        name: listing.name.chars().take(255).collect::<String>(),
                        kind,
                        market: Market::Us,
                    })
                });

            Stock::upsert(stocks, [Stock::code], (Stock::name, Stock::kind)).await?;
        }
    }

    Ok(())
}

/// Every US listing's bars for `date`, empty when the market was closed, or `None` when Massive hasn't published them.
async fn grouped(date: Date) -> laravel::Result<Option<Vec<Bar>>> {
    #[derive(Deserialize)]
    struct Grouped {
        #[serde(default)]
        results: Vec<Bar>,
    }

    wait_for_turn().await?;

    let date = date.to_string();
    let grouped = request(GROUPED)?
        .url_parameters([("date", date.as_str())])
        .query([("adjusted", "false")])
        .await;

    match grouped {
        // Massive refuses a day's bars until its end of day.
        Err(client::Error::Status(response)) if response.status() == 403 => Ok(None),
        grouped => Ok(Some(grouped?.json::<Grouped>()?.results)),
    }
}

/// The splits that take effect from `from` to `to`.
async fn splits(from: Date, to: Date) -> laravel::Result<Vec<Split>> {
    let first = request(SPLITS)?.query([
        ("execution_date.gte", from.to_string()),
        ("execution_date.lte", to.to_string()),
        ("limit", "1000".to_owned()),
    ]);

    every_page(first).await
}

/// Saves `date`'s bars for the stocks in `ids`, with each one's change from its previous close in `closes`, which
/// then holds `date`'s. A stock splitting that day changes from its previous close as the split converts it.
async fn save(
    date: Date,
    bars: &[Bar],
    ids: &HashMap<&str, i64>,
    closes: &mut HashMap<i64, Decimal>,
    splitting: &[&Split],
) -> laravel::Result<()> {
    let mut days = Vec::new();

    for bar in bars {
        let (Some(&stock_id), Some(mut day)) = (ids.get(bar.ticker.as_str()), bar.day(date)) else {
            continue;
        };

        let split = splitting.iter().find(|split| split.ticker == bar.ticker);
        let previous = closes.get(&stock_id).map(|close| match split {
            Some(split) => close * &split.split_from / &split.split_to,
            None => close.clone(),
        });

        day.change = previous.map(|previous| (&day.close - previous).round(2));
        closes.insert(stock_id, day.close.clone());
        days.push((stock_id, day));
    }

    for days in days.chunks(1_000) {
        let prices = days.iter().map(|(stock_id, day)| {
            row!(DailyPrice {
                stock_id: *stock_id,
                date: date,
                open: day.open.clone(),
                high: day.high.clone(),
                low: day.low.clone(),
                close: day.close.clone(),
                change: day.change.clone().unwrap_or_default(),
                volume: day.volume,
            })
        });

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
    }

    Ok(())
}

/// Splits every holding of the stock, paying a fraction of a share left over in cash at `close`, the day's, and
/// cancels the stock's waiting orders, whose prices and share counts were for before the split.
async fn apply(split: &Split, stock_id: i64, close: Option<&Decimal>) -> laravel::Result<()> {
    if split.split_from <= Decimal::from(0) || split.split_to <= Decimal::from(0) {
        return Ok(());
    }

    orders::cancel_all(&Stock::find_or_fail(stock_id).await?).await?;

    let holdings = Holding::query()
        .filter(Holding::stock_id.eq(stock_id))
        .order_by(Holding::id)
        .get()
        .await?;

    for holding in holdings {
        db::transaction(async |_| {
            let mut user = User::lock(holding.user_id).await?;

            let Some(mut holding) = Holding::query().filter(Holding::id.eq(holding.id)).first().await? else {
                return Ok(());
            };

            let shares = Decimal::from(holding.quantity) * &split.split_to / &split.split_from;
            let whole = shares.to_i64().unwrap_or(0);
            let fraction = &shares - Decimal::from(whole);
            let cash = close.map_or(0, |close| (close * fraction * Decimal::from(100)).to_i64().unwrap_or(0));

            if whole == 0 {
                holding.delete().await?;
            } else {
                let cost = (Decimal::from(holding.cost) * Decimal::from(whole) / shares)
                    .to_i64()
                    .unwrap_or(holding.cost);

                update!(holding { quantity: whole, cost }).await?;
            }

            user.add_cash(Market::Us, cash).await
        })
        .await?;
    }

    Ok(())
}

/// Every result of a listing, following its pages.
async fn every_page<T: DeserializeOwned>(first: PendingRequest) -> laravel::Result<Vec<T>> {
    #[derive(Deserialize)]
    struct Page<T> {
        #[serde(default = "Vec::new")]
        results: Vec<T>,
        next_url: Option<String>,
    }

    let mut results = Vec::new();
    let mut next = Some(first);

    while let Some(pending) = next {
        wait_for_turn().await?;

        let page: Page<T> = pending.await?.json()?;

        results.extend(page.results);
        next = page.next_url.as_deref().map(request).transpose()?;
    }

    Ok(results)
}

/// Waits until a request fits within the plan's limit.
async fn wait_for_turn() -> laravel::Result<()> {
    while let Some(wait) = take_turn().await? {
        task::sleep(wait).await;
    }

    Ok(())
}

/// Takes a turn to send a request, or returns how long until the next one is free. The cache keeps the turns, so the
/// site and its scheduled imports share the plan's limit.
async fn take_turn() -> laravel::Result<Option<ExactDuration>> {
    let per_minute = laravel::config().section::<Massive>().requests_per_minute;

    if per_minute == 0 {
        return Ok(None);
    }

    // Evenly spaced, and a little under the limit, so Massive never counts one too many within a minute.
    let spacing = Limit::per(1, i64::from(65_000 / per_minute).milliseconds());

    Ok(rate_limit::attempt("massive", spacing)
        .await?
        .err()
        .map(|throttled| throttled.retry_after()))
}

fn request(url: &str) -> laravel::Result<PendingRequest> {
    let config = laravel::config();
    let key = config
        .section::<Massive>()
        .api_key
        .as_deref()
        .ok_or_else(|| laravel::Error::msg("MASSIVE_API_KEY isn't set"))?;

    Ok(client::get(url)
        .header("Authorization", format!("Bearer {key}"))
        .timeout(30.seconds())
        .ensure_successful())
}
