use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;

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
    let prices = stock.prices().order_by(DailyPrice::date.desc()).limit(20).get().await?;

    let watched = user
        .watched_stocks()
        .query()
        .filter(Stock::id.eq(stock.id))
        .exists()
        .await?;

    head::merge(Head::new().title(format!("{} {}", stock.code, stock.name)));

    Ok(inertia::render(
        "stocks/Show",
        props! {
            prices,
            watched,
            cash => user.cash,
            sellable => user.sellable(&stock).await?,
            stock,
        },
    ))
}
