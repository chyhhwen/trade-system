use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::time::Timestamp;

use crate::models::{Stock, User};

#[model]
pub struct Holding {
    pub id: i64,
    pub user_id: i64,
    pub stock_id: i64,
    pub quantity: i64,
    pub cost: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
    #[belongs_to]
    pub stock: BelongsTo<Stock>,
}

impl Holding {
    /// What the shares are worth at the latest close, once `stock.latest_price` is loaded.
    pub fn value(&self) -> i64 {
        self.stock
            .latest_price
            .as_ref()
            .and_then(|price| (&price.close * Decimal::from(self.quantity)).to_i64())
            .unwrap_or(self.cost)
    }
}

#[factory(Holding)]
pub struct HoldingFactory;

impl HoldingFactory {
    fn definition(_: &mut Faker) -> impl IntoCreate<Holding> {
        create!(Holding {
            user: User::factory(),
            stock: Stock::factory(),
            quantity: 1_000,
            cost: 100_000,
        })
    }
}
