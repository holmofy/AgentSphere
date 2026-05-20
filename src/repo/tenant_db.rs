//! 模块二：租户表访问 + 创建租户时的组织/用户引导数据

use anyhow::Context;
use bcrypt::{hash, DEFAULT_COST};
use chrono::{DateTime, Utc};
use serde::Serialize;
use sqlx::{FromRow, Postgres, Transaction};
use summer_sqlx::ConnectPool;
use ulid::Ulid;

use crate::constants::{org_id, ID_PATH_SPLITTER};
use crate::tenant_id::convert_to_title;

/// 登录多租户列表等场景：字段与 Java `Tenant` 核心展示一致
#[derive(Debug, Clone, FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TenantBrief {
    pub id: String,
    pub name_cn: String,
    pub short_name: String,
    pub logo: String,
    pub memo: String,
    pub forbidden: i16,
    pub admin_id: String,
}

/// 完整租户实体（列表/详情）
#[derive(Debug, Clone, FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TenantDto {
    pub id: String,
    pub name_cn: String,
    pub short_name: String,
    pub logo: String,
    pub memo: String,
    pub forbidden: i16,
    pub contact_user: String,
    pub contact_phone: String,
    pub admin_id: String,
    pub create_time: DateTime<Utc>,
    pub update_time: DateTime<Utc>,
    pub create_user: String,
    pub update_user: String,
}

pub async fn get_tenant_brief(pool: &ConnectPool, id: &str) -> anyhow::Result<Option<TenantBrief>> {
    sqlx::query_as::<_, TenantBrief>(
        r#"
        SELECT id, name_cn, short_name, logo, memo, forbidden, admin_id
        FROM tenant
        WHERE id = $1 AND delete_time = 0
        "#,
    )
    .bind(id)
    .fetch_optional(pool)
    .await
    .context("get_tenant_brief")
}

pub async fn get_tenants_brief_by_ids(
    pool: &ConnectPool,
    ids: &[String],
) -> anyhow::Result<Vec<TenantBrief>> {
    if ids.is_empty() {
        return Ok(vec![]);
    }
    sqlx::query_as::<_, TenantBrief>(
        r#"
        SELECT id, name_cn, short_name, logo, memo, forbidden, admin_id
        FROM tenant
        WHERE delete_time = 0 AND id = ANY($1)
        "#,
    )
    .bind(ids)
    .fetch_all(pool)
    .await
    .context("get_tenants_brief_by_ids")
}

pub async fn count_active_tenants(tx: &mut Transaction<'_, Postgres>) -> anyhow::Result<i64> {
    let (c,): (i64,) = sqlx::query_as(r#"SELECT COUNT(*)::bigint FROM tenant WHERE delete_time = 0"#)
        .fetch_one(&mut **tx)
        .await
        .context("count_active_tenants")?;
    Ok(c)
}

pub async fn exists_name_cn_alive(
    tx: &mut Transaction<'_, Postgres>,
    name_cn: &str,
) -> anyhow::Result<bool> {
    let (c,): (i64,) = sqlx::query_as(
        r#"SELECT COUNT(*)::bigint FROM tenant WHERE delete_time = 0 AND name_cn = $1"#,
    )
    .bind(name_cn)
    .fetch_one(&mut **tx)
    .await
    .context("exists_name_cn_alive")?;
    Ok(c > 0)
}

pub async fn get_tenant_dto(pool: &ConnectPool, id: &str) -> anyhow::Result<Option<TenantDto>> {
    sqlx::query_as::<_, TenantDto>(
        r#"
        SELECT id, name_cn, short_name, logo, memo, forbidden, contact_user, contact_phone,
               admin_id, create_time, update_time, create_user, update_user
        FROM tenant
        WHERE id = $1 AND delete_time = 0
        "#,
    )
    .bind(id)
    .fetch_optional(pool)
    .await
    .context("get_tenant_dto")
}

pub struct TenantListFilter<'a> {
    pub keyword: Option<&'a str>,
    pub forbidden: Option<i16>,
    pub offset: i64,
    pub limit: i64,
}

pub async fn count_tenants_filtered(
    pool: &ConnectPool,
    f: &TenantListFilter<'_>,
) -> anyhow::Result<i64> {
    let kw = f.keyword.map(|k| format!("%{k}%"));
    let (c,): (i64,) = sqlx::query_as(
        r#"
        SELECT COUNT(*)::bigint FROM tenant
        WHERE delete_time = 0
          AND ($1::smallint IS NULL OR forbidden = $1)
          AND (
            $2::text IS NULL
            OR name_cn ILIKE $2
            OR id ILIKE $2
          )
        "#,
    )
    .bind(f.forbidden)
    .bind(kw.as_deref())
    .fetch_one(pool)
    .await
    .context("count_tenants_filtered")?;
    Ok(c)
}

pub async fn list_tenants_filtered(
    pool: &ConnectPool,
    f: &TenantListFilter<'_>,
) -> anyhow::Result<Vec<TenantDto>> {
    let kw = f.keyword.map(|k| format!("%{k}%"));
    sqlx::query_as::<_, TenantDto>(
        r#"
        SELECT id, name_cn, short_name, logo, memo, forbidden, contact_user, contact_phone,
               admin_id, create_time, update_time, create_user, update_user
        FROM tenant
        WHERE delete_time = 0
          AND ($3::smallint IS NULL OR forbidden = $3)
          AND (
            $4::text IS NULL
            OR name_cn ILIKE $4
            OR id ILIKE $4
          )
        ORDER BY id
        LIMIT $1 OFFSET $2
        "#,
    )
    .bind(f.limit)
    .bind(f.offset)
    .bind(f.forbidden)
    .bind(kw.as_deref())
    .fetch_all(pool)
    .await
    .context("list_tenants_filtered")
}

pub async fn update_tenant_fields(
    pool: &ConnectPool,
    id: &str,
    name_cn: &str,
    short_name: &str,
    logo: &str,
    memo: &str,
    contact_user: &str,
    contact_phone: &str,
    op_user: &str,
) -> anyhow::Result<()> {
    sqlx::query(
        r#"
        UPDATE tenant SET
            name_cn = $2, short_name = $3, logo = $4, memo = $5,
            contact_user = $6, contact_phone = $7,
            update_user = $8, update_time = NOW()
        WHERE id = $1 AND delete_time = 0
        "#,
    )
    .bind(id)
    .bind(name_cn)
    .bind(short_name)
    .bind(logo)
    .bind(memo)
    .bind(contact_user)
    .bind(contact_phone)
    .bind(op_user)
    .execute(pool)
    .await
    .context("update_tenant_fields")?;
    Ok(())
}

pub async fn set_tenant_forbidden(
    pool: &ConnectPool,
    tenant_id: &str,
    forbidden: i16,
    op_user: &str,
) -> anyhow::Result<()> {
    sqlx::query(
        r#"
        UPDATE tenant SET forbidden = $2, update_user = $3, update_time = NOW()
        WHERE id = $1 AND delete_time = 0
        "#,
    )
    .bind(tenant_id)
    .bind(forbidden)
    .bind(op_user)
    .execute(pool)
    .await
    .context("set_tenant_forbidden")?;
    Ok(())
}

pub async fn tenant_app_exists(pool: &ConnectPool, tenant_id: &str) -> anyhow::Result<bool> {
    let (c,): (i64,) = sqlx::query_as(
        r#"SELECT COUNT(*)::bigint FROM tenant_app WHERE tenant_id = $1 AND delete_time = 0"#,
    )
    .bind(tenant_id)
    .fetch_one(pool)
    .await
    .context("tenant_app_exists")?;
    Ok(c > 0)
}

pub async fn switch_tenant_app_forbidden(
    pool: &ConnectPool,
    tenant_id: &str,
    status: i16,
    op_user: &str,
) -> anyhow::Result<()> {
    sqlx::query(
        r#"
        UPDATE tenant_app SET forbidden = $2, update_user = $3, update_time = NOW()
        WHERE tenant_id = $1 AND delete_time = 0
        "#,
    )
    .bind(tenant_id)
    .bind(status)
    .bind(op_user)
    .execute(pool)
    .await
    .context("switch_tenant_app_forbidden")?;
    Ok(())
}

pub async fn count_user_org_tenant(pool: &ConnectPool, tenant_id: &str) -> anyhow::Result<i64> {
    let (c,): (i64,) = sqlx::query_as(
        r#"SELECT COUNT(*)::bigint FROM user_org WHERE tenant_id = $1"#,
    )
    .bind(tenant_id)
    .fetch_one(pool)
    .await
    .context("count_user_org_tenant")?;
    Ok(c)
}

pub async fn count_org_tree_tenant(pool: &ConnectPool, tenant_id: &str) -> anyhow::Result<i64> {
    let (c,): (i64,) = sqlx::query_as(
        r#"SELECT COUNT(*)::bigint FROM org_tree WHERE tenant_id = $1 AND delete_time = 0"#,
    )
    .bind(tenant_id)
    .fetch_one(pool)
    .await
    .context("count_org_tree_tenant")?;
    Ok(c)
}

/// 创建租户 + 虚拟根组织 + 名称根组织 + 默认管理员（密码为手机号 bcrypt，对齐 Java）
pub async fn create_tenant_with_bootstrap(
    pool: &ConnectPool,
    op_user_id: &str,
    name_cn: &str,
    short_name: &str,
    logo: &str,
    memo: &str,
    contact_user: &str,
    contact_phone: &str,
) -> anyhow::Result<TenantDto> {
    let mut tx = pool.begin().await.context("begin tx")?;

    if exists_name_cn_alive(&mut tx, name_cn).await? {
        anyhow::bail!("租户名称已存在");
    }

    let cnt = count_active_tenants(&mut tx).await?;
    let tenant_id = convert_to_title(cnt + 1);

    let root_id = org_id(&tenant_id, 0);
    let corp_id = org_id(&tenant_id, 1);

    let node_category: i16 = if name_cn.contains("集团") { 1 } else { 2 };

    sqlx::query(
        r#"
        INSERT INTO tenant (
            id, name_cn, short_name, logo, memo, forbidden,
            contact_user, contact_phone, admin_id,
            create_user, update_user, delete_time
        ) VALUES ($1, $2, $3, $4, $5, 0, $6, $7, '', $8, $8, 0)
        "#,
    )
    .bind(&tenant_id)
    .bind(name_cn)
    .bind(short_name)
    .bind(logo)
    .bind(memo)
    .bind(contact_user)
    .bind(contact_phone)
    .bind(op_user_id)
    .execute(&mut *tx)
    .await
    .context("insert tenant")?;

    // 虚拟根
    sqlx::query(
        r#"
        INSERT INTO org_tree (
            id, node_name, short_name, memo, node_type, exist_type, node_category,
            parent_id, forbidden, id_path, show_order, tenant_id, delete_time,
            create_user, update_user
        ) VALUES ($1, '根组织', '', '', 0, 1, 1, '', 0, $1, 0, $2, 0, $3, $3)
        "#,
    )
    .bind(&root_id)
    .bind(&tenant_id)
    .bind(op_user_id)
    .execute(&mut *tx)
    .await
    .context("insert org root")?;

    let id_path_corp = format!("{root_id}{ID_PATH_SPLITTER}{corp_id}");
    sqlx::query(
        r#"
        INSERT INTO org_tree (
            id, node_name, short_name, memo, node_type, exist_type, node_category,
            parent_id, forbidden, id_path, show_order, tenant_id, delete_time,
            create_user, update_user
        ) VALUES ($1, $2, $3, '', 0, 0, $4, $5, 0, $6, 0, $7, 0, $8, $8)
        "#,
    )
    .bind(&corp_id)
    .bind(name_cn)
    .bind(short_name)
    .bind(node_category)
    .bind(&root_id)
    .bind(&id_path_corp)
    .bind(&tenant_id)
    .bind(op_user_id)
    .execute(&mut *tx)
    .await
    .context("insert org corp")?;

    let user_id = Ulid::new().to_string();
    let passwd = hash(contact_phone, DEFAULT_COST).context("bcrypt admin phone")?;

    sqlx::query(
        r#"
        INSERT INTO sys_user (
            id, phone, account, real_name, passwd, email, avatar, forbidden, tenant_id,
            delete_time, create_user, update_user
        ) VALUES ($1, $2, $2, $3, $4, NULL, '', 0, $5, 0, $6, $6)
        "#,
    )
    .bind(&user_id)
    .bind(contact_phone)
    .bind(contact_user)
    .bind(&passwd)
    .bind(&tenant_id)
    .bind(op_user_id)
    .execute(&mut *tx)
    .await
    .context("insert admin user")?;

    let uo_id = Ulid::new().to_string();
    sqlx::query(
        r#"
        INSERT INTO user_org (id, user_id, org_id, node_id, tenant_id, main_job, create_user, update_user)
        VALUES ($1, $2, $3, $4, $5, 1, $6, $6)
        "#,
    )
    .bind(&uo_id)
    .bind(&user_id)
    .bind(&corp_id)
    .bind(&corp_id)
    .bind(&tenant_id)
    .bind(op_user_id)
    .execute(&mut *tx)
    .await
    .context("insert user_org")?;

    sqlx::query(
        r#"UPDATE tenant SET admin_id = $2, update_user = $3, update_time = NOW() WHERE id = $1"#,
    )
    .bind(&tenant_id)
    .bind(&user_id)
    .bind(op_user_id)
    .execute(&mut *tx)
    .await
    .context("set tenant admin_id")?;

    tx.commit().await.context("commit create tenant")?;

    get_tenant_dto(pool, &tenant_id)
        .await?
        .context("reload tenant after create")
}

pub async fn soft_delete_tenant_cascade(
    pool: &ConnectPool,
    tenant_id: &str,
    op_user: &str,
) -> anyhow::Result<()> {
    let now = Utc::now().timestamp_millis();
    let mut tx = pool.begin().await?;

    sqlx::query(
        r#"
        DELETE FROM user_org
        WHERE user_id = (SELECT admin_id FROM tenant WHERE id = $1 AND delete_time = 0)
        "#,
    )
    .bind(tenant_id)
    .execute(&mut *tx)
    .await
    .context("delete user_org for admin")?;

    sqlx::query(
        r#"
        UPDATE sys_user SET delete_time = $2, update_user = $3, update_time = NOW()
        WHERE id = (SELECT admin_id FROM tenant WHERE id = $1 AND delete_time = 0)
        "#,
    )
    .bind(tenant_id)
    .bind(now)
    .bind(op_user)
    .execute(&mut *tx)
    .await
    .context("soft delete admin user")?;

    sqlx::query(
        r#"
        UPDATE org_tree SET delete_time = $2, update_user = $3, update_time = NOW()
        WHERE tenant_id = $1 AND delete_time = 0
        "#,
    )
    .bind(tenant_id)
    .bind(now)
    .bind(op_user)
    .execute(&mut *tx)
    .await
    .context("soft delete org_tree")?;

    sqlx::query(
        r#"
        UPDATE tenant SET delete_time = $2, update_user = $3, update_time = NOW()
        WHERE id = $1 AND delete_time = 0
        "#,
    )
    .bind(tenant_id)
    .bind(now)
    .bind(op_user)
    .execute(&mut *tx)
    .await
    .context("soft delete tenant")?;

    tx.commit().await?;
    Ok(())
}
