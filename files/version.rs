//! Static build info for Fuse Audio Labs Vcl 864.

pub const BUILD_VERSION: &str  = "v4.3.14";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "db532c503a01";
pub const BUILD_TIMESTAMP: u64 = 1732788017;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Fuse Audio Labs Vcl 864", BUILD_VERSION, BUILD_CHANNEL)
}
