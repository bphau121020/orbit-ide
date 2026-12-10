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

    pub const fn zero_cost_lock_enabled() -> bool {
        Self::ZERO_COST_LOCK_DEFAULT
    }

    pub const fn account_required() -> bool {
        Self::ACCOUNT_REQUIRED
    }

    pub const fn auto_update_enabled() -> bool {
        Self::AUTO_UPDATE_ENABLED
    }
}

pub const APP_NAME: &str = "Orbit";
pub const APP_NAME_LOWERCASE: &str = "orbit";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const UPSTREAM_REVISION: &str = "d62d34e7670e83f6972ce583a54530bab66e8d9e";
pub const UPSTREAM_TAG: &str = "v1.31.0";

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
}
