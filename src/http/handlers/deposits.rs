use laravel::db;
use laravel::inertia;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::actions::us_prices;
use crate::models::{Deposit, Market, User};

/// The most that can go into an account, counting its starting cash, in the market's money. Browsers can't count whole
/// numbers past this exactly, so the pages would show wrong amounts.
const MAX_INVESTED: i64 = 9_007_199_254_740_991;

#[laravel::input]
#[validate(authenticated)]
pub struct NewDeposit {
    #[validate(required)]
    market: Market,
    /// In whole dollars. A `Decimal` takes any number of digits, so `store` can say when there are too many. An empty
    /// field fails as the wrong type, so the `invalid` message has to fit that too.
    #[validate(
        required.message("請輸入補倉金額。"),
        decimal(0).message("補倉金額要是整數。"),
        min_value(1).message("補倉金額要大於 0。"),
        invalid = "請用整數填寫補倉金額。",
    )]
    amount: Decimal,
}

pub async fn store(user: Authenticated<User>, Valid(form): Valid<NewDeposit>) -> laravel::Result<Redirect> {
    if form.market == Market::Us && !us_prices::enabled() {
        invalid!(amount => "美股交易沒有開啟。");
    }

    db::transaction(async |_| {
        let mut user = User::lock(user.id).await?;
        let invested = form.market.starting_cash() + user.deposited(form.market).await?;

        if user.total_assets(form.market).await? >= invested {
            invalid!(amount => "現在沒有虧錢，不用補倉。");
        }

        let amount = (&form.amount * Decimal::from(form.market.units()))
            .to_i64()
            .filter(|amount| amount.saturating_add(invested) <= MAX_INVESTED);

        let Some(amount) = amount else {
            invalid!(amount => "金額太大了，系統記不下這麼大的數字。");
        };

        create!(Deposit {
            user: &user,
            market: form.market,
            amount,
        })
        .await?;

        user.add_cash(form.market, amount).await
    })
    .await?;

    inertia::flash("toast", "補倉完成，錢已經加進可用現金。")?;

    Ok(Redirect::back())
}
