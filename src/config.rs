//! Sa-Token 路径规则（对齐 Java：仅拦截门户 `/api/portal/v1/**`，放行登录与验证码）

use summer_sa_token::{PathAuthBuilder, SaTokenConfigurator};

pub struct AuthPathConfig;

impl SaTokenConfigurator for AuthPathConfig {
    fn configure_path_auth(&self, auth: PathAuthBuilder) -> PathAuthBuilder {
        auth.include("/api/portal/v1/**")
            .exclude("/api/portal/v1/auth/captcha")
            .exclude("/api/portal/v1/auth/login")
    }
}
