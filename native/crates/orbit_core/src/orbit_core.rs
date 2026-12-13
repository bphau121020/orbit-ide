#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OrbitEnvironment {
    Development,
    Production,
}

impl OrbitEnvironment {
    pub const fn is_personal_use(self) -> bool {
        true
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LocalFirstPolicy;

impl LocalFirstPolicy {
    pub const ZERO_COST_LOCK_DEFAULT: bool = true;
    pub const ACCOUNT_REQUIRED: bool = false;
    pub const AUTO_UPDATE_ENABLED: bool = false;
    pub const CLOUD_ENABLED: bool = false;
    pub const COLLABORATION_ENABLED: bool = false;
    pub const CRASH_UPLOAD_ENABLED: bool = false;
    pub const HOSTED_AI_ENABLED: bool = false;
    pub const REMOTE_DEVELOPMENT_ENABLED: bool = false;
    pub const TELEMETRY_UPLOAD_ENABLED: bool = false;
    pub const WEB_SEARCH_ENABLED: bool = false;
    pub const AUTOMATIC_DOWNLOADS_ENABLED: bool = false;

    pub const fn zero_cost_lock_enabled() -> bool {
        Self::ZERO_COST_LOCK_DEFAULT
    }

    pub const fn account_required() -> bool {
        Self::ACCOUNT_REQUIRED
    }

    pub const fn auto_update_enabled() -> bool {
        Self::AUTO_UPDATE_ENABLED
    }

    pub const fn cloud_enabled() -> bool {
        Self::CLOUD_ENABLED
    }

    pub const fn collaboration_enabled() -> bool {
        Self::COLLABORATION_ENABLED
    }

    pub const fn crash_upload_enabled() -> bool {
        Self::CRASH_UPLOAD_ENABLED
    }

    pub const fn hosted_ai_enabled() -> bool {
        Self::HOSTED_AI_ENABLED
    }

    pub const fn remote_development_enabled() -> bool {
        Self::REMOTE_DEVELOPMENT_ENABLED
    }

    pub const fn telemetry_upload_enabled() -> bool {
        Self::TELEMETRY_UPLOAD_ENABLED
    }

    pub const fn web_search_enabled() -> bool {
        Self::WEB_SEARCH_ENABLED
    }

    pub const fn background_execution_enabled() -> bool {
        false
    }

    pub const fn git_remote_enabled() -> bool {
        false
    }

    pub const fn mcp_enabled() -> bool {
        false
    }

    pub const fn automatic_downloads_enabled() -> bool {
        Self::AUTOMATIC_DOWNLOADS_ENABLED
    }
}

pub const APP_NAME: &str = "Orbit";
pub const APP_NAME_LOWERCASE: &str = "orbit";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const UPSTREAM_REVISION: &str = "d62d34e7670e83f6972ce583a54530bab66e8d9e";
pub const UPSTREAM_TAG: &str = "v1.31.0";

pub fn credential_namespace(server_url: &str, release_channel: &str) -> String {
    format!(
        "{}://credentials/{}/{}",
        APP_NAME_LOWERCASE, release_channel, server_url
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identity_is_orbit() {
        assert_eq!(APP_NAME, "Orbit");
        assert_eq!(APP_NAME_LOWERCASE, "orbit");
    }

    #[test]
    fn policy_defaults_are_safe() {
        assert!(LocalFirstPolicy::zero_cost_lock_enabled());
        assert!(!LocalFirstPolicy::account_required());
        assert!(!LocalFirstPolicy::auto_update_enabled());
        assert!(!LocalFirstPolicy::cloud_enabled());
        assert!(!LocalFirstPolicy::collaboration_enabled());
        assert!(!LocalFirstPolicy::crash_upload_enabled());
        assert!(!LocalFirstPolicy::hosted_ai_enabled());
        assert!(!LocalFirstPolicy::remote_development_enabled());
        assert!(!LocalFirstPolicy::telemetry_upload_enabled());
        assert!(!LocalFirstPolicy::web_search_enabled());
        assert!(!LocalFirstPolicy::automatic_downloads_enabled());
    }

    #[test]
    fn no_implicit_execution_or_remote_grant() {
        assert!(!LocalFirstPolicy::background_execution_enabled());
        assert!(!LocalFirstPolicy::git_remote_enabled());
        assert!(!LocalFirstPolicy::mcp_enabled());
    }

    #[test]
    fn upstream_metadata_is_pinned() {
        assert_eq!(UPSTREAM_TAG, "v1.31.0");
        assert_eq!(UPSTREAM_REVISION.len(), 40);
        assert!(!VERSION.is_empty());
    }

    #[test]
    fn environments_are_personal_use() {
        assert!(OrbitEnvironment::Development.is_personal_use());
        assert!(OrbitEnvironment::Production.is_personal_use());
    }

    #[test]
    fn credential_namespace_is_orbit_scoped() {
        let key = credential_namespace("https://zed.dev", "stable");
        assert_eq!(key, "orbit://credentials/stable/https://zed.dev");
        assert!(!key.starts_with("https://zed.dev"));
    }
}
