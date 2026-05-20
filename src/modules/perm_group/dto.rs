use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::repo::perm_group_db::PermUnitGroupRow;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PermUnitGroupTreeQuery {
    #[serde(default)]
    pub parent_id: String,
    pub keyword: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PermUnitGroupChildQuery {
    #[serde(default)]
    pub parent_id: String,
    pub keyword: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct PermUnitGroupCreateBody {
    #[serde(flatten)]
    pub base: PermUnitGroupUpsertBody,
    /// 0-RBAC，1-ABAC，影响 ID 模板（对齐 `PermUnitGroupCreateVO.policyModel`）
    #[serde(default = "default_policy_model", rename = "policyModel")]
    pub policy_model: i16,
}

fn default_policy_model() -> i16 {
    0
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PermUnitGroupUpsertBody {
    pub node_name: String,
    #[serde(default)]
    pub memo: Option<String>,
    #[serde(default)]
    pub parent_id: String,
}

#[derive(Debug, Deserialize)]
pub struct PermGroupDeleteQuery {
    pub id: String,
}

/// 对齐 `TreeNode<PermUnitGroup>`
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PermGroupTreeNode {
    pub data: PermUnitGroupRow,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub children: Vec<PermGroupTreeNode>,
}

/// 对齐 `PermGroupDetailDTO`
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PermGroupDetailDto {
    pub id: String,
    pub node_name: String,
    pub memo: String,
    pub parent_id: String,
    pub id_path: String,
    pub show_order: i32,
    pub tenant_id: String,
    pub create_user: String,
    pub update_user: String,
    pub create_time: DateTime<Utc>,
    pub update_time: DateTime<Utc>,
    pub delete_time: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_name: Option<String>,
}

impl From<PermUnitGroupRow> for PermGroupDetailDto {
    fn from(r: PermUnitGroupRow) -> Self {
        Self {
            id: r.id,
            node_name: r.node_name,
            memo: r.memo,
            parent_id: r.parent_id,
            id_path: r.id_path,
            show_order: r.show_order,
            tenant_id: r.tenant_id,
            create_user: r.create_user,
            update_user: r.update_user,
            create_time: r.create_time,
            update_time: r.update_time,
            delete_time: r.delete_time,
            parent_name: None,
        }
    }
}
