use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::actions;
use crate::http::handlers::MarketQuery;
use crate::models::{Holding, Market, Order, Stock, User};

#[derive(Serialize)]
struct Position {
    value: i64,
    #[serde(flatten)]
    holding: Holding,
}

#[laravel::auth::page(home)]
pub async fn show(
    Authenticated(mut user): Authenticated<User>,
    Query(query): Query<MarketQuery>,
) -> laravel::Result<Page> {
    let market = query.market();

    if market == Market::Tw && actions::orders::follow(&user).await? > 0 {
        user.refresh().await?;
    }

    let holdings: Vec<Position> = user
        .holdings()
        .has_where(Holding::stock, Stock::market.eq(market))
        .with(Holding::stock.with(Stock::latest_price))
        .order_by(Holding::id)
        .get()
        .await?
        .into_iter()
        .map(|holding| Position {
            value: holding.value(),
            holding,
        })
        .collect();

    let orders = user
        .orders()
        .filter(Order::pending())
        .has_where(Order::stock, Stock::market.eq(market))
        .with(Order::stock)
        .order_by(Order::id.desc())
        .get()
        .await?;

    let deposited = user.deposited(market).await?;
    let cash = user.cash_for(market);
    let reserved: i64 = orders.iter().map(|order| order.reserved).sum();
    let value: i64 = holdings.iter().map(|position| position.value).sum();

    Ok(inertia::render(
        "Dashboard",
        props! {
            market,
            cash,
            reserved,
            value,
            deposited,
            profit => cash + reserved + value - market.starting_cash() - deposited,
            holdings,
            orders,
            tradeDate => Order::next_trade_date(market)?,
        },
    ))
}
