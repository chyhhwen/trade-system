use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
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
    /// What the shares are worth at the latest close in their market's money, once `stock.latest_price` is loaded.
    pub fn value(&self) -> i64 {
        self.stock
            .latest_price
            .as_ref()
            .map(|price| self.stock.market.value(&price.close, self.quantity))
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
