use serde::Serialize;

use crate::actions::us_prices;
use crate::models::Market;

pub mod dashboard;
pub mod deposits;
pub mod order_previews;
pub mod orders;
pub mod registrations;
pub mod sessions;
pub mod stocks;
pub mod welcome;

/// The market a page shows, from `?market=`. It stays Taiwan's while US stocks are off.
#[laravel::query]
#[derive(Serialize)]
pub struct MarketQuery {
    #[default]
    market: Market,
}

impl MarketQuery {
    pub fn market(&self) -> Market {
        if us_prices::enabled() { self.market } else { Market::Tw }
    }
}
