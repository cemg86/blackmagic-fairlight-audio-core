//! Static build info for Blackmagic Fairlight Audio Core.

pub const BUILD_VERSION: &str  = "v1.6.2";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "a09cd42c122d";
pub const BUILD_TIMESTAMP: u64 = 1793158315;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Blackmagic Fairlight Audio Core", BUILD_VERSION, BUILD_CHANNEL)
}
