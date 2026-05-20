//! 模块一：鉴权相关 SQL（sys_user / tenant / user_org / org_tree）

#![allow(dead_code)]

use anyhow::Context;
use chrono::{DateTime, Utc};
use sqlx::FromRow;
use summer_sqlx::sqlx;
use summer_sqlx::ConnectPool;

#[derive(Debug, Clone, FromRow)]
pub struct SysUserRow {
    pub id: String,
    pub phone: String,
    pub account: Option<String>,
    pub real_name: String,
    pub passwd: String,
    pub email: Option<String>,
    pub avatar: String,
    pub forbidden: i16,
    pub tenant_id: String,
    pub last_login: Option<DateTime<Utc>>,
}

pub use super::tenant_db::{
    get_tenant_brief as get_tenant, get_tenants_brief_by_ids as get_tenants_by_ids,
    TenantBrief as TenantRow,
};

#[derive(Debug, Clone, FromRow)]
pub struct UserOrgRow {
    pub user_id: String,
    pub org_id: String,
    pub main_job: i16,
    pub org_forbidden: i16,
    pub id_path: String,
}

pub async fn find_users_for_login(
    pool: &ConnectPool,
    account: Option<&str>,
    phone: Option<&str>,
    email: Option<&str>,
    tenant_id: Option<&str>,
) -> anyhow::Result<Vec<SysUserRow>> {
    let rows = sqlx::query_as::<_, SysUserRow>(
        r#"
        SELECT id, phone, account, real_name, passwd, email, avatar, forbidden, tenant_id, last_login
        FROM sys_user
        WHERE delete_time = 0
          AND ($4::text IS NULL OR tenant_id = $4)
          AND (
            ($1::text IS NOT NULL AND account = $1)
            OR ($2::text IS NOT NULL AND phone <> '' AND phone = $2)
            OR ($3::text IS NOT NULL AND email = $3)
          )
        "#,
    )
    .bind(account)
    .bind(phone)
    .bind(email)
    .bind(tenant_id)
    .fetch_all(pool)
    .await
    .context("find_users_for_login")?;
    Ok(rows)
}

/// 对齐 `UserOrgMapper.listUserOrgs`：有效组织（forbidden=0）
pub async fn list_user_orgs(
    pool: &ConnectPool,
    user_ids: &[String],
    only_main: bool,
) -> anyhow::Result<Vec<UserOrgRow>> {
    let rows = sqlx::query_as::<_, UserOrgRow>(
        r#"
        SELECT uo.user_id, uo.org_id, uo.main_job, o.forbidden AS org_forbidden, o.id_path
        FROM user_org uo
        INNER JOIN org_tree o ON uo.org_id = o.id
        WHERE uo.user_id = ANY($1)
          AND o.forbidden = 0
          AND o.delete_time = 0
          AND (NOT $2 OR uo.main_job = 1)
        "#,
    )
    .bind(user_ids)
    .bind(only_main)
    .fetch_all(pool)
    .await
    .context("list_user_orgs")?;
    Ok(rows)
}

pub async fn update_last_login(pool: &ConnectPool, user_id: &str) -> anyhow::Result<()> {
    sqlx::query(
        r#"
        UPDATE sys_user SET last_login = NOW(), update_time = NOW() WHERE id = $1
        "#,
    )
    .bind(user_id)
    .execute(pool)
    .await
    .context("update_last_login")?;
    Ok(())
}

pub async fn list_org_ids_for_user(
    pool: &ConnectPool,
    user_id: &str,
) -> anyhow::Result<Vec<String>> {
    sqlx::query_scalar::<_, String>(r#"SELECT DISTINCT org_id FROM user_org WHERE user_id = $1"#)
        .bind(user_id)
        .fetch_all(pool)
        .await
        .context("list_org_ids_for_user")
}
