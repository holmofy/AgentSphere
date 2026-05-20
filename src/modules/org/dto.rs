use serde::{Deserialize, Serialize};

use crate::repo::org_db::OrgTreeDto;

/// 对齐 SDK `OrgNodeQueryVO`
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OrgNodeQuery {
    pub parent_id: Option<String>,
    pub node_type: Option<i16>,
    pub node_category: Option<i16>,
    pub forbidden: Option<i16>,
    pub keyword: Option<String>,
    #[serde(default)]
    pub return_parent: bool,
}

/// 对齐 `TreeNode<OrgTree>`（字段名按常见 Java 树结构）
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TreeNodeDto {
    pub data: OrgTreeDto,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub children: Vec<TreeNodeDto>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OrgTreeUpdateBody {
    pub node_name: String,
    pub short_name: String,
    #[serde(default)]
    pub memo: Option<String>,
    #[serde(default)]
    pub parent_id: Option<String>,
    #[serde(default = "default_node_category")]
    pub node_category: i16,
    pub exist_type: i16,
}

fn default_node_category() -> i16 {
    2
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OrgTreeCreateBody {
    #[serde(flatten)]
    pub base: OrgTreeUpdateBody,
    #[serde(default = "default_node_type_org")]
    pub node_type: i16,
}

fn default_node_type_org() -> i16 {
    0
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OrgSwitchBody {
    pub node_id: String,
    #[serde(default)]
    pub forbidden: i16,
}

/// `GET /org/child` 仅 Spring 风格 `parentId` 参数（其余筛选与 Java 一致为 null）
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OrgChildQuery {
    #[serde(default)]
    pub parent_id: Option<String>,
}

/// 对齐 `NodeMoveVO`（`parentId` / `prevId` 缺省为 `""`）
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NodeMoveBody {
    pub node_id: String,
    #[serde(default)]
    pub parent_id: String,
    #[serde(default)]
    pub prev_id: String,
}

#[derive(Debug, Deserialize)]
pub struct DeleteOrgQuery {
    pub id: String,
}
