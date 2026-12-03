use laravel::model::{Faker, HasMany, HasOne, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::DailyPrice;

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

    /// The exchange's price step at `price`.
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

#[model(route_key = "code")]
pub struct Stock {
    pub id: i64,
    pub code: String,
    pub name: String,
    pub kind: StockKind,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub prices: HasMany<DailyPrice>,
    #[has_one(latest_of_many = DailyPrice::date)]
    pub latest_price: HasOne<Option<DailyPrice>>,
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
}
