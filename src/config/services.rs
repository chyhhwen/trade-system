use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}

/// 富果's market data API. Its quotes are licensed to the key's owner alone, so set the key only where nobody else can
/// reach the site.
#[derive(Clone, Section)]
pub struct Fugle {
    #[env("FUGLE_API_KEY")]
    pub api_key: Option<String>,
}
