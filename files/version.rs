//! Static build info for Veritas Backup Exec 23.

pub const BUILD_VERSION: &str  = "v2.0.20";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "11b46e5f05d1";
pub const BUILD_TIMESTAMP: u64 = 1786866696;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Veritas Backup Exec 23", BUILD_VERSION, BUILD_CHANNEL)
}
