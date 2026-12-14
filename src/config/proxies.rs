use laravel::config::Section;

/// The proxies and tunnels in front of the site. They say which address a visitor has and whether the visitor uses
/// HTTPS, and redirects have to stay on HTTPS or the browser blocks them.
#[derive(Debug, Clone, Section)]
pub struct Proxies {
    /// IP addresses, networks such as `10.0.0.0/8`, or `*` for any. Only programs on this computer can connect from
    /// the default ones.
    #[env("TRUSTED_PROXIES", separator = ",", default = vec!["127.0.0.1".to_owned(), "::1".to_owned()])]
    pub trusted: Vec<String>,
}
