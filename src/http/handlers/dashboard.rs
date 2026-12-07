use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::actions;
use crate::models::{Holding, Order, Stock, User};

#[derive(Serialize)]
struct Position {
    value: i64,
    #[serde(flatten)]
    holding: Holding,
}

#[laravel::auth::page(home)]
pub async fn show(Authenticated(mut user): Authenticated<User>) -> laravel::Result<Page> {
    if actions::orders::follow(&user).await? > 0 {
        user.refresh().await?;
    }

    let holdings: Vec<Position> = user
        .holdings()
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
        .with(Order::stock)
        .order_by(Order::id.desc())
        .get()
        .await?;

    let reserved: i64 = orders.iter().map(|order| order.reserved).sum();
    let value: i64 = holdings.iter().map(|position| position.value).sum();

    Ok(inertia::render(
        "Dashboard",
        props! {
            cash => user.cash,
            reserved,
            value,
            profit => user.cash + reserved + value - User::STARTING_CASH,
            holdings,
            orders,
            tradeDate => Order::next_trade_date()?,
        },
    ))
}
