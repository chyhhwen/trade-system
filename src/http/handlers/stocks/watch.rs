use laravel::db::{self, values};
use laravel::prelude::*;

use crate::models::{Stock, User};

pub async fn store(user: Authenticated<User>, stock: Stock) -> laravel::Result<Redirect> {
    // `attach` fails on a stock that's already watched, as when the button is pressed twice.
    db::table("stock_user")
        .insert_or_ignore(values! { user_id: user.id, stock_id: stock.id })
        .await?;

    Ok(Redirect::back())
}

pub async fn destroy(user: Authenticated<User>, stock: Stock) -> laravel::Result<Redirect> {
    user.watched_stocks().detach(&stock).await?;

    Ok(Redirect::back())
}
