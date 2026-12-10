use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::actions::quotes::{self, Day, Intraday, Quote};
use crate::actions::{prices, us_prices};
use crate::models::{DailyPrice, Market, Stock, User};

pub mod watch;

#[laravel::query]
#[derive(Serialize)]
pub struct StockFilters {
    #[default]
    #[validate(max_length(50))]
    q: String,
    #[default]
    watched: bool,
    #[default]
    market: Market,
}

pub async fn index(user: Authenticated<User>, Query(mut filters): Query<StockFilters>) -> laravel::Result<Page> {
    if !us_prices::enabled() {
        filters.market = Market::Tw;
    }

    let watched = user.watched_stocks().query().pluck(Stock::id).await?;

    let mut stocks = Stock::query()
        .filter(Stock::market.eq(filters.market))
        .filter(Stock::code.starts_with(&filters.q) | Stock::name.contains(&filters.q))
        .filter(filters.watched.then(|| Stock::id.is_in(&watched)));

    // The most traded on the latest day come first.
    if let Some(latest_date) = prices::latest_date(filters.market).await? {
        stocks = stocks
            .left_join(
                "daily_prices",
                DailyPrice::stock_id.eq(Stock::id) & DailyPrice::date.eq(latest_date),
            )
            .order_by(DailyPrice::volume.desc());
    }

    let stocks = stocks
        .order_by(Stock::code)
        .with(Stock::latest_price)
        .paginate(50)
        .await?
        .with_query_string();

    Ok(inertia::render("stocks/Index", props! { stocks, filters, watched }))
}

pub async fn show(user: Authenticated<User>, stock: Stock) -> laravel::Result<Page> {
    // About a year of sessions, for the chart.
    let prices = stock
        .prices()
        .order_by(DailyPrice::date.desc())
        .limit(250)
        .get()
        .await?;

    let watched = user
        .watched_stocks()
        .query()
        .filter(Stock::id.eq(stock.id))
        .exists()
        .await?;

    head::merge(Head::new().title(format!("{} {}", stock.code, stock.name)));

    // The live data and the longer history are only for their keys' owner to see.
    let is_live = stock.market == Market::Tw && quotes::enabled();
    let has_history = match stock.market {
        Market::Tw => quotes::enabled(),
        Market::Us => us_prices::enabled(),
    };

    let quoted = stock.clone();
    let charted = stock.clone();
    let intraday_code = stock.code.clone();

    Ok(inertia::render(
        "stocks/Show",
        props! {
            prices,
            watched,
            cash => user.cash_for(stock.market),
            sellable => user.sellable(&stock).await?,
            quote => inertia::lazy(async move || live_quote(&quoted).await),
            if has_history {
                history => inertia::defer(async move || history(&charted).await),
            }
            if is_live {
                intraday => inertia::optional(async move || live_intraday(&intraday_code).await),
            }
            stock,
        },
    ))
}

/// The board market's live quote, or `None` when live quotes are off, the stock isn't Taiwanese, or the quote can't
/// be fetched.
async fn live_quote(stock: &Stock) -> Option<Quote> {
    if stock.market != Market::Tw || !quotes::enabled() {
        return None;
    }

    quotes::quote(&stock.code, false)
        .await
        .inspect_err(|error| tracing::warn!(%error, code = stock.code, "The live quote couldn't be fetched"))
        .ok()
}

/// The year's days up to today, or `None` when they can't be fetched and the chart falls back to the imported prices.
async fn history(stock: &Stock) -> laravel::Result<Option<Vec<Day>>> {
    if stock.market == Market::Us {
        return us_prices::history(&stock.code).await;
    }

    Ok(quotes::history(&stock.code, Market::Tw.today()?)
        .await
        .inspect_err(|error| tracing::warn!(%error, code = stock.code, "The price history couldn't be fetched"))
        .ok())
}

/// The latest session's minute candles, or `None` when they can't be fetched.
async fn live_intraday(code: &str) -> Option<Intraday> {
    quotes::intraday(code, false)
        .await
        .inspect_err(|error| tracing::warn!(%error, code, "The minute candles couldn't be fetched"))
        .ok()
}
