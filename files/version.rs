//! Static build info for Universal Audio La 2A Silver.

pub const BUILD_VERSION: &str  = "v1.5.12";
pub const BUILD_CHANNEL: &str  = "beta";
pub const BUILD_COMMIT: &str   = "8473c03a4d7e";
pub const BUILD_TIMESTAMP: u64 = 1768886217;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Universal Audio La 2A Silver", BUILD_VERSION, BUILD_CHANNEL)
}
