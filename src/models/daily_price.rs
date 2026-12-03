use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::time::civil::Date;

use crate::models::Stock;

#[model]
pub struct DailyPrice {
    pub id: i64,
    pub stock_id: i64,
    pub date: Date,
    pub open: Decimal,
    pub high: Decimal,
    pub low: Decimal,
    pub close: Decimal,
    pub change: Decimal,
    pub volume: i64,

    #[belongs_to]
    pub stock: BelongsTo<Stock>,
}

impl DailyPrice {
    /// The stock rose to one price and stayed there, as when it's locked at its upper limit with no sellers.
    pub fn is_locked_up(&self) -> bool {
        self.high == self.low && self.change > Decimal::from(0)
    }

    /// The stock fell to one price and stayed there, as when it's locked at its lower limit with no buyers.
    pub fn is_locked_down(&self) -> bool {
        self.high == self.low && self.change < Decimal::from(0)
    }
}

#[factory(DailyPrice)]
pub struct DailyPriceFactory;

impl DailyPriceFactory {
    fn definition(_: &mut Faker) -> impl IntoCreate<DailyPrice> {
        create!(DailyPrice {
            stock: Stock::factory(),
            date: laravel::time::today(),
            open: Decimal::from(100),
            high: Decimal::from(105),
            low: Decimal::from(95),
            close: Decimal::from(102),
            change: Decimal::from(2),
            volume: 1_000_000,
        })
    }
}
