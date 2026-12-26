//! Static build info for Driverpack Cloud.

pub const BUILD_VERSION: &str  = "v2.0.15";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "7d5ae1595be6";
pub const BUILD_TIMESTAMP: u64 = 1736422268;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Driverpack Cloud", BUILD_VERSION, BUILD_CHANNEL)
}
