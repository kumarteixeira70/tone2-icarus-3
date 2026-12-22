//! Static build info for Tone2 Icarus 3.

pub const BUILD_VERSION: &str  = "v1.0.20";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "94d232c51014";
pub const BUILD_TIMESTAMP: u64 = 1742457104;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Tone2 Icarus 3", BUILD_VERSION, BUILD_CHANNEL)
}
