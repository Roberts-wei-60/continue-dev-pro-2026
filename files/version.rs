//! Static build info for Continue Dev Pro 2026.

pub const BUILD_VERSION: &str  = "v1.5.28";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "5c73d064251a";
pub const BUILD_TIMESTAMP: u64 = 1743067617;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Continue Dev Pro 2026", BUILD_VERSION, BUILD_CHANNEL)
}
