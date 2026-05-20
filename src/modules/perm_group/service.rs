//! 对齐 Java `PermUnitGroupService` / `PermUnitGroupController`

use std::collections::{HashMap, HashSet};

use sqlx::Error as SqlxError;
use summer_sqlx::ConnectPool;
use summer_web::error::{KnownWebError, WebError};

use crate::constants::{perm_policy_group_id, perm_role_group_id, ID_PATH_SPLITTER};
use crate::repo::perm_group_db::{self, PermUnitGroupRow};
use crate::repo::user_ctx;

use super::dto::{
    PermGroupDetailDto, PermGroupDeleteQuery, PermGroupTreeNode, PermUnitGroupChildQuery,
    PermUnitGroupCreateBody, PermUnitGroupTreeQuery, PermUnitGroupUpsertBody,
};
use crate::modules::org::dto::NodeMoveBody;

fn se(e: anyhow::Error) -> WebError {
    WebError::ServerError(e.into())
}

fn map_group_sqlx(e: SqlxError) -> WebError {
    if let SqlxError::Database(ref dbe) = e {
        if dbe.code().as_deref() == Some("23505") {
            return KnownWebError::bad_request("同一层级的名称不能重复").into();
        }
    }
    WebError::ServerError(e.into())
}

async fn tenant_for_login_user(pool: &ConnectPool, op_user_id: &str) -> Result<String, WebError> {
    user_ctx::tenant_id_for_user(pool, op_user_id)
        .await
        .map_err(se)?
        .filter(|t| !t.is_empty())
        .ok_or_else(|| KnownWebError::unauthorized("租户上下文无效").into())
}

fn validate_upsert(node_name: &str, memo: &str) -> Result<(), WebError> {
    if node_name.is_empty() || node_name.len() > 50 {
        return Err(KnownWebError::bad_request("名称长度必须在1到50之间").into());
    }
    if memo.len() > 200 {
        return Err(KnownWebError::bad_request("说明长度不能超过200").into());
    }
    Ok(())
}

async fn check_parent(
    pool: &ConnectPool,
    tenant_id: &str,
    parent_id: &str,
) -> Result<Option<PermUnitGroupRow>, WebError> {
    if parent_id.is_empty() {
        return Ok(None);
    }
    let p = perm_group_db::get_group(pool, parent_id, tenant_id)
        .await
        .map_err(se)?
        .ok_or_else(|| KnownWebError::bad_request("父节点不存在"))?;
    Ok(Some(p))
}

async fn update_parent_paths(
    pool: &ConnectPool,
    tenant_id: &str,
    node: &PermUnitGroupRow,
    new_parent_id: &str,
) -> Result<(), WebError> {
    let parent = check_parent(pool, tenant_id, new_parent_id).await?;
    if let Some(ref p) = parent {
        if p.id_path.contains(&node.id) {
            return Err(KnownWebError::bad_request("父节点不能是子节点").into());
        }
    }
    let old_path = node.id_path.as_str();
    let new_path = if let Some(ref p) = parent {
        format!("{}{}{}", p.id_path, ID_PATH_SPLITTER, node.id)
    } else {
        node.id.clone()
    };
    perm_group_db::update_id_path_prefix(pool, tenant_id, old_path, &new_path)
        .await
        .map_err(se)?;
    Ok(())
}

fn build_tree(
    map: &HashMap<String, Vec<PermUnitGroupRow>>,
    parent_id: &str,
) -> Vec<PermGroupTreeNode> {
    let Some(children) = map.get(parent_id) else {
        return vec![];
    };
    children
        .iter()
        .map(|g| PermGroupTreeNode {
            data: g.clone(),
            children: build_tree(map, g.id.as_str()),
        })
        .collect()
}

pub async fn get_detail(
    pool: &ConnectPool,
    op_user_id: &str,
    id: &str,
) -> Result<Option<PermGroupDetailDto>, WebError> {
    let tenant = tenant_for_login_user(pool, op_user_id).await?;
    let row = match perm_group_db::get_group(pool, id, &tenant)
        .await
        .map_err(se)?
    {
        Some(r) => r,
        None => return Ok(None),
    };
    let mut dto = PermGroupDetailDto::from(row);
    if !dto.parent_id.is_empty() {
        if let Some(p) = perm_group_db::get_group(pool, &dto.parent_id, &tenant)
            .await
            .map_err(se)?
        {
            dto.parent_name = Some(p.node_name);
        }
    }
    Ok(Some(dto))
}

pub async fn tree(
    pool: &ConnectPool,
    op_user_id: &str,
    q: PermUnitGroupTreeQuery,
) -> Result<Vec<PermGroupTreeNode>, WebError> {
    let tenant = tenant_for_login_user(pool, op_user_id).await?;
    let path_like = if q.parent_id.is_empty() {
        None
    } else {
        let p = perm_group_db::get_group(pool, &q.parent_id, &tenant)
            .await
            .map_err(se)?
            .ok_or_else(|| KnownWebError::bad_request("父节点不存在"))?;
        Some(format!("{}{}%", p.id_path, ID_PATH_SPLITTER))
    };
    let kw = q.keyword.as_deref().filter(|s| !s.is_empty());
    let mut rows = perm_group_db::list_children(pool, &tenant, path_like.as_deref(), kw)
        .await
        .map_err(se)?;
    let mut idset: HashSet<String> = HashSet::new();
    for r in &rows {
        for seg in r.id_path.split(ID_PATH_SPLITTER) {
            if !seg.is_empty() {
                idset.insert(seg.to_string());
            }
        }
    }
    if idset.len() > rows.len() {
        let v: Vec<String> = idset.into_iter().collect();
        rows = perm_group_db::select_groups_by_ids(pool, &tenant, &v)
            .await
            .map_err(se)?;
    }
    let root_id = if q.parent_id.is_empty() {
        String::new()
    } else {
        q.parent_id.clone()
    };
    let mut map: HashMap<String, Vec<PermUnitGroupRow>> = HashMap::new();
    for g in rows {
        map.entry(g.parent_id.clone()).or_default().push(g);
    }
    for v in map.values_mut() {
        v.sort_by_key(|x| x.show_order);
    }
    Ok(build_tree(&map, root_id.as_str()))
}

pub async fn list_direct_children(
    pool: &ConnectPool,
    op_user_id: &str,
    q: PermUnitGroupChildQuery,
) -> Result<Vec<PermUnitGroupRow>, WebError> {
    let tenant = tenant_for_login_user(pool, op_user_id).await?;
    if !q.parent_id.is_empty() {
        check_parent(pool, &tenant, &q.parent_id).await?;
    }
    let kw = q.keyword.as_deref().filter(|s| !s.is_empty());
    perm_group_db::list_direct_children(pool, &tenant, &q.parent_id, kw)
        .await
        .map_err(se)
}

pub async fn create(
    pool: &ConnectPool,
    op_user_id: &str,
    vo: PermUnitGroupCreateBody,
) -> Result<PermUnitGroupRow, WebError> {
    let memo = vo.base.memo.as_deref().unwrap_or("");
    validate_upsert(&vo.base.node_name, memo)?;
    if vo.policy_model < 0 || vo.policy_model > 1 {
        return Err(KnownWebError::bad_request("策略模型只能为0或1").into());
    }
    let tenant = tenant_for_login_user(pool, op_user_id).await?;
    let parent = check_parent(pool, &tenant, &vo.base.parent_id).await?;
    let parent_id_str = parent.as_ref().map(|p| p.id.as_str()).unwrap_or("");
    let parent_path = parent.as_ref().map(|p| p.id_path.as_str()).unwrap_or("");
    let cnt = perm_group_db::count_groups_tenant(pool, &tenant)
        .await
        .map_err(se)? as i32;
    let id = if vo.policy_model == 1 {
        perm_policy_group_id(&tenant, cnt)
    } else {
        perm_role_group_id(&tenant, cnt)
    };
    let id_path = if parent.is_none() {
        id.clone()
    } else {
        format!("{}{}{}", parent_path, ID_PATH_SPLITTER, id)
    };
    perm_group_db::insert_group_append(
        pool,
        &id,
        &vo.base.node_name,
        memo,
        parent_id_str,
        &id_path,
        &tenant,
        op_user_id,
    )
    .await
    .map_err(map_group_sqlx)?;
    perm_group_db::get_group(pool, &id, &tenant)
        .await
        .map_err(se)?
        .ok_or_else(|| KnownWebError::bad_request("创建失败").into())
}

pub async fn update(
    pool: &ConnectPool,
    id: &str,
    op_user_id: &str,
    vo: PermUnitGroupUpsertBody,
) -> Result<PermUnitGroupRow, WebError> {
    let memo = vo.memo.as_deref().unwrap_or("");
    validate_upsert(&vo.node_name, memo)?;
    let tenant = tenant_for_login_user(pool, op_user_id).await?;
    let entity = perm_group_db::get_group(pool, id, &tenant)
        .await
        .map_err(se)?
        .ok_or_else(|| KnownWebError::bad_request("指定节点不存在"))?;
    if entity.tenant_id != tenant {
        return Err(KnownWebError::unauthorized("无权限").into());
    }
    let mut show_order = entity.show_order;
    if vo.parent_id != entity.parent_id {
        if vo.parent_id == id {
            return Err(KnownWebError::bad_request("父节点不能是自身").into());
        }
        update_parent_paths(pool, &tenant, &entity, &vo.parent_id).await?;
        show_order = perm_group_db::get_child_max_show_order(pool, &tenant, &vo.parent_id)
            .await
            .map_err(se)?
            + 1;
    }
    let n = perm_group_db::update_group_row(
        pool,
        id,
        &tenant,
        &vo.node_name,
        memo,
        &vo.parent_id,
        show_order,
        op_user_id,
    )
    .await
    .map_err(map_group_sqlx)?;
    if n == 0 {
        return Err(KnownWebError::bad_request("更新失败").into());
    }
    perm_group_db::get_group(pool, id, &tenant)
        .await
        .map_err(se)?
        .ok_or_else(|| KnownWebError::bad_request("更新失败").into())
}

pub async fn move_node(pool: &ConnectPool, op_user_id: &str, vo: NodeMoveBody) -> Result<(), WebError> {
    if vo.node_id == vo.parent_id || vo.node_id == vo.prev_id {
        return Err(KnownWebError::bad_request("参数错误").into());
    }
    let tenant = tenant_for_login_user(pool, op_user_id).await?;
    let target_parent = vo.parent_id.clone();
    let node = perm_group_db::get_group(pool, &vo.node_id, &tenant)
        .await
        .map_err(se)?
        .ok_or_else(|| KnownWebError::bad_request("节点不存在"))?;
    if node.tenant_id != tenant {
        return Err(KnownWebError::unauthorized("无权限").into());
    }
    if !vo.prev_id.is_empty() {
        let prev = perm_group_db::get_group(pool, &vo.prev_id, &tenant)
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
        update_parent_paths(pool, &tenant, &node, &target_parent).await?;
    }
    let target_idx = if vo.prev_id.is_empty() {
        0
    } else {
        let prev = perm_group_db::get_group(pool, &vo.prev_id, &tenant)
            .await
            .map_err(se)?
            .ok_or_else(|| KnownWebError::bad_request("前一个节点不存在"))?;
        prev.show_order + 1
    };
    perm_group_db::bump_show_order_from(pool, &tenant, &target_parent, target_idx)
        .await
        .map_err(se)?;
    perm_group_db::update_group_parent_show_only(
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

pub async fn delete(pool: &ConnectPool, op_user_id: &str, q: PermGroupDeleteQuery) -> Result<(), WebError> {
    let tenant = tenant_for_login_user(pool, op_user_id).await?;
    let id = q.id.as_str();
    let node = match perm_group_db::get_group(pool, id, &tenant).await.map_err(se)? {
        Some(n) => n,
        None => return Ok(()),
    };
    if node.tenant_id != tenant {
        return Err(KnownWebError::unauthorized("无权限").into());
    }
    let rows = perm_group_db::list_children(pool, &tenant, Some(&format!("{}%", node.id_path)), None)
        .await
        .map_err(se)?;
    let mut ids: HashSet<String> = rows.into_iter().map(|r| r.id).collect();
    ids.insert(id.to_string());
    let id_vec: Vec<String> = ids.into_iter().collect();
    if perm_group_db::perm_unit_exists_for_groups(pool, &tenant, &id_vec)
        .await
        .map_err(se)?
    {
        return Err(KnownWebError::bad_request("必须先删除分组及其子分组内的角色").into());
    }
    let ts = chrono::Utc::now().timestamp_millis();
    perm_group_db::soft_delete_groups(pool, &tenant, &id_vec, ts, op_user_id)
        .await
        .map_err(se)?;
    Ok(())
}
