use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Market, User};

/// Virtual cash a user added after losing some. It counts as money put in, so it never looks like a gain.
#[model]
pub struct Deposit {
    pub id: i64,
    pub user_id: i64,
    pub market: Market,
    /// In the market's money, so cents for the US.
    pub amount: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

#[factory(Deposit)]
pub struct DepositFactory;

impl DepositFactory {
    fn definition(_: &mut Faker) -> impl IntoCreate<Deposit> {
        create!(Deposit {
            user: User::factory(),
            market: Market::Tw,
            amount: 100_000,
        })
    }
}
