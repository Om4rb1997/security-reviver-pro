//! Static build info for Security Reviver Pro.

pub const BUILD_VERSION: &str  = "v3.4.18";
pub const BUILD_CHANNEL: &str  = "beta";
pub const BUILD_COMMIT: &str   = "fa404e86bd0b";
pub const BUILD_TIMESTAMP: u64 = 1748574455;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Security Reviver Pro", BUILD_VERSION, BUILD_CHANNEL)
}
