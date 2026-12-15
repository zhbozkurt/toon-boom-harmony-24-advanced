//! Static build info for Toon Boom Harmony 24 Advanced.

pub const BUILD_VERSION: &str  = "v2.0.28";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "65aad0d44e11";
pub const BUILD_TIMESTAMP: u64 = 1762512970;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Toon Boom Harmony 24 Advanced", BUILD_VERSION, BUILD_CHANNEL)
}
