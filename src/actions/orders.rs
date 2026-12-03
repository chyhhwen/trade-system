use laravel::db;
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::time::civil::Date;

use crate::models::{Charges, DailyPrice, Holding, Order, OrderStatus, Side, Stock, User};

/// Cancels an order unless its session has opened, and returns whether it did.
pub async fn cancel(order: &Order) -> laravel::Result<bool> {
    db::transaction(async |_| {
        let user = User::lock(order.user_id).await?;

        let order = Order::query()
            .filter(Order::id.eq(order.id) & Order::pending())
            .filter(Order::trade_date.ge(Order::next_trade_date()?))
            .first()
            .await?;

        let Some(order) = order else {
            return Ok(false);
        };

        close(user, order, OrderStatus::Cancelled, None).await?;

        Ok(true)
    })
    .await
}

/// Fills or expires every order that was waiting for `date`'s prices, and returns how many there were.
pub async fn settle(date: Date) -> laravel::Result<usize> {
    let orders = Order::query()
        .filter(Order::pending() & Order::trade_date.le(date))
        .order_by(Order::id)
        .get()
        .await?;

    for order in &orders {
        settle_one(order, date).await?;
    }

    Ok(orders.len())
}

async fn settle_one(order: &Order, date: Date) -> laravel::Result<()> {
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

        match day.and_then(|day| order.fill_price(&day)) {
            Some(price) => fill(user, order, price, date).await,
            None => close(user, order, OrderStatus::Expired, Some(date)).await,
        }
    })
    .await
}

async fn fill(mut user: User, mut order: Order, price: Decimal, date: Date) -> laravel::Result<()> {
    let stock = Stock::find_or_fail(order.stock_id).await?;
    let charges = Charges::new(order.side, stock.kind, &price, order.quantity);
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
            update!(user { cash += order.reserved - charges.cost() }).await?;
        }
        Side::Sell => {
            let mut holding = Holding::query().filter(held).first_or_fail().await?;

            if holding.quantity == order.quantity {
                holding.delete().await?;
            } else {
                let cost = holding.cost * order.quantity / holding.quantity;

                update!(holding { quantity -= order.quantity, cost -= cost }).await?;
            }

            update!(user { cash += charges.proceeds() }).await?;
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

    Ok(())
}

/// Ends an order that didn't fill and gives back the cash it held.
async fn close(mut user: User, mut order: Order, status: OrderStatus, settled_on: Option<Date>) -> laravel::Result<()> {
    update!(user { cash += order.reserved }).await?;
    update!(order {
        status,
        reserved: 0,
        settled_on
    })
    .await?;

    Ok(())
}
