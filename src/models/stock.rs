use std::ops::Range;

use laravel::model::{Faker, HasMany, HasOne, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::{Date, Time, time};
use serde::{Deserialize, Serialize};

use crate::models::{Charges, DailyPrice, Side};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum StockKind {
    Common,
    Etf,
}

impl StockKind {
    /// Returns `None` for what the app doesn't trade: TDRs, preferred shares, REITs, ETNs, bond ETFs, and ETFs priced
    /// in a foreign currency.
    pub fn from_code(code: &str) -> Option<Self> {
        let digits = code.trim_end_matches(['A', 'L', 'R', 'T', 'U']);

        if !digits.bytes().all(|byte| byte.is_ascii_digit()) {
            return None;
        }

        if digits.starts_with("00") {
            return Some(Self::Etf);
        }

        let is_common = code.len() == 4 && code == digits && !code.starts_with('0') && !code.starts_with("91");

        is_common.then_some(Self::Common)
    }

    /// The Taiwan Stock Exchange's price step at `price`.
    pub fn tick(self, price: &Decimal) -> Decimal {
        let cents = match (self, price.to_i64().unwrap_or(i64::MAX)) {
            (Self::Common, ..10) => 1,
            (Self::Common, ..50) => 5,
            (Self::Common, ..100) => 10,
            (Self::Common, ..500) => 50,
            (Self::Common, ..1_000) => 100,
            (Self::Common, _) => 500,
            (Self::Etf, ..50) => 1,
            (Self::Etf, _) => 5,
        };

        Decimal::from(cents) / Decimal::from(100)
    }

    /// The securities transaction tax on a sale, in thousandths.
    pub fn tax_per_mille(self) -> i64 {
        match self {
            Self::Common => 3,
            Self::Etf => 1,
        }
    }
}

/// Where a stock trades, which sets its hours, its currency, and what a trade costs. Money for a market's stocks is
/// counted in whole NT dollars in Taiwan and in cents in the US.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Market {
    #[default]
    Tw,
    Us,
}

impl Market {
    pub fn timezone(self) -> &'static str {
        match self {
            Self::Tw => "Asia/Taipei",
            Self::Us => "America/New_York",
        }
    }

    pub fn opens_at(self) -> Time {
        match self {
            Self::Tw => time(9, 0, 0, 0),
            Self::Us => time(9, 30, 0, 0),
        }
    }

    pub fn closes_at(self) -> Time {
        match self {
            Self::Tw => time(13, 30, 0, 0),
            Self::Us => time(16, 0, 0, 0),
        }
    }

    /// The date on the exchange's clock.
    pub fn today(self) -> laravel::Result<Date> {
        Ok(laravel::now().in_tz(self.timezone())?.date())
    }

    /// The last weekday that has reached `time` on the exchange's clock, such as the last one whose prices are out.
    pub fn last_weekday_by(self, time: Time) -> laravel::Result<Date> {
        let now = laravel::now().in_tz(self.timezone())?;
        let mut date = now.date();

        if now.time() < time {
            date = date.yesterday()?;
        }

        while date.is_weekend() {
            date = date.yesterday()?;
        }

        Ok(date)
    }

    /// When `date`'s regular session opens and closes.
    pub fn session(self, date: Date) -> laravel::Result<Range<Timestamp>> {
        Ok(self.at(date, self.opens_at())?..self.at(date, self.closes_at())?)
    }

    /// The moment it is `time` on `date` on the exchange's clock.
    pub fn at(self, date: Date, time: Time) -> laravel::Result<Timestamp> {
        Ok(date.to_datetime(time).in_tz(self.timezone())?.timestamp())
    }

    /// What one dollar counts as in the market's money.
    pub fn units(self) -> i64 {
        match self {
            Self::Tw => 1,
            Self::Us => 100,
        }
    }

    /// What `quantity` shares at `price` are worth in the market's money, rounded down.
    pub fn value(self, price: &Decimal, quantity: i64) -> i64 {
        (price * Decimal::from(quantity) * Decimal::from(self.units()))
            .to_i64()
            .expect("a trade's value fits in an i64")
    }

    /// The virtual cash every account opens with, as the `cash` and `usd_cash` columns' defaults give it.
    pub fn starting_cash(self) -> i64 {
        match self {
            Self::Tw => 1_000_000,
            Self::Us => 3_000_000,
        }
    }
}

#[model(route_key = "code")]
pub struct Stock {
    pub id: i64,
    pub code: String,
    pub name: String,
    pub kind: StockKind,
    #[default]
    pub market: Market,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub prices: HasMany<DailyPrice>,
    #[has_one(latest_of_many = DailyPrice::date)]
    pub latest_price: HasOne<Option<DailyPrice>>,
}

impl Stock {
    /// The exchange's price step at `price`. US stocks trade in cents here, though sub-dollar ones may go finer.
    pub fn tick(&self, price: &Decimal) -> Decimal {
        match self.market {
            Market::Tw => self.kind.tick(price),
            Market::Us => Decimal::from(1) / Decimal::from(100),
        }
    }

    pub fn charges(&self, side: Side, price: &Decimal, quantity: i64) -> Charges {
        match self.market {
            Market::Tw => Charges::taiwan(side, self.kind, price, quantity),
            Market::Us => Charges::us(price, quantity),
        }
    }
}

#[factory(Stock)]
pub struct StockFactory;

impl StockFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Stock> {
        create!(Stock {
            code: fake.unique().number(1101..=8999).to_string(),
            name: fake.company(),
            kind: StockKind::Common,
        })
    }

    /// A stock listed in the US, with a ticker of four letters.
    pub fn us(self) -> Self {
        self.state(|stock, fake| {
            let mut number = fake.unique().number(0..26_u32.pow(4));
            let mut ticker = String::new();

            for _ in 0..4 {
                ticker.push(char::from(b'A' + u8::try_from(number % 26).expect("a letter")));
                number /= 26;
            }

            stock.market(Market::Us).code(ticker)
        })
    }
}
