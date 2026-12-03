use laravel::auth::{Authenticatable, RememberToken};
use laravel::hash::PasswordHash;
use laravel::model::{BelongsToMany, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Holding, Order, Side, Stock};

#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub email_verified_at: Option<Timestamp>,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    #[default]
    pub cash: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub orders: HasMany<Order>,
    #[has_many]
    pub holdings: HasMany<Holding>,
    #[belongs_to_many]
    pub watched_stocks: BelongsToMany<Stock>,
}

impl User {
    /// The virtual cash every account opens with, as the `cash` column's default gives it.
    pub const STARTING_CASH: i64 = 1_000_000;

    /// Loads a user and holds their row until the transaction ends. Everything that changes an account's cash, orders,
    /// or holdings takes this lock first, so two changes can't spend the same cash or shares.
    pub async fn lock(id: i64) -> laravel::Result<User> {
        User::query()
            .filter(User::id.eq(id))
            .lock_for_update()
            .first_or_fail()
            .await
    }

    /// The shares of `stock` the user holds that no pending order is already selling.
    pub async fn sellable(&self, stock: &Stock) -> laravel::Result<i64> {
        let held = self
            .holdings()
            .filter(Holding::stock_id.eq(stock.id))
            .value(Holding::quantity)
            .await?;

        let selling: Option<i64> = self
            .orders()
            .filter(Order::pending() & Order::stock_id.eq(stock.id) & Order::side.eq(Side::Sell))
            .sum(Order::quantity)
            .await?;

        Ok(held.unwrap_or(0) - selling.unwrap_or(0))
    }
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            name: fake.name(),
            email: fake.unique().email(),
            email_verified_at: laravel::now(),
            password: "password",
        })
    }

    pub fn unverified(self) -> Self {
        self.state(|user, _| user.email_verified_at(None::<Timestamp>))
    }
}
