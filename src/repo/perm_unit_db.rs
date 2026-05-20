//! 权限单元管理（对齐 `PermUnitMapper.xml` / `PermUnitService` / `PermUnitResourceMapper.selectUnitApp`）

use anyhow::Context;
use chrono::{DateTime, Utc};
use serde::Serialize;
use sqlx::FromRow;
use summer_sqlx::sqlx;
use summer_sqlx::ConnectPool;

use crate::constants::ID_PATH_SPLITTER;

#[derive(Debug, Clone, FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PermUnitRow {
    pub id: String,
    pub name_cn: String,
    pub policy_model: i16,
    pub belong_to: String,
    pub memo: String,
    pub forbidden: i16,
    pub tenant_id: String,
    pub create_user: String,
    pub update_user: String,
    pub create_time: DateTime<Utc>,
    pub update_time: DateTime<Utc>,
    pub delete_time: i64,
}

#[derive(Debug, Clone, FromRow)]
pub struct PermUnitListRow {
    pub id: String,
    pub name_cn: String,
    pub policy_model: i16,
    pub belong_to: String,
    pub memo: String,
    pub forbidden: i16,
    pub tenant_id: String,
    pub create_user: String,
    pub update_user: String,
    pub create_time: DateTime<Utc>,
    pub update_time: DateTime<Utc>,
    pub group_name: String,
}

#[derive(Debug, Clone, FromRow)]
pub struct UnitAppNameRow {
    pub unit_id: String,
    pub app_name: String,
}

pub async fn count_perm_units_tenant(pool: &ConnectPool, tenant_id: &str) -> anyhow::Result<i64> {
    let (c,): (i64,) = sqlx::query_as(
        r#"
        SELECT COUNT(*)::bigint FROM perm_unit
        WHERE tenant_id = $1 AND delete_time = 0
        "#,
    )
    .bind(tenant_id)
    .fetch_one(pool)
    .await?;
    Ok(c)
}

pub async fn get_perm_unit(
    pool: &ConnectPool,
    id: &str,
    tenant_id: &str,
) -> anyhow::Result<Option<PermUnitRow>> {
    sqlx::query_as::<_, PermUnitRow>(
        r#"
        SELECT id, name_cn, policy_model, belong_to, memo, forbidden, tenant_id,
               create_user, update_user, create_time, update_time, delete_time
        FROM perm_unit
        WHERE id = $1 AND tenant_id = $2 AND delete_time = 0
        "#,
    )
    .bind(id)
    .bind(tenant_id)
    .fetch_optional(pool)
    .await
    .context("get_perm_unit")
}

pub async fn insert_perm_unit(
    pool: &ConnectPool,
    id: &str,
    tenant_id: &str,
    name_cn: &str,
    policy_model: i16,
    belong_to: &str,
    memo: &str,
    op_user: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        INSERT INTO perm_unit (
            id, tenant_id, name_cn, policy_model, belong_to, memo, forbidden,
            delete_time, create_user, update_user
        ) VALUES ($1, $2, $3, $4, $5, $6, 0, 0, $7, $7)
        "#,
    )
    .bind(id)
    .bind(tenant_id)
    .bind(name_cn)
    .bind(policy_model)
    .bind(belong_to)
    .bind(memo)
    .bind(op_user)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn update_perm_unit(
    pool: &ConnectPool,
    id: &str,
    tenant_id: &str,
    name_cn: &str,
    memo: &str,
    belong_to: &str,
    op_user: &str,
) -> Result<u64, sqlx::Error> {
    let r = sqlx::query(
        r#"
        UPDATE perm_unit SET
            name_cn = $3, memo = $4, belong_to = $5,
            update_user = $6, update_time = NOW()
        WHERE id = $1 AND tenant_id = $2 AND delete_time = 0
        "#,
    )
    .bind(id)
    .bind(tenant_id)
    .bind(name_cn)
    .bind(memo)
    .bind(belong_to)
    .bind(op_user)
    .execute(pool)
    .await?;
    Ok(r.rows_affected())
}

pub async fn set_perm_unit_forbidden(
    pool: &ConnectPool,
    id: &str,
    tenant_id: &str,
    forbidden: i16,
    op_user: &str,
) -> anyhow::Result<u64> {
    let r = sqlx::query(
        r#"
        UPDATE perm_unit SET forbidden = $3, update_user = $4, update_time = NOW()
        WHERE id = $1 AND tenant_id = $2 AND delete_time = 0
        "#,
    )
    .bind(id)
    .bind(tenant_id)
    .bind(forbidden)
    .bind(op_user)
    .execute(pool)
    .await
    .context("set_perm_unit_forbidden")?;
    Ok(r.rows_affected())
}

pub async fn cascade_forbid_perm_unit_users(
    pool: &ConnectPool,
    unit_id: &str,
    forbidden: i16,
) -> anyhow::Result<()> {
    sqlx::query(
        r#"
        UPDATE perm_unit_user SET forbidden = $2, update_time = NOW()
        WHERE unit_id = $1
        "#,
    )
    .bind(unit_id)
    .bind(forbidden)
    .execute(pool)
    .await
    .context("cascade_forbid_perm_unit_users")?;
    Ok(())
}

pub struct PermUnitListFilter<'a> {
    pub tenant_id: &'a str,
    pub name_pat: Option<String>,
    pub belong_to: Option<&'a str>,
    pub group_id_path_like: Option<String>,
    pub forbidden: Option<i16>,
    pub offset: i64,
    pub limit: i64,
}

pub async fn count_perm_unit_list(
    pool: &ConnectPool,
    f: &PermUnitListFilter<'_>,
) -> anyhow::Result<i64> {
    let (c,): (i64,) = sqlx::query_as(
        r#"
        SELECT COUNT(*)::bigint
        FROM perm_unit pu
        INNER JOIN perm_unit_group pug ON pu.belong_to = pug.id
        WHERE pug.delete_time = 0
          AND pu.delete_time = 0
          AND pug.tenant_id = $1
          AND ($2::text IS NULL OR pu.name_cn ILIKE $2)
          AND ($3::text IS NULL OR pu.belong_to = $3)
          AND ($4::text IS NULL OR pug.id_path LIKE $4)
          AND ($5::smallint IS NULL OR pu.forbidden = $5)
        "#,
    )
    .bind(f.tenant_id)
    .bind(f.name_pat.as_deref())
    .bind(f.belong_to)
    .bind(f.group_id_path_like.as_deref())
    .bind(f.forbidden)
    .fetch_one(pool)
    .await
    .context("count_perm_unit_list")?;
    Ok(c)
}

pub async fn list_perm_unit_page(
    pool: &ConnectPool,
    f: &PermUnitListFilter<'_>,
) -> anyhow::Result<Vec<PermUnitListRow>> {
    sqlx::query_as::<_, PermUnitListRow>(
        r#"
        SELECT pu.id, pu.name_cn, pu.policy_model, pu.belong_to, pu.memo, pu.forbidden,
               pu.tenant_id, pu.create_user, pu.update_user, pu.create_time, pu.update_time,
               pug.node_name AS group_name
        FROM perm_unit pu
        INNER JOIN perm_unit_group pug ON pu.belong_to = pug.id
        WHERE pug.delete_time = 0
          AND pu.delete_time = 0
          AND pug.tenant_id = $1
          AND ($2::text IS NULL OR pu.name_cn ILIKE $2)
          AND ($3::text IS NULL OR pu.belong_to = $3)
          AND ($4::text IS NULL OR pug.id_path LIKE $4)
          AND ($5::smallint IS NULL OR pu.forbidden = $5)
        ORDER BY pu.id ASC
        LIMIT $6 OFFSET $7
        "#,
    )
    .bind(f.tenant_id)
    .bind(f.name_pat.as_deref())
    .bind(f.belong_to)
    .bind(f.group_id_path_like.as_deref())
    .bind(f.forbidden)
    .bind(f.limit)
    .bind(f.offset)
    .fetch_all(pool)
    .await
    .context("list_perm_unit_page")
}

pub async fn select_unit_app_names(
    pool: &ConnectPool,
    unit_ids: &[String],
) -> anyhow::Result<Vec<UnitAppNameRow>> {
    if unit_ids.is_empty() {
        return Ok(vec![]);
    }
    sqlx::query_as::<_, UnitAppNameRow>(
        r#"
        SELECT DISTINCT pur.unit_id, app.name_cn AS app_name
        FROM perm_unit_resource pur
        INNER JOIN app ON pur.app_id = app.id
        WHERE pur.unit_id = ANY($1) AND app.delete_time = 0
        "#,
    )
    .bind(unit_ids)
    .fetch_all(pool)
    .await
    .context("select_unit_app_names")
}

pub async fn list_perm_units_for_delete(
    pool: &ConnectPool,
    tenant_id: &str,
    ids: &[String],
) -> anyhow::Result<Vec<PermUnitRow>> {
    if ids.is_empty() {
        return Ok(vec![]);
    }
    sqlx::query_as::<_, PermUnitRow>(
        r#"
        SELECT id, name_cn, policy_model, belong_to, memo, forbidden, tenant_id,
               create_user, update_user, create_time, update_time, delete_time
        FROM perm_unit
        WHERE tenant_id = $1 AND delete_time = 0 AND id = ANY($2)
        "#,
    )
    .bind(tenant_id)
    .bind(ids)
    .fetch_all(pool)
    .await
    .context("list_perm_units_for_delete")
}

pub async fn delete_perm_unit_users_by_units(
    pool: &ConnectPool,
    unit_ids: &[String],
) -> anyhow::Result<()> {
    if unit_ids.is_empty() {
        return Ok(());
    }
    sqlx::query(r#"DELETE FROM perm_unit_user WHERE unit_id = ANY($1)"#)
        .bind(unit_ids)
        .execute(pool)
        .await
        .context("delete_perm_unit_users_by_units")?;
    Ok(())
}

pub async fn delete_perm_unit_resources_by_units(
    pool: &ConnectPool,
    unit_ids: &[String],
) -> anyhow::Result<()> {
    if unit_ids.is_empty() {
        return Ok(());
    }
    sqlx::query(r#"DELETE FROM perm_unit_resource WHERE unit_id = ANY($1)"#)
        .bind(unit_ids)
        .execute(pool)
        .await
        .context("delete_perm_unit_resources_by_units")?;
    Ok(())
}

pub async fn soft_delete_perm_units(
    pool: &ConnectPool,
    tenant_id: &str,
    unit_ids: &[String],
    delete_time: i64,
    op_user: &str,
) -> anyhow::Result<()> {
    if unit_ids.is_empty() {
        return Ok(());
    }
    sqlx::query(
        r#"
        UPDATE perm_unit SET delete_time = $3, update_user = $4, update_time = NOW()
        WHERE tenant_id = $1 AND id = ANY($2) AND delete_time = 0
        "#,
    )
    .bind(tenant_id)
    .bind(unit_ids)
    .bind(delete_time)
    .bind(op_user)
    .execute(pool)
    .await
    .context("soft_delete_perm_units")?;
    Ok(())
}

/// `level=1` 仅下级；`level=2` 本级及下级（默认）
pub fn group_path_pattern_for_level(group_id_path: &str, level: i32) -> String {
    if level == 1 {
        format!("{}{}{}", group_id_path, ID_PATH_SPLITTER, "%")
    } else {
        format!("{group_id_path}%")
    }
}
