use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// 对齐 `CaptchaDTO`：字段名 `id` / `base64`
#[derive(Debug, Serialize)]
pub struct CaptchaDto {
    pub id: String,
    pub base64: String,
}

/// 对齐 `LoginVO`（JSON camelCase：`captchaId`、`tenantId` 等）
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LoginVo {
    pub account: Option<String>,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub password: String,
    pub captcha_id: String,
    pub captcha_code: String,
    pub tenant_id: Option<String>,
}

/// 对齐 `LoginRespDTO`
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LoginRespDto {
    pub token: String,
    pub user_id: String,
    pub tenant_id: String,
    pub admin_flag: i32,
    pub org_id: String,
    pub real_name: String,
    pub avatar: String,
    pub last_login_time: Option<DateTime<Utc>>,
}
