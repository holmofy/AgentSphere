//! 权限单元分组（对齐 `PermUnitGroupMapper.xml` / `PermUnitGroupService`）

use anyhow::Context;
use chrono::{DateTime, Utc};
use serde::Serialize;
use sqlx::FromRow;
use summer_sqlx::sqlx;
use summer_sqlx::ConnectPool;

#[derive(Debug, Clone, FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PermUnitGroupRow {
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
}

#[derive(Debug, Clone, FromRow)]
pub struct GroupIdPathRow {
    pub id_path: String,
}

/// 供 `perm_unit` 校验 `belong_to` 是否存在
pub async fn get_group_id_path(
    pool: &ConnectPool,
    id: &str,
    tenant_id: &str,
) -> anyhow::Result<Option<GroupIdPathRow>> {
    sqlx::query_as::<_, GroupIdPathRow>(
        r#"
        SELECT id_path
        FROM perm_unit_group
        WHERE id = $1 AND tenant_id = $2 AND delete_time = 0
        "#,
    )
    .bind(id)
    .bind(tenant_id)
    .fetch_optional(pool)
    .await
    .context("get_group_id_path")
}

pub async fn get_group(
    pool: &ConnectPool,
    id: &str,
    tenant_id: &str,
) -> anyhow::Result<Option<PermUnitGroupRow>> {
    sqlx::query_as::<_, PermUnitGroupRow>(
        r#"
        SELECT id, node_name, memo, parent_id, id_path, show_order, tenant_id,
               create_user, update_user, create_time, update_time, delete_time
        FROM perm_unit_group
        WHERE id = $1 AND tenant_id = $2 AND delete_time = 0
        "#,
    )
    .bind(id)
    .bind(tenant_id)
    .fetch_optional(pool)
    .await
    .context("get_group")
}

pub async fn count_groups_tenant(pool: &ConnectPool, tenant_id: &str) -> anyhow::Result<i64> {
    let (c,): (i64,) = sqlx::query_as(
        r#"
        SELECT COUNT(*)::bigint FROM perm_unit_group
        WHERE tenant_id = $1 AND delete_time = 0
        "#,
    )
    .bind(tenant_id)
    .fetch_one(pool)
    .await?;
    Ok(c)
}

pub async fn insert_group_append(
    pool: &ConnectPool,
    id: &str,
    node_name: &str,
    memo: &str,
    parent_id: &str,
    id_path: &str,
    tenant_id: &str,
    op_user: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        INSERT INTO perm_unit_group (
            id, node_name, memo, parent_id, id_path, tenant_id,
            create_user, update_user, show_order, delete_time
        )
        SELECT $1, $2, $3, $4, $5, $6, $7, $7,
            (SELECT COALESCE(MAX(show_order), 0) + 1
             FROM perm_unit_group
             WHERE parent_id = $4 AND tenant_id = $6 AND delete_time = 0),
            0
        "#,
    )
    .bind(id)
    .bind(node_name)
    .bind(memo)
    .bind(parent_id)
    .bind(id_path)
    .bind(tenant_id)
    .bind(op_user)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn update_group_row(
    pool: &ConnectPool,
    id: &str,
    tenant_id: &str,
    node_name: &str,
    memo: &str,
    parent_id: &str,
    show_order: i32,
    op_user: &str,
) -> Result<u64, sqlx::Error> {
    let r = sqlx::query(
        r#"
        UPDATE perm_unit_group SET
            node_name = $3, memo = $4, parent_id = $5, show_order = $6,
            update_user = $7, update_time = NOW()
        WHERE id = $1 AND tenant_id = $2 AND delete_time = 0
        "#,
    )
    .bind(id)
    .bind(tenant_id)
    .bind(node_name)
    .bind(memo)
    .bind(parent_id)
    .bind(show_order)
    .bind(op_user)
    .execute(pool)
    .await?;
    Ok(r.rows_affected())
}

pub async fn update_id_path_prefix(
    pool: &ConnectPool,
    tenant_id: &str,
    old_path: &str,
    new_path: &str,
) -> anyhow::Result<()> {
    sqlx::query(
        r#"
        UPDATE perm_unit_group SET id_path = REPLACE(id_path, $2, $3), update_time = NOW()
        WHERE tenant_id = $1 AND id_path LIKE $4 AND delete_time = 0
        "#,
    )
    .bind(tenant_id)
    .bind(old_path)
    .bind(new_path)
    .bind(format!("{old_path}%"))
    .execute(pool)
    .await
    .context("perm_group_update_id_path_prefix")?;
    Ok(())
}

pub async fn bump_show_order_from(
    pool: &ConnectPool,
    tenant_id: &str,
    parent_id: &str,
    from_order: i32,
) -> anyhow::Result<()> {
    sqlx::query(
        r#"
        UPDATE perm_unit_group SET show_order = show_order + 1, update_time = NOW()
        WHERE tenant_id = $1 AND parent_id = $2 AND show_order >= $3 AND delete_time = 0
        "#,
    )
    .bind(tenant_id)
    .bind(parent_id)
    .bind(from_order)
    .execute(pool)
    .await
    .context("perm_group_bump_show_order")?;
    Ok(())
}

pub async fn get_child_max_show_order(
    pool: &ConnectPool,
    tenant_id: &str,
    parent_id: &str,
) -> anyhow::Result<i32> {
    let (m,): (Option<i32>,) = sqlx::query_as(
        r#"
        SELECT MAX(show_order) FROM perm_unit_group
        WHERE tenant_id = $1 AND parent_id = $2 AND delete_time = 0
        "#,
    )
    .bind(tenant_id)
    .bind(parent_id)
    .fetch_one(pool)
    .await
    .context("perm_group_max_show_order")?;
    Ok(m.unwrap_or(0))
}

pub async fn update_group_parent_show_only(
    pool: &ConnectPool,
    id: &str,
    tenant_id: &str,
    parent_id: &str,
    show_order: i32,
    op_user: &str,
) -> anyhow::Result<()> {
    sqlx::query(
        r#"
        UPDATE perm_unit_group SET
            parent_id = $3, show_order = $4,
            update_user = $5, update_time = NOW()
        WHERE id = $1 AND tenant_id = $2 AND delete_time = 0
        "#,
    )
    .bind(id)
    .bind(tenant_id)
    .bind(parent_id)
    .bind(show_order)
    .bind(op_user)
    .execute(pool)
    .await
    .context("perm_group_parent_show_only")?;
    Ok(())
}

pub async fn list_children(
    pool: &ConnectPool,
    tenant_id: &str,
    id_path_like: Option<&str>,
    keyword: Option<&str>,
) -> anyhow::Result<Vec<PermUnitGroupRow>> {
    let kw = keyword.map(|k| format!("%{k}%"));
    sqlx::query_as::<_, PermUnitGroupRow>(
        r#"
        SELECT id, node_name, memo, parent_id, id_path, show_order, tenant_id,
               create_user, update_user, create_time, update_time, delete_time
        FROM perm_unit_group
        WHERE tenant_id = $1 AND delete_time = 0
          AND ($2::text IS NULL OR id_path LIKE $2)
          AND ($3::text IS NULL OR node_name ILIKE $3)
        "#,
    )
    .bind(tenant_id)
    .bind(id_path_like)
    .bind(kw.as_deref())
    .fetch_all(pool)
    .await
    .context("perm_group_list_children")
}

pub async fn select_groups_by_ids(
    pool: &ConnectPool,
    tenant_id: &str,
    ids: &[String],
) -> anyhow::Result<Vec<PermUnitGroupRow>> {
    if ids.is_empty() {
        return Ok(vec![]);
    }
    sqlx::query_as::<_, PermUnitGroupRow>(
        r#"
        SELECT id, node_name, memo, parent_id, id_path, show_order, tenant_id,
               create_user, update_user, create_time, update_time, delete_time
        FROM perm_unit_group
        WHERE tenant_id = $1 AND delete_time = 0 AND id = ANY($2)
        "#,
    )
    .bind(tenant_id)
    .bind(ids)
    .fetch_all(pool)
    .await
    .context("perm_group_select_by_ids")
}

pub async fn list_direct_children(
    pool: &ConnectPool,
    tenant_id: &str,
    parent_id: &str,
    keyword: Option<&str>,
) -> anyhow::Result<Vec<PermUnitGroupRow>> {
    let kw = keyword.map(|k| format!("%{k}%"));
    sqlx::query_as::<_, PermUnitGroupRow>(
        r#"
        SELECT id, node_name, memo, parent_id, id_path, show_order, tenant_id,
               create_user, update_user, create_time, update_time, delete_time
        FROM perm_unit_group
        WHERE tenant_id = $1 AND parent_id = $2 AND delete_time = 0
          AND ($3::text IS NULL OR node_name ILIKE $3)
        ORDER BY show_order ASC
        "#,
    )
    .bind(tenant_id)
    .bind(parent_id)
    .bind(kw.as_deref())
    .fetch_all(pool)
    .await
    .context("perm_group_list_direct_children")
}

pub async fn perm_unit_exists_for_groups(
    pool: &ConnectPool,
    tenant_id: &str,
    group_ids: &[String],
) -> anyhow::Result<bool> {
    if group_ids.is_empty() {
        return Ok(false);
    }
    let (ex,): (bool,) = sqlx::query_as(
        r#"
        SELECT EXISTS (
            SELECT 1 FROM perm_unit
            WHERE tenant_id = $1 AND delete_time = 0 AND belong_to = ANY($2)
        )
        "#,
    )
    .bind(tenant_id)
    .bind(group_ids)
    .fetch_one(pool)
    .await
    .context("perm_unit_exists_for_groups")?;
    Ok(ex)
}

pub async fn soft_delete_groups(
    pool: &ConnectPool,
    tenant_id: &str,
    ids: &[String],
    delete_time: i64,
    op_user: &str,
) -> anyhow::Result<()> {
    if ids.is_empty() {
        return Ok(());
    }
    sqlx::query(
        r#"
        UPDATE perm_unit_group SET delete_time = $3, update_user = $4, update_time = NOW()
        WHERE tenant_id = $1 AND id = ANY($2) AND delete_time = 0
        "#,
    )
    .bind(tenant_id)
    .bind(ids)
    .bind(delete_time)
    .bind(op_user)
    .execute(pool)
    .await
    .context("perm_group_soft_delete")?;
    Ok(())
}
