use laravel::auth::{Authenticatable, RememberToken};
use laravel::hash::PasswordHash;
use laravel::model::{BelongsToMany, Faker, HasMany, IntoCreate, create, factory, model, update};
use laravel::prelude::*;
use laravel::time::Timestamp;

use crate::models::{Deposit, Holding, Market, Order, Side, Stock};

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
    /// Cash for US stocks, in cents.
    #[default]
    pub usd_cash: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub orders: HasMany<Order>,
    #[has_many]
    pub holdings: HasMany<Holding>,
    #[has_many]
    pub deposits: HasMany<Deposit>,
    #[belongs_to_many]
    pub watched_stocks: BelongsToMany<Stock>,
}

impl User {
    /// The cash the user has for `market`'s stocks, in its money.
    pub fn cash_for(&self, market: Market) -> i64 {
        match market {
            Market::Tw => self.cash,
            Market::Us => self.usd_cash,
        }
    }

    /// Adds `amount` of `market`'s money to the user's cash, or takes it away when it's negative. Call it while holding
    /// [`User::lock`].
    pub async fn add_cash(&mut self, market: Market, amount: i64) -> laravel::Result<()> {
        let user = self;

        match market {
            Market::Tw => update!(user { cash += amount }).await,
            Market::Us => update!(user { usd_cash += amount }).await,
        }
    }

    /// Loads a user and holds their row until the transaction ends. Everything that changes an account's cash, orders,
    /// or holdings takes this lock first, so two changes can't spend the same cash or shares.
    pub async fn lock(id: i64) -> laravel::Result<User> {
        User::query()
            .filter(User::id.eq(id))
            .lock_for_update()
            .first_or_fail()
            .await
    }

    /// What the user's account in `market` is worth in its money: cash, what pending orders hold, and shares at the
    /// latest close.
    pub async fn total_assets(&self, market: Market) -> laravel::Result<i64> {
        let reserved: Option<i64> = self
            .orders()
            .filter(Order::pending())
            .has_where(Order::stock, Stock::market.eq(market))
            .sum(Order::reserved)
            .await?;

        let holdings = self
            .holdings()
            .has_where(Holding::stock, Stock::market.eq(market))
            .with(Holding::stock.with(Stock::latest_price))
            .get()
            .await?;

        Ok(self.cash_for(market) + reserved.unwrap_or(0) + holdings.iter().map(Holding::value).sum::<i64>())
    }

    /// What the user has added to their account in `market` since it opened, in its money.
    pub async fn deposited(&self, market: Market) -> laravel::Result<i64> {
        let deposited: Option<i64> = self
            .deposits()
            .filter(Deposit::market.eq(market))
            .sum(Deposit::amount)
            .await?;

        Ok(deposited.unwrap_or(0))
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
