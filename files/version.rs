//! Static build info for Cinesamples Hollywoodwinds.

pub const BUILD_VERSION: &str  = "v1.9.13";
pub const BUILD_CHANNEL: &str  = "beta";
pub const BUILD_COMMIT: &str   = "d445fd7e8f2c";
pub const BUILD_TIMESTAMP: u64 = 1700760109;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Cinesamples Hollywoodwinds", BUILD_VERSION, BUILD_CHANNEL)
}
