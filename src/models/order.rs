use std::cmp::{max, min};

use laravel::auth::{Access, policy};
use laravel::db::Condition;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::{Date, Time, time};
use serde::{Deserialize, Serialize};

use crate::actions::quotes::{self, Candle, Quote};
use crate::models::{DailyPrice, Market, Stock, StockKind, User};

/// From 13:25 the Taiwan Stock Exchange collects orders for the closing auction at 13:30 instead of matching them as
/// they come.
const CLOSING_AUCTION_AT: Time = time(13, 25, 0, 0);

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

    /// The date of `market`'s next session that still takes orders: one that hasn't opened, or with live quotes in
    /// Taiwan one that hasn't closed. Holidays aren't known here, so an order for one settles with the first prices
    /// that come after it.
    pub fn next_trade_date(market: Market) -> laravel::Result<Date> {
        let now = laravel::now().in_tz(market.timezone())?;
        let cutoff = if market == Market::Tw && quotes::enabled() {
            market.closes_at()
        } else {
            market.opens_at()
        };
        let mut date = now.date();

        if now.time() >= cutoff {
            date = date.tomorrow()?;
        }

        while date.is_weekend() {
            date = date.tomorrow()?;
        }

        Ok(date)
    }

    /// Whether the Taiwan Stock Exchange is matching orders as they come, so a live quote can fill a new order at once.
    pub fn market_is_matching() -> laravel::Result<bool> {
        let now = laravel::now().in_tz(Market::Tw.timezone())?;

        Ok(!now.date().is_weekend() && (Market::Tw.opens_at()..CLOSING_AUCTION_AT).contains(&now.time()))
    }

    /// Orders under 1,000 shares trade in Taiwan's odd-lot market, which has its own prices.
    pub fn is_odd_lot(&self) -> bool {
        self.quantity < 1_000
    }

    /// Whether this order's session on `market` has opened.
    pub fn session_has_opened(&self, market: Market) -> laravel::Result<bool> {
        Ok(laravel::now().timestamp() >= market.session(self.trade_date)?.start)
    }

    /// Whether this order was placed while `date`'s session on `market` was trading, so the opening price came before
    /// it.
    pub fn placed_during(&self, market: Market, date: Date) -> laravel::Result<bool> {
        Ok(market.session(date)?.contains(&self.created_at))
    }

    /// The price this order gets on `day`, or `None` if it doesn't fill. Only Taiwan has price limits to lock a stock.
    pub fn fill_price(&self, day: &DailyPrice, market: Market) -> Option<Decimal> {
        if self.quantity > day.volume {
            return None;
        }

        let has_limits = market == Market::Tw;

        match self.side {
            Side::Buy if has_limits && day.is_locked_up() => None,
            Side::Buy if day.open <= self.price => Some(day.open.clone()),
            Side::Buy if day.low <= self.price => Some(self.price.clone()),
            Side::Sell if has_limits && day.is_locked_down() => None,
            Side::Sell if day.open >= self.price => Some(day.open.clone()),
            Side::Sell if day.high >= self.price => Some(self.price.clone()),
            _ => None,
        }
    }

    /// The price this order gets on `day` when it was placed during the session, or `None` if it doesn't fill. The
    /// day's open, high, and low may all have come before the order, so only the closing auction can fill it.
    pub fn closing_fill_price(&self, day: &DailyPrice, market: Market) -> Option<Decimal> {
        if self.quantity > day.volume {
            return None;
        }

        let has_limits = market == Market::Tw;

        match self.side {
            Side::Buy if has_limits && day.is_locked_up() => None,
            Side::Buy if day.close <= self.price => Some(day.close.clone()),
            Side::Sell if has_limits && day.is_locked_down() => None,
            Side::Sell if day.close >= self.price => Some(day.close.clone()),
            _ => None,
        }
    }

    /// The price this order gets right away from the orders waiting in `quote`, or `None` if the five best prices
    /// within its limit don't have enough shares. A big order takes the furthest price it reaches for all its shares.
    pub fn fill_price_now(&self, quote: &Quote) -> Option<Decimal> {
        let levels = match self.side {
            Side::Buy => &quote.asks,
            Side::Sell => &quote.bids,
        };

        let mut wanted = self.quantity;

        for level in levels.iter().take_while(|level| self.accepts(&level.price)) {
            wanted -= level.size;

            if wanted <= 0 {
                return Some(level.price.clone());
            }
        }

        None
    }

    /// Whether `quote`'s session has traded at a price this order accepts. Until it has, the order can't fill.
    pub fn is_reached_by(&self, quote: &Quote) -> bool {
        let furthest = match self.side {
            Side::Buy => &quote.low_price,
            Side::Sell => &quote.high_price,
        };

        furthest.as_ref().is_some_and(|price| self.accepts(price))
    }

    /// The price this order gets from the session's `candles` since it was placed, or `None` if they haven't reached
    /// its limit. Like [`Order::fill_price`], it opens at the first price that does, and skips orders bigger than the
    /// volume traded and stocks that `quote` shows locked all session. A minute that began before the order was placed
    /// doesn't count.
    pub fn intraday_fill_price(&self, quote: &Quote, candles: &[Candle]) -> Option<Decimal> {
        let candles: Vec<_> = candles
            .iter()
            .filter(|candle| candle.start >= self.created_at)
            .collect();

        if self.quantity > candles.iter().map(|candle| candle.volume).sum::<i64>() {
            return None;
        }

        match self.side {
            Side::Buy if quote.is_locked_up() => None,
            Side::Sell if quote.is_locked_down() => None,
            Side::Buy => candles
                .iter()
                .find(|candle| candle.low <= self.price)
                .map(|candle| min(candle.open.clone(), self.price.clone())),
            Side::Sell => candles
                .iter()
                .find(|candle| candle.high >= self.price)
                .map(|candle| max(candle.open.clone(), self.price.clone())),
        }
    }

    fn accepts(&self, price: &Decimal) -> bool {
        match self.side {
            Side::Buy => price <= &self.price,
            Side::Sell => price >= &self.price,
        }
    }
}

/// A trade's value, brokerage fee, and tax in its market's money, as [`Stock::charges`] works them out.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Charges {
    pub amount: i64,
    pub fee: i64,
    pub tax: i64,
}

impl Charges {
    /// A Taiwanese broker's 0.1425% fee and, on a sale, the securities transaction tax, in whole NT dollars.
    pub fn taiwan(side: Side, kind: StockKind, price: &Decimal, quantity: i64) -> Self {
        let amount = Market::Tw.value(price, quantity);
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

    /// A US trade in cents, commission-free as at US online brokers. The US has no transaction tax.
    pub fn us(price: &Decimal, quantity: i64) -> Self {
        Self {
            amount: Market::Us.value(price, quantity),
            fee: 0,
            tax: 0,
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
