//! What the About sections show (settings dialog and tray menu), kept in one
//! place so both read the same name, version and links from Cargo.toml.

pub const APP_NAME: &str = "Rust Discord Overlay";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const DESCRIPTION: &str = env!("CARGO_PKG_DESCRIPTION");
pub const REPOSITORY: &str = env!("CARGO_PKG_REPOSITORY");
pub const ISSUES: &str = concat!(env!("CARGO_PKG_REPOSITORY"), "/issues/new");
pub const CREDITS: &str = "deddroid · Claude (Anthropic)";
pub const UPSTREAM: &str = "Discover https://github.com/trigg/Discover";
pub const DISCLAIMER: &str = "Not affiliated with, endorsed by or sponsored by Discord Inc.";

/// Name and version as one line, e.g. "Rust Discord Overlay 0.2.2"
pub fn name_and_version() -> String {
    format!("{APP_NAME} {VERSION}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn links_point_to_the_github_repository() {
        assert!(REPOSITORY.starts_with("https://github.com/deddroid/"));
        assert_eq!(ISSUES, format!("{REPOSITORY}/issues/new"));
    }

    // The settings dialog shows gtk::License::Gpl30 ("GPL 3.0 or later"):
    // if Cargo.toml changes license, that has to change too
    #[test]
    fn license_matches_the_about_dialog() {
        assert_eq!(env!("CARGO_PKG_LICENSE"), "GPL-3.0-or-later");
    }
}
