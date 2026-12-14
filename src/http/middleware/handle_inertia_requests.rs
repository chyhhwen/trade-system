use laravel::http::{Next, middleware};
use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde_json::json;

use crate::actions::{quotes, us_prices};
use crate::models::User;

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user: Option<User> = request.user().await?;

        Ok(props! {
            name => laravel::config().app.name.clone(),
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
            auth => json!({
                "user": user.map(|user| json!({ "id": user.id, "name": user.name, "email": user.email })),
            }),
            live => quotes::enabled(),
            usMarket => us_prices::enabled(),
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}

/// Encrypts the pages Inertia keeps in the browser's history, so that going back after logging out doesn't show them.
///
/// Browsers only encrypt over HTTPS or on the visitor's own computer. Anywhere else Inertia would wait for it forever
/// and never show the next page, so the history stays unencrypted there.
#[middleware]
pub async fn encrypt_history(request: Request, next: Next) -> laravel::Result<Response> {
    let on_own_computer = matches!(request.host().as_str(), "localhost" | "127.0.0.1" | "[::1]");

    inertia::encrypt_history(request.is_secure() || on_own_computer)?;

    Ok(next.run(request).await)
}
