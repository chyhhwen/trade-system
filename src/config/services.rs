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

/// Massive's US stock data. Its free plan's data is for the key's owner alone, so set the key only where nobody else
/// can reach the site.
#[derive(Clone, Section)]
pub struct Massive {
    #[env("MASSIVE_API_KEY")]
    pub api_key: Option<String>,
    /// How many requests the plan allows a minute, 5 on the free one, or 0 not to pace them.
    #[env("MASSIVE_REQUESTS_PER_MINUTE", default = 5)]
    pub requests_per_minute: u32,
}
