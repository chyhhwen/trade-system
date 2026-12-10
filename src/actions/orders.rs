use std::collections::BTreeMap;
use std::slice;

use laravel::db;
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::time::civil::Date;

use crate::actions::quotes::{self, Candle, Quote};
use crate::models::{DailyPrice, Holding, Market, Order, OrderStatus, Side, Stock, User};

/// Cancels an order while its session still takes orders, as [`Order::next_trade_date`] decides, and returns whether
/// it did. With live quotes, follow the order first, so that trades it has already made aren't undone.
pub async fn cancel(order: &Order) -> laravel::Result<bool> {
    let market = Stock::find_or_fail(order.stock_id).await?.market;

    db::transaction(async |_| {
        let user = User::lock(order.user_id).await?;

        let order = Order::query()
            .filter(Order::id.eq(order.id) & Order::pending())
            .filter(Order::trade_date.ge(Order::next_trade_date(market)?))
            .first()
            .await?;

        let Some(order) = order else {
            return Ok(false);
        };

        close(user, order, market, OrderStatus::Cancelled, None).await?;

        Ok(true)
    })
    .await
}

/// Cancels every waiting order for `stock`, as when a split leaves their prices and share counts meaningless.
pub async fn cancel_all(stock: &Stock) -> laravel::Result<()> {
    let orders = Order::query()
        .filter(Order::pending() & Order::stock_id.eq(stock.id))
        .order_by(Order::id)
        .get()
        .await?;

    for order in &orders {
        db::transaction(async |_| {
            let user = User::lock(order.user_id).await?;

            let order = Order::query()
                .filter(Order::id.eq(order.id) & Order::pending())
                .first()
                .await?;

            match order {
                Some(order) => close(user, order, stock.market, OrderStatus::Cancelled, None).await,
                None => Ok(()),
            }
        })
        .await?;
    }

    Ok(())
}

/// Fills or expires every order for `market`'s stocks that was waiting for `date`'s prices, and returns how many there
/// were.
pub async fn settle(market: Market, date: Date) -> laravel::Result<usize> {
    let orders = Order::query()
        .filter(Order::pending() & Order::trade_date.le(date))
        .has_where(Order::stock, Stock::market.eq(market))
        .order_by(Order::id)
        .get()
        .await?;

    for order in &orders {
        settle_one(order, market, date).await?;
    }

    Ok(orders.len())
}

async fn settle_one(order: &Order, market: Market, date: Date) -> laravel::Result<()> {
    db::transaction(async |_| {
        let user = User::lock(order.user_id).await?;

        let order = Order::query()
            .filter(Order::id.eq(order.id) & Order::pending())
            .first()
            .await?;

        let Some(order) = order else {
            return Ok(());
        };

        let day = DailyPrice::first_where(DailyPrice::stock_id.eq(order.stock_id) & DailyPrice::date.eq(date)).await?;
        let placed_during_session = order.placed_during(market, date)?;

        let price = day.and_then(|day| {
            if placed_during_session {
                order.closing_fill_price(&day, market)
            } else {
                order.fill_price(&day, market)
            }
        });

        match price {
            Some(price) => fill(user, order, price, date).await.map(drop),
            None => close(user, order, market, OrderStatus::Expired, Some(date)).await,
        }
    })
    .await
}

/// Fills or expires `user`'s waiting orders for Taiwanese stocks whose sessions have opened, with each session's live
/// trades so far, and returns how many it settled. A stock whose trades can't be fetched leaves its orders waiting.
pub async fn follow(user: &User) -> laravel::Result<usize> {
    if !quotes::enabled() {
        return Ok(0);
    }

    let mut opened = Vec::new();

    let orders = user
        .orders()
        .filter(Order::pending())
        .has_where(Order::stock, Stock::market.eq(Market::Tw))
        .order_by(Order::id)
        .get()
        .await?;

    for order in orders {
        if order.session_has_opened(Market::Tw)? {
            opened.push(order);
        }
    }

    follow_all(opened).await
}

/// Fills or expires the waiting orders for `date`'s session with its live trades, and returns how many it settled.
/// The closing prices settle the rest.
pub async fn follow_session(date: Date) -> laravel::Result<usize> {
    if !quotes::enabled() {
        return Ok(0);
    }

    let orders = Order::query()
        .filter(Order::pending() & Order::trade_date.eq(date))
        .has_where(Order::stock, Stock::market.eq(Market::Tw))
        .order_by(Order::id)
        .get()
        .await?;

    follow_all(orders).await
}

/// Settles `order` with its session's live trades so far, if it's waiting for a Taiwanese stock and the session has
/// opened. Returns `false` when the trades couldn't be fetched, so whether the order has filled isn't known.
pub async fn follow_one(order: &Order) -> laravel::Result<bool> {
    if !quotes::enabled() || order.status != OrderStatus::Pending {
        return Ok(true);
    }

    let market = Stock::find_or_fail(order.stock_id).await?.market;

    if market != Market::Tw || !order.session_has_opened(market)? {
        return Ok(true);
    }

    let followed = follow_market(order.stock_id, order.is_odd_lot(), slice::from_ref(order)).await?;

    Ok(followed.is_some())
}

async fn follow_all(orders: Vec<Order>) -> laravel::Result<usize> {
    let mut markets: BTreeMap<(i64, bool), Vec<Order>> = BTreeMap::new();

    for order in orders {
        markets
            .entry((order.stock_id, order.is_odd_lot()))
            .or_default()
            .push(order);
    }

    let mut settled = 0;

    for ((stock_id, odd_lot), orders) in markets {
        settled += follow_market(stock_id, odd_lot, &orders).await?.unwrap_or(0);
    }

    Ok(settled)
}

/// Settles `orders`, all for one stock in the board or odd-lot market, with its latest session's trades. Returns how
/// many it settled, or `None` when the trades couldn't be fetched.
async fn follow_market(stock_id: i64, odd_lot: bool, orders: &[Order]) -> laravel::Result<Option<usize>> {
    let stock = Stock::find_or_fail(stock_id).await?;

    let trades = live_trades(&stock.code, odd_lot, orders)
        .await
        .inspect_err(|error| tracing::warn!(%error, code = stock.code, "Live trades couldn't be fetched"));

    let Ok((quote, candles)) = trades else {
        return Ok(None);
    };

    let mut settled = 0;

    for order in orders {
        if settle_live(order, &quote, &candles).await? {
            settled += 1;
        }
    }

    Ok(Some(settled))
}

/// Fetches a stock's quote, and then its candles if the session has reached any of `orders`' prices. The candles come
/// second so that a quote saying the session has closed never arrives with the closing auction's candle missing.
async fn live_trades(code: &str, odd_lot: bool, orders: &[Order]) -> laravel::Result<(Quote, Vec<Candle>)> {
    let quote = quotes::quote(code, odd_lot).await?;

    let reached = orders
        .iter()
        .any(|order| order.trade_date == quote.date && order.is_reached_by(&quote));

    let candles = if reached {
        quotes::candles(code, odd_lot, quote.date).await?
    } else {
        Vec::new()
    };

    Ok((quote, candles))
}

/// Fills `order` if the session's trades since it was placed reached its limit, or expires it once the session has
/// closed without that. Another session's trades leave it alone. Returns whether it settled the order.
async fn settle_live(order: &Order, quote: &Quote, candles: &[Candle]) -> laravel::Result<bool> {
    if order.trade_date != quote.date {
        return Ok(false);
    }

    db::transaction(async |_| {
        let user = User::lock(order.user_id).await?;

        let order = Order::query()
            .filter(Order::id.eq(order.id) & Order::pending())
            .first()
            .await?;

        let Some(order) = order else {
            return Ok(false);
        };

        match order.intraday_fill_price(quote, candles) {
            Some(price) => fill(user, order, price, quote.date).await.map(|_| true),
            None if quote.is_close => close(user, order, Market::Tw, OrderStatus::Expired, Some(quote.date))
                .await
                .map(|_| true),
            None => Ok(false),
        }
    })
    .await
}

/// Fills `order` at `price` as `date`'s trade, and returns it filled. Call it in a transaction that holds the user's
/// lock.
pub async fn fill(mut user: User, mut order: Order, price: Decimal, date: Date) -> laravel::Result<Order> {
    let stock = Stock::find_or_fail(order.stock_id).await?;
    let charges = stock.charges(order.side, &price, order.quantity);
    let held = Holding::user_id.eq(user.id) & Holding::stock_id.eq(stock.id);

    match order.side {
        Side::Buy => {
            let mut holding = Holding::first_or_create(
                held,
                create!(Holding {
                    quantity: 0,
                    cost: 0,
                    ..
                }),
            )
            .await?;

            update!(holding { quantity += order.quantity, cost += charges.cost() }).await?;
            user.add_cash(stock.market, order.reserved - charges.cost()).await?;
        }
        Side::Sell => {
            let mut holding = Holding::query().filter(held).first_or_fail().await?;

            if holding.quantity == order.quantity {
                holding.delete().await?;
            } else {
                let cost = holding.cost * order.quantity / holding.quantity;

                update!(holding { quantity -= order.quantity, cost -= cost }).await?;
            }

            user.add_cash(stock.market, charges.proceeds()).await?;
        }
    }

    update!(order {
        status: OrderStatus::Filled,
        reserved: 0,
        filled_price: price,
        amount: charges.amount,
        fee: charges.fee,
        tax: charges.tax,
        settled_on: date,
    })
    .await?;

    Ok(order)
}

/// Ends an order for one of `market`'s stocks that didn't fill, and gives back the cash it held.
async fn close(
    mut user: User,
    mut order: Order,
    market: Market,
    status: OrderStatus,
    settled_on: Option<Date>,
) -> laravel::Result<()> {
    user.add_cash(market, order.reserved).await?;
    update!(order {
        status,
        reserved: 0,
        settled_on
    })
    .await?;

    Ok(())
}
