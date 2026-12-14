use laravel::Application;
use laravel::foundation::ApplicationBuilder;

/// Create a fresh application for tests, reading `.env.testing` or `.env` with the overrides below.
pub fn create() -> Application {
    configure().create()
}

pub fn configure() -> ApplicationBuilder {
    crate::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("APP_ENV", "testing"),
            ("APP_DEBUG", "true"),
            ("BCRYPT_ROUNDS", "4"),
            ("BROADCAST_CONNECTION", "discard"),
            ("CACHE_STORE", "memory"),
            ("FEATURE_STORE", "memory"),
            // Live quotes stay off unless a test turns them on, so `.env`'s key never reaches 富果.
            ("FUGLE_API_KEY", ""),
            ("INERTIA_SSR", "false"),
            ("MAIL_MAILER", "log"),
            // Likewise for Massive, and a test that turns US stocks on doesn't wait between requests.
            ("MASSIVE_API_KEY", ""),
            ("MASSIVE_REQUESTS_PER_MINUTE", "0"),
            ("OTEL_SDK_DISABLED", "true"),
            ("QUEUE_CONNECTION", "sync"),
            ("SEARCH_ENGINE", "database"),
            ("SESSION_DRIVER", "memory"),
            ("SMS_SENDER", "log"),
            ("TRUSTED_PROXIES", ""),
            ("WORKFLOW_STORE", "memory"),
        ])
        .refresh_database()
}
