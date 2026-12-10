//! Static build info for Embertone Walker 1955 Steinway.

pub const BUILD_VERSION: &str  = "v3.1.6";
pub const BUILD_CHANNEL: &str  = "beta";
pub const BUILD_COMMIT: &str   = "86159c16fed6";
pub const BUILD_TIMESTAMP: u64 = 1708371671;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Embertone Walker 1955 Steinway", BUILD_VERSION, BUILD_CHANNEL)
}
