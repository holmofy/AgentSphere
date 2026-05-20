use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TenantListQuery {
    #[serde(default = "default_current")]
    pub current: i64,
    #[serde(default = "default_size")]
    pub size: i64,
    pub keyword: Option<String>,
    pub forbidden: Option<i16>,
}

fn default_current() -> i64 {
    1
}

fn default_size() -> i64 {
    10
}

/// 对齐 `PageResp` / `PageRespEx`
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PageResp<T: Serialize> {
    pub records: Vec<T>,
    pub total: i64,
    pub size: i64,
    pub current: i64,
    pub pages: i64,
}

/// 对齐 `TenantUpdateVO` / `TenantInsertVO`
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TenantUpsertBody {
    pub name_cn: String,
    pub short_name: Option<String>,
    pub logo: Option<String>,
    pub memo: Option<String>,
    pub contact_user: String,
    pub contact_phone: String,
}

/// 对齐 `TenantForbiddenVO`
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TenantForbiddenBody {
    pub tenant_id: String,
    #[serde(default)]
    pub forbidden: i16,
}

#[derive(Debug, Deserialize)]
pub struct DeleteTenantQuery {
    pub id: String,
}
