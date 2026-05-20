//! 对齐 Java `UserAuthConfig`（prefix `user.auth`）

use schemars::JsonSchema;
use serde::Deserialize;
use summer::config::Configurable;

summer::submit_config_schema!("user.auth", UserAuthSettings);

#[derive(Debug, Clone, Deserialize, Configurable, JsonSchema)]
#[config_prefix = "user.auth"]
pub struct UserAuthSettings {
    /// 登录失败多少次后触发锁定
    #[serde(default = "default_max_retry")]
    pub max_retry: u32,
    /// 失败计数窗口（秒）
    #[serde(default = "default_retry_time_secs")]
    pub retry_time_secs: u64,
    /// 锁定持续时间（秒）
    #[serde(default = "default_lock_time_secs")]
    pub lock_time_secs: u64,
    /// 用户权限缓存 TTL（秒），对齐 Java `UserAuthConfig.permExpire`（默认 30 分钟）
    #[serde(default = "default_perm_expire_secs")]
    pub perm_expire_secs: u64,
}

fn default_max_retry() -> u32 {
    5
}

fn default_retry_time_secs() -> u64 {
    60
}

fn default_lock_time_secs() -> u64 {
    300
}

fn default_perm_expire_secs() -> u64 {
    1800
}
