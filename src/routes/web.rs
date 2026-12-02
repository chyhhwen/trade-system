use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::head::Head;
use laravel::http::middleware::{PreventRequestForgery, Throttle};
use laravel::prelude::*;

use crate::http::handlers::{dashboard, registrations, sessions, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route
            .get("/register", registrations::create)
            .with_head(Head::new().title("註冊"));
        route
            .post("/register", registrations::store)
            .middleware(Throttle::per_minute(10).bucket("register"));

        route
            .get("/login", sessions::create)
            .with_head(Head::new().title("登入"));
        route.post("/login", sessions::store);
    });

    route.middleware(Authenticate).group(|route| {
        route
            .get("/dashboard", dashboard::show)
            .with_head(Head::new().title("主頁"));
        route.post("/logout", sessions::destroy);
    });

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
