use app::http::handlers::dashboard;
use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_registration_page_renders(app: Application) {
    app.get("/register")
        .await
        .assert_ok()
        .assert_inertia()
        .component("auth/Register");
}

#[laravel::test]
async fn guests_can_register(app: Application) -> laravel::Result<()> {
    app.post("/register")
        .form([
            ("name", "王小明"),
            ("email", "Ming@Example.com"),
            ("password", "long-enough"),
            ("password_confirmation", "long-enough"),
        ])
        .await
        .assert_redirect_to(route!(dashboard::show)?)
        .assert_authenticated();

    app.assert_database_has("users", json!({ "name": "王小明", "email": "ming@example.com" }))
        .await;

    Ok(())
}

#[laravel::test]
async fn an_email_can_only_register_once(app: Application) -> laravel::Result<()> {
    create!(User::factory() { email: "taken@example.com" }).await?;

    app.post("/register")
        .from("/register")
        .form([
            ("name", "王小明"),
            ("email", "Taken@Example.com"),
            ("password", "long-enough"),
            ("password_confirmation", "long-enough"),
        ])
        .await
        .assert_redirect_back_with_errors(&["email"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn passwords_must_be_long_enough_and_match(app: Application) {
    for (password, confirmation) in [("short", "short"), ("long-enough", "something-else")] {
        app.post("/register")
            .from("/register")
            .form([
                ("name", "王小明"),
                ("email", "ming@example.com"),
                ("password", password),
                ("password_confirmation", confirmation),
            ])
            .await
            .assert_redirect_back_with_errors(&["password"])
            .assert_guest();
    }

    app.assert_database_count("users", 0).await;
}
