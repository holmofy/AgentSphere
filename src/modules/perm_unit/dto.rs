use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::modules::tenant::dto::PageResp;

/// 列表行（含 `appNames`），对齐 `PermUnitDTO`
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PermUnitListDto {
    pub id: String,
    pub name_cn: String,
    pub policy_model: i16,
    pub belong_to: String,
    pub group_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub app_names: Option<Vec<String>>,
    pub memo: String,
    pub forbidden: i16,
    pub tenant_id: String,
    pub create_user: String,
    pub update_user: String,
    pub create_time: DateTime<Utc>,
    pub update_time: DateTime<Utc>,
}

pub type PermUnitPageResp = PageResp<PermUnitListDto>;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PermUnitListQuery {
    #[serde(default = "default_current")]
    pub current: i64,
    #[serde(default = "default_size")]
    pub size: i64,
    pub name: Option<String>,
    pub belong_to: Option<String>,
    pub forbidden: Option<i16>,
    /// 0 本级，1 下级，2 本下（默认 2），与 `TreeQueryLevelEnum` 一致
    #[serde(default = "default_level")]
    pub level: i32,
}

fn default_current() -> i64 {
    1
}

fn default_size() -> i64 {
    10
}

fn default_level() -> i32 {
    2
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PermUnitUpsertBody {
    pub name_cn: String,
    #[serde(default)]
    pub memo: Option<String>,
    pub belong_to: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PermUnitForbidBody {
    pub unit_id: String,
    #[serde(default)]
    pub forbidden: i16,
}

#[derive(Debug, Deserialize)]
pub struct PermUnitDeleteQuery {
    pub id: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BatchDeleteBody {
    #[serde(default)]
    pub ids: Vec<String>,
}
