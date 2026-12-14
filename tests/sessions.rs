use app::http::handlers::{dashboard, sessions};
use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

fn with_a_proxy_elsewhere() -> Application {
    app::testing::configure()
        .with_env("TRUSTED_PROXIES", "10.0.0.0/8")
        .create()
}

fn on_laravel_cloud() -> Application {
    app::testing::configure().with_env("LARAVEL_CLOUD", "1").create()
}

#[laravel::test]
async fn the_login_page_renders(app: Application) {
    app.get("/login")
        .await
        .assert_ok()
        .assert_inertia()
        .component("auth/Login");
}

#[laravel::test]
async fn users_can_log_in_with_any_email_casing(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { email: "taylor@example.com", password: "correct-password" }).await?;

    app.post("/login")
        .form([("email", "Taylor@Example.com"), ("password", "correct-password")])
        .await
        .assert_redirect_to(route!(dashboard::show)?)
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn a_wrong_password_is_rejected(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "correct-password" }).await?;

    app.post("/login")
        .from("/login")
        .form([("email", user.email.as_str()), ("password", "wrong-password")])
        .await
        .assert_redirect_back_with_errors(&["email"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn repeated_failures_block_even_the_correct_password(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "correct-password" }).await?;

    for _ in 0..5 {
        app.post("/login")
            .from("/login")
            .form([("email", user.email.as_str()), ("password", "wrong-password")])
            .await
            .assert_guest();
    }

    app.post("/login")
        .from("/login")
        .form([("email", user.email.as_str()), ("password", "correct-password")])
        .await
        .assert_redirect_back_with_errors(&["email"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn logged_in_users_skip_the_login_page(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/login")
        .acting_as(&user)
        .await
        .assert_redirect_to(route!(dashboard::show)?);

    Ok(())
}

#[laravel::test]
async fn users_can_log_out(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/logout")
        .acting_as(&user)
        .await
        .assert_redirect_to(route!(sessions::create)?)
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn logging_in_and_out_behind_an_https_proxy_stays_on_https(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "correct-password" }).await?;

    app.post("/login")
        .header("host", "example.com")
        .header("x-forwarded-proto", "https")
        .form([("email", user.email.as_str()), ("password", "correct-password")])
        .await
        .assert_redirect_to("https://example.com/dashboard");

    app.post("/logout")
        .acting_as(&user)
        .header("host", "example.com")
        .header("x-forwarded-proto", "https")
        .await
        .assert_redirect_to("https://example.com/login");

    Ok(())
}

#[laravel::test]
async fn visitors_cannot_pose_as_a_proxy(app: Application) {
    app.get("/dashboard")
        .with_ip([10, 0, 0, 7])
        .header("host", "example.com")
        .header("x-forwarded-proto", "https")
        .await
        .assert_redirect_to("http://example.com/login");
}

#[laravel::test(app = with_a_proxy_elsewhere)]
async fn proxies_on_other_computers_are_trusted_once_listed(app: Application) {
    app.get("/dashboard")
        .with_ip([10, 0, 0, 7])
        .header("host", "example.com")
        .header("x-forwarded-proto", "https")
        .await
        .assert_redirect_to("https://example.com/login");
}

#[laravel::test(app = on_laravel_cloud)]
async fn laravel_clouds_proxies_are_trusted(app: Application) {
    app.get("/dashboard")
        .with_ip([10, 0, 0, 7])
        .header("host", "example.com")
        .header("x-forwarded-proto", "https")
        .await
        .assert_redirect_to("https://example.com/login");
}

#[laravel::test]
async fn history_is_encrypted_only_where_browsers_can(app: Application) {
    for (scheme, host, encrypted) in [
        ("http", "127.0.0.1:8000", true),
        ("http", "localhost:8000", true),
        ("http", "[::1]:8000", true),
        ("https", "example.com", true),
        ("http", "example.com", false),
        ("http", "192.168.0.20:8000", false),
    ] {
        for path in ["/login", "/missing"] {
            let response = app
                .get(path)
                .header("host", host)
                .header("x-forwarded-proto", scheme)
                .await;

            assert_eq!(
                response.assert_inertia().page().encrypt_history,
                encrypted,
                "{scheme}://{host}{path}"
            );
        }
    }
}
