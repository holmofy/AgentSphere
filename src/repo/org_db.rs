//! 模块三：`org_tree` 数据访问（对齐 `OrgTreeMapper.xml` / `OrgTreeService`）

use anyhow::Context;
use chrono::{DateTime, Utc};
use serde::Serialize;
use sqlx::FromRow;
use summer_sqlx::sqlx;
use summer_sqlx::ConnectPool;

use crate::constants::{dept_id, org_id};

#[derive(Debug, Clone, FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OrgTreeDto {
    pub id: String,
    pub node_name: String,
    pub short_name: String,
    pub memo: String,
    pub node_type: i16,
    pub exist_type: i16,
    pub node_category: i16,
    pub parent_id: String,
    pub id_path: String,
    pub show_order: i32,
    pub forbidden: i16,
    pub tenant_id: String,
    pub relate_id: Option<String>,
    pub delete_time: i64,
    pub create_time: DateTime<Utc>,
    pub update_time: DateTime<Utc>,
    pub create_user: String,
    pub update_user: String,
}

pub async fn get_org(
    pool: &ConnectPool,
    id: &str,
    tenant_id: &str,
) -> anyhow::Result<Option<OrgTreeDto>> {
    sqlx::query_as::<_, OrgTreeDto>(
        r#"
        SELECT id, node_name, short_name, memo, node_type, exist_type, node_category,
               parent_id, id_path, show_order, forbidden, tenant_id, relate_id, delete_time,
               create_time, update_time, create_user, update_user
        FROM org_tree
        WHERE id = $1 AND tenant_id = $2 AND delete_time = 0
        "#,
    )
    .bind(id)
    .bind(tenant_id)
    .fetch_optional(pool)
    .await
    .context("get_org")
}

pub async fn list_children(
    pool: &ConnectPool,
    tenant_id: &str,
    parent_id_path_prefix: &str,
    node_type: Option<i16>,
    node_category: Option<i16>,
    forbidden: Option<i16>,
    keyword: Option<&str>,
) -> anyhow::Result<Vec<OrgTreeDto>> {
    let kw = keyword.map(|k| format!("%{k}%"));
    sqlx::query_as::<_, OrgTreeDto>(
        r#"
        SELECT id, node_name, short_name, memo, node_type, exist_type, node_category,
               parent_id, id_path, show_order, forbidden, tenant_id, relate_id, delete_time,
               create_time, update_time, create_user, update_user
        FROM org_tree
        WHERE tenant_id = $1
          AND id_path LIKE $2
          AND delete_time = 0
          AND ($3::smallint IS NULL OR node_type = $3)
          AND ($4::smallint IS NULL OR node_category = $4)
          AND ($5::smallint IS NULL OR forbidden = $5)
          AND (
            $6::text IS NULL
            OR node_name ILIKE $6
            OR short_name ILIKE $6
          )
        "#,
    )
    .bind(tenant_id)
    .bind(format!("{parent_id_path_prefix}%"))
    .bind(node_type)
    .bind(node_category)
    .bind(forbidden)
    .bind(kw.as_deref())
    .fetch_all(pool)
    .await
    .context("list_children")
}

pub async fn select_by_ids(pool: &ConnectPool, ids: &[String]) -> anyhow::Result<Vec<OrgTreeDto>> {
    if ids.is_empty() {
        return Ok(vec![]);
    }
    sqlx::query_as::<_, OrgTreeDto>(
        r#"
        SELECT id, node_name, short_name, memo, node_type, exist_type, node_category,
               parent_id, id_path, show_order, forbidden, tenant_id, relate_id, delete_time,
               create_time, update_time, create_user, update_user
        FROM org_tree
        WHERE id = ANY($1) AND delete_time = 0
        "#,
    )
    .bind(ids)
    .fetch_all(pool)
    .await
    .context("select_by_ids")
}

pub async fn list_direct_children(
    pool: &ConnectPool,
    tenant_id: &str,
    parent_id: &str,
    node_type: Option<i16>,
    node_category: Option<i16>,
    forbidden: Option<i16>,
    keyword: Option<&str>,
) -> anyhow::Result<Vec<OrgTreeDto>> {
    let kw = keyword.map(|k| format!("%{k}%"));
    sqlx::query_as::<_, OrgTreeDto>(
        r#"
        SELECT id, node_name, short_name, memo, node_type, exist_type, node_category,
               parent_id, id_path, show_order, forbidden, tenant_id, relate_id, delete_time,
               create_time, update_time, create_user, update_user
        FROM org_tree
        WHERE tenant_id = $1 AND parent_id = $2 AND delete_time = 0
          AND ($3::smallint IS NULL OR node_type = $3)
          AND ($4::smallint IS NULL OR node_category = $4)
          AND ($5::smallint IS NULL OR forbidden = $5)
          AND (
            $6::text IS NULL
            OR node_name ILIKE $6
            OR short_name ILIKE $6
          )
        ORDER BY show_order ASC
        "#,
    )
    .bind(tenant_id)
    .bind(parent_id)
    .bind(node_type)
    .bind(node_category)
    .bind(forbidden)
    .bind(kw.as_deref())
    .fetch_all(pool)
    .await
    .context("list_direct_children")
}

pub async fn count_org_name_tenant(
    pool: &ConnectPool,
    tenant_id: &str,
    node_name: &str,
) -> anyhow::Result<i64> {
    let (c,): (i64,) = sqlx::query_as(
        r#"
        SELECT COUNT(*)::bigint FROM org_tree
        WHERE tenant_id = $1 AND delete_time = 0 AND node_type = 0 AND node_name = $2
        "#,
    )
    .bind(tenant_id)
    .bind(node_name)
    .fetch_one(pool)
    .await?;
    Ok(c)
}

pub async fn next_org_seq(pool: &ConnectPool, tenant_id: &str) -> anyhow::Result<i32> {
    let (c,): (i64,) = sqlx::query_as(
        r#"
        SELECT COUNT(*)::bigint FROM org_tree
        WHERE tenant_id = $1 AND delete_time = 0 AND node_type = 0
        "#,
    )
    .bind(tenant_id)
    .fetch_one(pool)
    .await?;
    Ok(c as i32)
}

pub async fn next_dept_seq(pool: &ConnectPool, tenant_id: &str) -> anyhow::Result<i32> {
    let (c,): (i64,) = sqlx::query_as(
        r#"
        SELECT COUNT(*)::bigint FROM org_tree
        WHERE tenant_id = $1 AND delete_time = 0 AND node_type = 1
        "#,
    )
    .bind(tenant_id)
    .fetch_one(pool)
    .await?;
    Ok(c as i32)
}

pub async fn get_child_max_show_order(
    pool: &ConnectPool,
    tenant_id: &str,
    parent_id: &str,
) -> anyhow::Result<i32> {
    let (m,): (Option<i32>,) = sqlx::query_as(
        r#"
        SELECT MAX(show_order) FROM org_tree
        WHERE tenant_id = $1 AND parent_id = $2 AND delete_time = 0
        "#,
    )
    .bind(tenant_id)
    .bind(parent_id)
    .fetch_one(pool)
    .await?;
    Ok(m.unwrap_or(0))
}

/// 对齐 `append`：show_order = max sibling + 1
pub async fn insert_org_append(
    pool: &ConnectPool,
    row: &OrgTreeInsert<'_>,
) -> anyhow::Result<()> {
    let show_order = get_child_max_show_order(pool, row.tenant_id, row.parent_id).await? + 1;
    sqlx::query(
        r#"
        INSERT INTO org_tree (
            id, node_name, short_name, memo, node_type, exist_type, node_category,
            parent_id, id_path, show_order, forbidden, tenant_id, relate_id, delete_time,
            create_user, update_user
        ) VALUES (
            $1, $2, $3, $4, $5, $6, $7, $8, $9, $10, 0, $11, NULL, 0, $12, $12
        )
        "#,
    )
    .bind(row.id)
    .bind(row.node_name)
    .bind(row.short_name)
    .bind(row.memo)
    .bind(row.node_type)
    .bind(row.exist_type)
    .bind(row.node_category)
    .bind(row.parent_id)
    .bind(row.id_path)
    .bind(show_order)
    .bind(row.tenant_id)
    .bind(row.op_user)
    .execute(pool)
    .await
    .context("insert_org_append")?;
    Ok(())
}

pub struct OrgTreeInsert<'a> {
    pub id: &'a str,
    pub node_name: &'a str,
    pub short_name: &'a str,
    pub memo: &'a str,
    pub node_type: i16,
    pub exist_type: i16,
    pub node_category: i16,
    pub parent_id: &'a str,
    pub id_path: &'a str,
    pub tenant_id: &'a str,
    pub op_user: &'a str,
}

pub fn new_org_node_id(tenant_id: &str, node_type: i16, seq: i32) -> String {
    if node_type == 1 {
        dept_id(tenant_id, seq)
    } else {
        org_id(tenant_id, seq)
    }
}

pub async fn update_org_row(
    pool: &ConnectPool,
    id: &str,
    tenant_id: &str,
    node_name: &str,
    short_name: &str,
    memo: &str,
    parent_id: &str,
    node_category: i16,
    exist_type: i16,
    show_order: i32,
    op_user: &str,
) -> anyhow::Result<()> {
    sqlx::query(
        r#"
        UPDATE org_tree SET
            node_name = $3, short_name = $4, memo = $5, parent_id = $6,
            node_category = $7, exist_type = $8, show_order = $9,
            update_user = $10, update_time = NOW()
        WHERE id = $1 AND tenant_id = $2 AND delete_time = 0
        "#,
    )
    .bind(id)
    .bind(tenant_id)
    .bind(node_name)
    .bind(short_name)
    .bind(memo)
    .bind(parent_id)
    .bind(node_category)
    .bind(exist_type)
    .bind(show_order)
    .bind(op_user)
    .execute(pool)
    .await
    .context("update_org_row")?;
    Ok(())
}

/// 仅更新父节点与排序（对齐 `move` 末尾 `updateById` 部分字段）
pub async fn update_org_parent_show_only(
    pool: &ConnectPool,
    node_id: &str,
    tenant_id: &str,
    parent_id: &str,
    show_order: i32,
    op_user: &str,
) -> anyhow::Result<()> {
    sqlx::query(
        r#"
        UPDATE org_tree SET
            parent_id = $3, show_order = $4,
            update_user = $5, update_time = NOW()
        WHERE id = $1 AND tenant_id = $2 AND delete_time = 0
        "#,
    )
    .bind(node_id)
    .bind(tenant_id)
    .bind(parent_id)
    .bind(show_order)
    .bind(op_user)
    .execute(pool)
    .await
    .context("update_org_parent_show_only")?;
    Ok(())
}

pub async fn update_id_path_prefix(
    pool: &ConnectPool,
    tenant_id: &str,
    old_path: &str,
    new_path: &str,
) -> anyhow::Result<u64> {
    let res = sqlx::query(
        r#"
        UPDATE org_tree SET id_path = REPLACE(id_path, $2, $3), update_time = NOW()
        WHERE tenant_id = $1 AND id_path LIKE $4 AND delete_time = 0
        "#,
    )
    .bind(tenant_id)
    .bind(old_path)
    .bind(new_path)
    .bind(format!("{old_path}%"))
    .execute(pool)
    .await?;
    Ok(res.rows_affected())
}

pub async fn bump_show_order_from(
    pool: &ConnectPool,
    tenant_id: &str,
    parent_id: &str,
    from_order: i32,
) -> anyhow::Result<()> {
    sqlx::query(
        r#"
        UPDATE org_tree SET show_order = show_order + 1, update_time = NOW()
        WHERE tenant_id = $1 AND parent_id = $2 AND show_order >= $3 AND delete_time = 0
        "#,
    )
    .bind(tenant_id)
    .bind(parent_id)
    .bind(from_order)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn set_forbidden_subtree(
    pool: &ConnectPool,
    tenant_id: &str,
    id_path_prefix: &str,
    forbidden: i16,
) -> anyhow::Result<()> {
    sqlx::query(
        r#"
        UPDATE org_tree SET forbidden = $3, update_time = NOW()
        WHERE tenant_id = $1 AND id_path LIKE $2 AND delete_time = 0
        "#,
    )
    .bind(tenant_id)
    .bind(format!("{id_path_prefix}%"))
    .bind(forbidden)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn soft_delete_orgs(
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
        UPDATE org_tree SET delete_time = $3, update_user = $4, update_time = NOW()
        WHERE tenant_id = $1 AND id = ANY($2) AND delete_time = 0
        "#,
    )
    .bind(tenant_id)
    .bind(ids)
    .bind(delete_time)
    .bind(op_user)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn user_org_exists_for_nodes(pool: &ConnectPool, tenant_id: &str, node_ids: &[String]) -> anyhow::Result<bool> {
    if node_ids.is_empty() {
        return Ok(false);
    }
    let (c,): (i64,) = sqlx::query_as(
        r#"
        SELECT COUNT(*)::bigint FROM user_org
        WHERE tenant_id = $1 AND node_id = ANY($2)
        "#,
    )
    .bind(tenant_id)
    .bind(node_ids)
    .fetch_one(pool)
    .await?;
    Ok(c > 0)
}

pub async fn sibling_name_clash(
    pool: &ConnectPool,
    tenant_id: &str,
    parent_id: &str,
    node_name: &str,
    short_name: &str,
    exclude_id: Option<&str>,
) -> anyhow::Result<bool> {
    let (c,): (i64,) = sqlx::query_as(
        r#"
        SELECT COUNT(*)::bigint FROM org_tree
        WHERE tenant_id = $1 AND parent_id = $2 AND delete_time = 0
          AND ($5::text IS NULL OR id <> $5)
          AND (node_name = $3 OR short_name = $4)
        "#,
    )
    .bind(tenant_id)
    .bind(parent_id)
    .bind(node_name)
    .bind(short_name)
    .bind(exclude_id)
    .fetch_one(pool)
    .await?;
    Ok(c > 0)
}
