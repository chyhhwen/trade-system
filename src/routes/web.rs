use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::head::Head;
use laravel::http::middleware::{PreventRequestForgery, Throttle};
use laravel::prelude::*;

use crate::http::handlers::{dashboard, deposits, order_previews, orders, registrations, sessions, stocks, welcome};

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
            .with_head(Head::new().title("資產"));
        route
            .post("/deposits", deposits::store)
            .middleware(Throttle::per_minute(30).bucket("deposits"));
        route.post("/logout", sessions::destroy);

        route.get("/stocks", stocks::index).with_head(Head::new().title("股票"));
        route.get("/stocks/{stock}", stocks::show);
        route.post("/stocks/{stock}/watch", stocks::watch::store);
        route.delete("/stocks/{stock}/watch", stocks::watch::destroy);

        route.get("/orders", orders::index).with_head(Head::new().title("委託"));
        route.post("/order-previews", order_previews::store);
        route
            .post("/orders", orders::store)
            .middleware(Throttle::per_minute(30).bucket("orders"));
        route.delete("/orders/{order}", orders::destroy);
    });

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
