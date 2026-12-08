use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::actions::quotes::{self, Day, Intraday, Quote};
use crate::models::{DailyPrice, Stock, User};

pub mod watch;

#[laravel::query]
#[derive(Serialize)]
pub struct StockFilters {
    #[default]
    #[validate(max_length(50))]
    q: String,
    #[default]
    watched: bool,
}

pub async fn index(user: Authenticated<User>, Query(filters): Query<StockFilters>) -> laravel::Result<Page> {
    let watched = user.watched_stocks().query().pluck(Stock::id).await?;
    let latest_date = DailyPrice::query().select_column(DailyPrice::date.max());

    let stocks = Stock::query()
        .left_join(
            "daily_prices",
            DailyPrice::stock_id.eq(Stock::id) & DailyPrice::date.eq(latest_date),
        )
        .filter(Stock::code.starts_with(&filters.q) | Stock::name.contains(&filters.q))
        .filter(filters.watched.then(|| Stock::id.is_in(&watched)))
        .order_by(DailyPrice::volume.desc())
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

    let code = stock.code.clone();
    let history_code = stock.code.clone();
    let intraday_code = stock.code.clone();

    Ok(inertia::render(
        "stocks/Show",
        props! {
            prices,
            watched,
            cash => user.cash,
            sellable => user.sellable(&stock).await?,
            quote => inertia::lazy(async move || live_quote(&code).await),
            // 富果's history reaches back further than the imported prices, but only its key's owner may see it.
            if quotes::enabled() {
                history => inertia::defer(async move || live_history(&history_code).await),
                intraday => inertia::optional(async move || live_intraday(&intraday_code).await),
            }
            stock,
        },
    ))
}

/// The board market's live quote, or `None` when live quotes are off or can't be fetched.
async fn live_quote(code: &str) -> Option<Quote> {
    if !quotes::enabled() {
        return None;
    }

    quotes::quote(code, false)
        .await
        .inspect_err(|error| tracing::warn!(%error, code, "The live quote couldn't be fetched"))
        .ok()
}

/// The year's days up to today, or `None` when they can't be fetched and the chart falls back to the imported prices.
async fn live_history(code: &str) -> laravel::Result<Option<Vec<Day>>> {
    let today = laravel::now().in_tz("Asia/Taipei")?.date();

    Ok(quotes::history(code, today)
        .await
        .inspect_err(|error| tracing::warn!(%error, code, "The price history couldn't be fetched"))
        .ok())
}

/// The latest session's minute candles, or `None` when they can't be fetched.
async fn live_intraday(code: &str) -> Option<Intraday> {
    quotes::intraday(code, false)
        .await
        .inspect_err(|error| tracing::warn!(%error, code, "The minute candles couldn't be fetched"))
        .ok()
}
