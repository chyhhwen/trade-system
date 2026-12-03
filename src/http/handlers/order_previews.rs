use laravel::inertia;
use laravel::prelude::*;
use laravel::time::civil::Date;
use serde::Serialize;

use crate::http::handlers::orders::NewOrder;
use crate::models::{Charges, Order, User};

#[derive(Serialize)]
struct Preview {
    #[serde(flatten)]
    order: NewOrder,
    #[serde(flatten)]
    charges: Charges,
    trade_date: Date,
}

pub async fn store(user: Authenticated<User>, Valid(form): Valid<NewOrder>) -> laravel::Result<Redirect> {
    let preview = Preview {
        charges: form.check(&user).await?,
        trade_date: Order::next_trade_date()?,
        order: form,
    };

    inertia::flash("preview", preview)?;

    Ok(Redirect::back())
}
