//! 对齐 Java `OrgTreeService`

use std::collections::{HashMap, HashSet};

use summer_sqlx::ConnectPool;
use summer_web::error::{KnownWebError, WebError};

use crate::constants::{org_id, ID_PATH_SPLITTER};
use crate::repo::org_db::{self, OrgTreeDto, OrgTreeInsert};

use super::dto::{
    DeleteOrgQuery, NodeMoveBody, OrgChildQuery, OrgNodeQuery, OrgSwitchBody, OrgTreeCreateBody,
    OrgTreeUpdateBody, TreeNodeDto,
};

const NODE_ORG: i16 = 0;
const NODE_DEPT: i16 = 1;
const NODE_CAT_PROJECT: i16 = 0;

fn se(e: anyhow::Error) -> WebError {
    WebError::ServerError(e.into())
}

fn tenant_root_id(tenant_id: &str) -> String {
    org_id(tenant_id, 0)
}

fn blank_parent(s: &Option<String>) -> bool {
    s.as_ref().map_or(true, |x| x.is_empty())
}

/// 对齐 `OrgTreeService.findDeptDirectOrg`
pub fn find_dept_direct_org(id_path: &str) -> Option<String> {
    id_path
        .rsplit(ID_PATH_SPLITTER)
        .find(|p| !p.is_empty() && p.contains("-ORG-"))
        .map(|s| s.to_string())
}

async fn tenant_for_login_user(pool: &ConnectPool, op_user_id: &str) -> Result<String, WebError> {
    crate::repo::user_ctx::tenant_id_for_user(pool, op_user_id)
        .await
        .map_err(se)?
        .filter(|t| !t.is_empty())
        .ok_or_else(|| KnownWebError::unauthorized("租户上下文无效").into())
}

fn check_level_allow(
    tenant_id: &str,
    node_type: i16,
    _node_category: i16,
    parent: Option<&OrgTreeDto>,
) -> Result<(), WebError> {
    let root_id = tenant_root_id(tenant_id);
    match parent {
        None => {
            if node_type != NODE_ORG {
                return Err(KnownWebError::bad_request("根节点下面只能挂组织").into());
            }
            Ok(())
        }
        Some(p) if p.id == root_id => {
            if node_type != NODE_ORG {
                return Err(KnownWebError::bad_request("根节点下面只能挂组织").into());
            }
            Ok(())
        }
        Some(parent) => {
            let allowed: &[i16] = match parent.node_type {
                NODE_ORG => &[NODE_ORG, NODE_DEPT],
                NODE_DEPT => &[NODE_DEPT],
                _ => &[],
            };
            if !allowed.contains(&node_type) {
                return Err(KnownWebError::bad_request("父节点类型不允许挂载该节点类型").into());
            }
            if parent.node_category == NODE_CAT_PROJECT && node_type != NODE_DEPT {
                return Err(KnownWebError::bad_request("项目部下面不能挂其他组织").into());
            }
            Ok(())
        }
    }
}

async fn load_parent_checked(
    pool: &ConnectPool,
    tenant_id: &str,
    parent_id: Option<&str>,
) -> Result<Option<OrgTreeDto>, WebError> {
    match parent_id.filter(|s| !s.is_empty()) {
        None => Ok(None),
        Some(pid) => {
            let p = org_db::get_org(pool, pid, tenant_id)
                .await
                .map_err(se)?
                .ok_or_else(|| KnownWebError::bad_request("父节点不存在"))?;
            if p.tenant_id != tenant_id {
                return Err(KnownWebError::bad_request("父节点不属于当前租户").into());
            }
            Ok(Some(p))
        }
    }
}

fn validate_upsert(vo: &OrgTreeUpdateBody) -> Result<(), WebError> {
    if vo.node_name.is_empty() || vo.node_name.len() > 50 {
        return Err(KnownWebError::bad_request("名称长度必须在1到50之间").into());
    }
    if vo.short_name.is_empty() || vo.short_name.len() > 12 {
        return Err(KnownWebError::bad_request("简称长度不能超过12").into());
    }
    let memo = vo.memo.as_deref().unwrap_or("");
    if memo.len() > 200 {
        return Err(KnownWebError::bad_request("说明长度不能超过200").into());
    }
    if vo.exist_type < 0 || vo.exist_type > 1 {
        return Err(KnownWebError::bad_request("存在类型只能为0-1").into());
    }
    Ok(())
}

async fn update_parent_in_db(
    pool: &ConnectPool,
    tenant_id: &str,
    node: &OrgTreeDto,
    new_parent_id: &str,
) -> Result<(), WebError> {
    let parent = org_db::get_org(pool, new_parent_id, tenant_id)
        .await
        .map_err(se)?
        .ok_or_else(|| KnownWebError::bad_request("父节点不存在"))?;
    if parent.tenant_id != tenant_id {
        return Err(KnownWebError::bad_request("当前节点和父节点属于不同的租户").into());
    }
    if parent.id_path.contains(&node.id) {
        return Err(KnownWebError::bad_request("父节点不能是当前节点的子节点").into());
    }
    check_level_allow(tenant_id, node.node_type, node.node_category, Some(&parent))?;
    let old_path = node.id_path.as_str();
    let new_path = format!("{}{}{}", parent.id_path, ID_PATH_SPLITTER, node.id);
    if node.node_type == NODE_DEPT {
        let o = find_dept_direct_org(old_path);
        let n = find_dept_direct_org(&new_path);
        if o != n {
            return Err(KnownWebError::unauthorized("部门不能跨组织移动").into());
        }
    }
    if org_db::sibling_name_clash(
        pool,
        tenant_id,
        new_parent_id,
        &node.node_name,
        &node.short_name,
        Some(node.id.as_str()),
    )
    .await
    .map_err(se)?
    {
        return Err(KnownWebError::bad_request("同一层级的名称、简称均不能重复").into());
    }
    org_db::update_id_path_prefix(pool, tenant_id, old_path, &new_path)
        .await
        .map_err(se)?;
    Ok(())
}

fn build_tree_layer(map: &HashMap<String, Vec<OrgTreeDto>>, parent_id: &str) -> Vec<TreeNodeDto> {
    let Some(children) = map.get(parent_id) else {
        return vec![];
    };
    children
        .iter()
        .map(|t| TreeNodeDto {
            data: t.clone(),
            children: build_tree_layer(map, t.id.as_str()),
        })
        .collect()
}

pub async fn get_by_id(
    pool: &ConnectPool,
    op_user_id: &str,
    id: &str,
) -> Result<OrgTreeDto, WebError> {
    let tenant = tenant_for_login_user(pool, op_user_id).await?;
    let row = org_db::get_org(pool, id, &tenant)
        .await
        .map_err(se)?
        .ok_or_else(|| KnownWebError::bad_request("指定节点不存在"))?;
    if row.tenant_id != tenant {
        return Err(KnownWebError::unauthorized("无权限").into());
    }
    Ok(row)
}

pub async fn list_org_tree(
    pool: &ConnectPool,
    tenant_id: &str,
    vo: &OrgNodeQuery,
    build_tree: bool,
) -> Result<Vec<OrgTreeDto>, WebError> {
    let parent_id = if blank_parent(&vo.parent_id) {
        tenant_root_id(tenant_id)
    } else {
        vo.parent_id.as_ref().unwrap().clone()
    };
    let root = org_db::get_org(pool, &parent_id, tenant_id)
        .await
        .map_err(se)?
        .ok_or_else(|| KnownWebError::bad_request("指定节点不存在"))?;
    if root.tenant_id != tenant_id {
        return Err(KnownWebError::unauthorized("无权限").into());
    }
    let path_prefix = format!("{}{}", root.id_path, ID_PATH_SPLITTER);
    let kw = vo.keyword.as_deref().filter(|s| !s.is_empty());
    let mut rows = org_db::list_children(
        pool,
        tenant_id,
        &path_prefix,
        vo.node_type,
        vo.node_category,
        vo.forbidden,
        kw,
    )
    .await
    .map_err(se)?;
    if build_tree {
        let root_id = tenant_root_id(tenant_id);
        let mut ids: HashSet<String> = HashSet::new();
        for r in &rows {
            for seg in r.id_path.split(ID_PATH_SPLITTER) {
                if !seg.is_empty() {
                    ids.insert(seg.to_string());
                }
            }
        }
        ids.remove(&root_id);
        if ids.is_empty() {
            rows = vec![];
        } else {
            let v: Vec<String> = ids.into_iter().collect();
            rows = org_db::select_by_ids(pool, &v).await.map_err(se)?;
            rows.retain(|r| r.tenant_id == tenant_id);
        }
    }
    Ok(rows)
}

pub async fn list_flat(
    pool: &ConnectPool,
    op_user_id: &str,
    vo: OrgNodeQuery,
) -> Result<Vec<OrgTreeDto>, WebError> {
    let tenant = tenant_for_login_user(pool, op_user_id).await?;
    list_org_tree(pool, &tenant, &vo, false).await
}

pub async fn tree(
    pool: &ConnectPool,
    op_user_id: &str,
    vo: OrgNodeQuery,
) -> Result<Vec<TreeNodeDto>, WebError> {
    let tenant = tenant_for_login_user(pool, op_user_id).await?;
    let parent_id = if blank_parent(&vo.parent_id) {
        tenant_root_id(&tenant)
    } else {
        vo.parent_id.as_ref().unwrap().clone()
    };
    let root = org_db::get_org(pool, &parent_id, &tenant)
        .await
        .map_err(se)?
        .ok_or_else(|| KnownWebError::bad_request("指定节点不存在"))?;
    if root.tenant_id != tenant {
        return Err(KnownWebError::unauthorized("无权限").into());
    }
    let flat = list_org_tree(pool, &tenant, &vo, true).await?;
    let mut map: HashMap<String, Vec<OrgTreeDto>> = HashMap::new();
    for node in flat {
        let k = if node.parent_id.is_empty() {
            String::new()
        } else {
            node.parent_id.clone()
        };
        map.entry(k).or_default().push(node);
    }
    for v in map.values_mut() {
        v.sort_by_key(|n| n.show_order);
    }
    let children = build_tree_layer(&map, root.id.as_str());
    if vo.return_parent {
        Ok(vec![TreeNodeDto {
            data: root.clone(),
            children,
        }])
    } else {
        Ok(children)
    }
}

pub async fn list_direct_children(
    pool: &ConnectPool,
    op_user_id: &str,
    q: OrgChildQuery,
) -> Result<Vec<OrgTreeDto>, WebError> {
    let tenant = tenant_for_login_user(pool, op_user_id).await?;
    let parent_id = if blank_parent(&q.parent_id) {
        tenant_root_id(&tenant)
    } else {
        let pid = q.parent_id.as_ref().unwrap();
        load_parent_checked(pool, &tenant, Some(pid.as_str())).await?;
        pid.clone()
    };
    org_db::list_direct_children(
        pool,
        &tenant,
        &parent_id,
        None,
        None,
        None,
        None,
    )
    .await
    .map_err(se)
}

pub async fn create(
    pool: &ConnectPool,
    op_user_id: &str,
    vo: OrgTreeCreateBody,
) -> Result<OrgTreeDto, WebError> {
    validate_upsert(&vo.base)?;
    if vo.node_type < 0 || vo.node_type > 1 {
        return Err(KnownWebError::bad_request("节点类型只能为0-1").into());
    }
    let tenant = tenant_for_login_user(pool, op_user_id).await?;
    let parent = load_parent_checked(pool, &tenant, vo.base.parent_id.as_deref()).await?;
    let root_id = tenant_root_id(&tenant);
    let (parent_id_for_row, path_prefix_for_new) = match &parent {
        None => (root_id.as_str(), root_id.as_str()),
        Some(p) => (p.id.as_str(), p.id_path.as_str()),
    };
    check_level_allow(
        &tenant,
        vo.node_type,
        vo.base.node_category,
        parent.as_ref(),
    )?;
    if vo.node_type == NODE_ORG {
        let n = org_db::count_org_name_tenant(pool, &tenant, &vo.base.node_name)
            .await
            .map_err(se)?;
        if n > 0 {
            return Err(KnownWebError::bad_request("组织名不能重复").into());
        }
    }
    let seq = if vo.node_type == NODE_DEPT {
        org_db::next_dept_seq(pool, &tenant).await.map_err(se)?
    } else {
        org_db::next_org_seq(pool, &tenant).await.map_err(se)?
    };
    let id = org_db::new_org_node_id(&tenant, vo.node_type, seq);
    let id_path = format!("{}{}{}", path_prefix_for_new, ID_PATH_SPLITTER, id);
    let memo = vo.base.memo.as_deref().unwrap_or("");
    if org_db::sibling_name_clash(
        pool,
        &tenant,
        parent_id_for_row,
        &vo.base.node_name,
        &vo.base.short_name,
        None,
    )
    .await
    .map_err(se)?
    {
        return Err(KnownWebError::bad_request("同一层级的名称、简称均不能重复").into());
    }
    let row = OrgTreeInsert {
        id: id.as_str(),
        node_name: vo.base.node_name.as_str(),
        short_name: vo.base.short_name.as_str(),
        memo,
        node_type: vo.node_type,
        exist_type: vo.base.exist_type,
        node_category: vo.base.node_category,
        parent_id: parent_id_for_row,
        id_path: id_path.as_str(),
        tenant_id: tenant.as_str(),
        op_user: op_user_id,
    };
    org_db::insert_org_append(pool, &row).await.map_err(se)?;
    org_db::get_org(pool, &id, &tenant)
        .await
        .map_err(se)?
        .ok_or_else(|| KnownWebError::bad_request("创建失败").into())
}

pub async fn update(
    pool: &ConnectPool,
    id: &str,
    op_user_id: &str,
    vo: OrgTreeUpdateBody,
) -> Result<OrgTreeDto, WebError> {
    validate_upsert(&vo)?;
    let tenant = tenant_for_login_user(pool, op_user_id).await?;
    let root_id = tenant_root_id(&tenant);
    let entity = org_db::get_org(pool, id, &tenant)
        .await
        .map_err(se)?
        .ok_or_else(|| KnownWebError::bad_request("指定节点不存在"))?;
    if entity.tenant_id != tenant {
        return Err(KnownWebError::unauthorized("无权限").into());
    }
    if entity.id == root_id {
        return Err(KnownWebError::unauthorized("禁止更新根节点").into());
    }
    let target_parent = if blank_parent(&vo.parent_id) {
        root_id.clone()
    } else {
        vo.parent_id.as_ref().unwrap().clone()
    };
    let mut parent_changed = false;
    if entity.parent_id != target_parent {
        if target_parent == id {
            return Err(KnownWebError::bad_request("父节点不能是自身").into());
        }
        update_parent_in_db(pool, &tenant, &entity, &target_parent).await?;
        parent_changed = true;
    }
    let show_order = if parent_changed {
        org_db::get_child_max_show_order(pool, &tenant, &target_parent)
            .await
            .map_err(se)?
            + 1
    } else {
        entity.show_order
    };
    let parent_for_sibling = target_parent.as_str();
    if org_db::sibling_name_clash(
        pool,
        &tenant,
        parent_for_sibling,
        &vo.node_name,
        &vo.short_name,
        Some(id),
    )
    .await
    .map_err(se)?
    {
        return Err(KnownWebError::bad_request("同一层级的名称、简称均不能重复").into());
    }
    let memo = vo.memo.as_deref().unwrap_or("");
    org_db::update_org_row(
        pool,
        id,
        &tenant,
        &vo.node_name,
        &vo.short_name,
        memo,
        &target_parent,
        vo.node_category,
        vo.exist_type,
        show_order,
        op_user_id,
    )
    .await
    .map_err(se)?;
    org_db::get_org(pool, id, &tenant)
        .await
        .map_err(se)?
        .ok_or_else(|| KnownWebError::bad_request("更新失败").into())
}

pub async fn switch_status(
    pool: &ConnectPool,
    op_user_id: &str,
    vo: OrgSwitchBody,
) -> Result<(), WebError> {
    let tenant = tenant_for_login_user(pool, op_user_id).await?;
    let root_id = tenant_root_id(&tenant);
    if vo.node_id == root_id {
        return Err(KnownWebError::bad_request("禁止操作根节点").into());
    }
    let node = org_db::get_org(pool, &vo.node_id, &tenant)
        .await
        .map_err(se)?
        .ok_or_else(|| KnownWebError::bad_request("节点不存在"))?;
    if node.tenant_id != tenant {
        return Err(KnownWebError::unauthorized("无权限").into());
    }
    if node.forbidden == vo.forbidden {
        return Ok(());
    }
    if node.parent_id == root_id {
        return Err(KnownWebError::bad_request("无法禁用根组织").into());
    }
    org_db::set_forbidden_subtree(pool, &tenant, &node.id_path, vo.forbidden)
        .await
        .map_err(se)?;
    Ok(())
}

pub async fn move_node(pool: &ConnectPool, op_user_id: &str, vo: NodeMoveBody) -> Result<(), WebError> {
    if vo.node_id == vo.parent_id || vo.node_id == vo.prev_id {
        return Err(KnownWebError::bad_request("参数错误").into());
    }
    let tenant = tenant_for_login_user(pool, op_user_id).await?;
    let root_id = tenant_root_id(&tenant);
    if vo.node_id == root_id {
        return Err(KnownWebError::bad_request("禁止移动根节点").into());
    }
    let target_parent = if vo.parent_id.is_empty() {
        root_id.clone()
    } else {
        vo.parent_id.clone()
    };
    let node = org_db::get_org(pool, &vo.node_id, &tenant)
        .await
        .map_err(se)?
        .ok_or_else(|| KnownWebError::bad_request("节点不存在"))?;
    if node.tenant_id != tenant {
        return Err(KnownWebError::unauthorized("无权限").into());
    }
    if !vo.prev_id.is_empty() {
        let prev = org_db::get_org(pool, &vo.prev_id, &tenant)
            .await
            .map_err(se)?
            .ok_or_else(|| KnownWebError::bad_request("前一个节点不存在"))?;
        if prev.parent_id != target_parent {
            return Err(
                KnownWebError::bad_request("前一个节点和当前节点不属于同一个父节点").into(),
            );
        }
    }
    if target_parent != node.parent_id {
        update_parent_in_db(pool, &tenant, &node, &target_parent).await?;
    }
    let target_idx = if vo.prev_id.is_empty() {
        0
    } else {
        let prev = org_db::get_org(pool, &vo.prev_id, &tenant)
            .await
            .map_err(se)?
            .ok_or_else(|| KnownWebError::bad_request("前一个节点不存在"))?;
        prev.show_order + 1
    };
    org_db::bump_show_order_from(pool, &tenant, &target_parent, target_idx)
        .await
        .map_err(se)?;
    org_db::update_org_parent_show_only(
        pool,
        &vo.node_id,
        &tenant,
        &target_parent,
        target_idx,
        op_user_id,
    )
    .await
    .map_err(se)?;
    Ok(())
}

pub async fn delete(
    pool: &ConnectPool,
    op_user_id: &str,
    q: DeleteOrgQuery,
) -> Result<(), WebError> {
    let tenant = tenant_for_login_user(pool, op_user_id).await?;
    let id = q.id.as_str();
    let node = match org_db::get_org(pool, id, &tenant).await.map_err(se)? {
        Some(n) => n,
        None => return Ok(()),
    };
    if node.tenant_id != tenant {
        return Err(KnownWebError::unauthorized("无权限").into());
    }
    if node.id == tenant_root_id(&tenant) {
        return Err(KnownWebError::unauthorized("不能删除根节点").into());
    }
    let rows = org_db::list_children(pool, &tenant, &node.id_path, None, None, None, None)
        .await
        .map_err(se)?;
    let mut ids: HashSet<String> = rows.into_iter().map(|r| r.id).collect();
    ids.insert(id.to_string());
    let id_vec: Vec<String> = ids.into_iter().collect();
    if org_db::user_org_exists_for_nodes(pool, &tenant, &id_vec)
        .await
        .map_err(se)?
    {
        return Err(
            KnownWebError::unauthorized("节点或子节点已关联用户，需要将用户移出才能删除").into(),
        );
    }
    let ts = chrono::Utc::now().timestamp_millis();
    org_db::soft_delete_orgs(pool, &tenant, &id_vec, ts, op_user_id)
        .await
        .map_err(se)?;
    Ok(())
}
