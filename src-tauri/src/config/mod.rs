mod store;

pub use store::{AuthType, ConfigError, ConfigStore, RedisTargetConfig, ServerRecord};
pub(crate) use store::write_atomic;
