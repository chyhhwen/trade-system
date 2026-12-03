use laravel::auth::{Access, policy};
use laravel::db::Condition;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::{Date, Time, time};
use serde::{Deserialize, Serialize};

use crate::models::{DailyPrice, Stock, StockKind, User};

const MARKET_OPENS_AT: Time = time(9, 0, 0, 0);

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Side {
    Buy,
    Sell,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum OrderStatus {
    Pending,
    Filled,
    Expired,
    Cancelled,
}

#[model]
pub struct Order {
    pub id: i64,
    pub user_id: i64,
    pub stock_id: i64,
    pub side: Side,
    pub price: Decimal,
    pub quantity: i64,
    pub reserved: i64,
    pub trade_date: Date,
    #[default]
    pub status: OrderStatus,
    pub filled_price: Option<Decimal>,
    #[default]
    pub amount: i64,
    #[default]
    pub fee: i64,
    #[default]
    pub tax: i64,
    pub settled_on: Option<Date>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
    #[belongs_to]
    pub stock: BelongsTo<Stock>,
}

impl Order {
    pub fn pending() -> Condition {
        Order::status.eq(OrderStatus::Pending)
    }

    /// The date of the next session that hasn't opened. Holidays aren't known here, so an order for one settles with
    /// the first prices that come after it.
    pub fn next_trade_date() -> laravel::Result<Date> {
        let now = laravel::now().in_tz("Asia/Taipei")?;
        let mut date = now.date();

        if now.time() >= MARKET_OPENS_AT {
            date = date.tomorrow()?;
        }

        while date.is_weekend() {
            date = date.tomorrow()?;
        }

        Ok(date)
    }

    /// The price this order gets on `day`, or `None` if it doesn't fill.
    pub fn fill_price(&self, day: &DailyPrice) -> Option<Decimal> {
        if self.quantity > day.volume {
            return None;
        }

        match self.side {
            Side::Buy if day.is_locked_up() => None,
            Side::Buy if day.open <= self.price => Some(day.open.clone()),
            Side::Buy if day.low <= self.price => Some(self.price.clone()),
            Side::Sell if day.is_locked_down() => None,
            Side::Sell if day.open >= self.price => Some(day.open.clone()),
            Side::Sell if day.high >= self.price => Some(self.price.clone()),
            _ => None,
        }
    }
}

/// A trade's value, brokerage fee, and tax in whole NT dollars.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Charges {
    pub amount: i64,
    pub fee: i64,
    pub tax: i64,
}

impl Charges {
    pub fn new(side: Side, kind: StockKind, price: &Decimal, quantity: i64) -> Self {
        let amount = (price * Decimal::from(quantity))
            .to_i64()
            .expect("an order's value fits in an i64");
        let minimum_fee = if quantity < 1_000 { 1 } else { 20 };

        Self {
            amount,
            fee: (amount * 1_425 / 1_000_000).max(minimum_fee),
            tax: match side {
                Side::Buy => 0,
                Side::Sell => amount * kind.tax_per_mille() / 1_000,
            },
        }
    }

    /// What a buyer pays.
    pub fn cost(&self) -> i64 {
        self.amount + self.fee
    }

    /// What a seller receives.
    pub fn proceeds(&self) -> i64 {
        self.amount - self.fee - self.tax
    }
}

pub struct OrderPolicy;

#[policy]
impl OrderPolicy {
    pub fn delete(user: &User, order: &Order) -> Access {
        if user.id == order.user_id {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        }
    }
}

#[factory(Order)]
pub struct OrderFactory;

impl OrderFactory {
    fn definition(_: &mut Faker) -> impl IntoCreate<Order> {
        create!(Order {
            user: User::factory(),
            stock: Stock::factory(),
            side: Side::Buy,
            price: Decimal::from(100),
            quantity: 1_000,
            reserved: 100_142,
            trade_date: laravel::time::today(),
        })
    }

    pub fn sell(self) -> Self {
        self.state(|order, _| order.side(Side::Sell).reserved(0))
    }
}
