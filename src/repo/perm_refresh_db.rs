//! 对齐 Java `InnerService.refreshUserPerms` 所需 SQL（`PermUnitUserMapper` / `ResourcePermMapper` / `TenantAppResourceMapper`）

use anyhow::Context;
use sqlx::FromRow;
use summer_sqlx::sqlx;
use summer_sqlx::ConnectPool;

/// 对齐 `PermUnitUserMapper.listUserPerms`
pub async fn list_user_perm_ids(
    pool: &ConnectPool,
    user_id: &str,
    org_id_path: &str,
) -> anyhow::Result<Vec<String>> {
    let pattern = format!("{org_id_path}%");
    let rows = sqlx::query_scalar::<_, String>(
        r#"
        SELECT DISTINCT pur.perm_id
        FROM perm_unit_user puu
        INNER JOIN perm_unit_resource pur ON puu.unit_id = pur.unit_id
        INNER JOIN org_tree ot ON puu.org_id = ot.id
        WHERE puu.forbidden = 0
          AND puu.user_id = $1
          AND ot.id_path LIKE $2
          AND ot.delete_time = 0
        "#,
    )
    .bind(user_id)
    .bind(&pattern)
    .fetch_all(pool)
    .await
    .context("list_user_perm_ids")?;
    Ok(rows)
}

/// 对齐 `ResourcePermMapper.listAppsPermIds`
pub async fn list_resource_perm_ids_for_apps(
    pool: &ConnectPool,
    app_ids: &[String],
) -> anyhow::Result<Vec<String>> {
    if app_ids.is_empty() {
        return Ok(vec![]);
    }
    let rows = sqlx::query_scalar::<_, String>(
        r#"
        SELECT id FROM resource_perm WHERE app_id = ANY($1)
        "#,
    )
    .bind(app_ids)
    .fetch_all(pool)
    .await
    .context("list_resource_perm_ids_for_apps")?;
    Ok(rows)
}

/// 对齐 `TenantAppMapper` 按租户拉取应用授权行（管理员分支）
pub async fn list_tenant_apps(
    pool: &ConnectPool,
    tenant_id: &str,
) -> anyhow::Result<Vec<TenantAppRow>> {
    sqlx::query_as::<_, TenantAppRow>(
        r#"
        SELECT app_id, grant_all
        FROM tenant_app
        WHERE tenant_id = $1 AND delete_time = 0
        "#,
    )
    .bind(tenant_id)
    .fetch_all(pool)
    .await
    .context("list_tenant_apps")
}

#[derive(Debug, Clone, FromRow)]
pub struct TenantAppRow {
    pub app_id: String,
    pub grant_all: i16,
}

/// 对齐 `TenantAppResourceMapper.getGrantedPermIds(tenantId, appId)` — `appId` 为空串时不按应用过滤
pub async fn list_tenant_granted_perm_ids(
    pool: &ConnectPool,
    tenant_id: &str,
    app_id: Option<&str>,
) -> anyhow::Result<Vec<String>> {
    let filter = app_id.filter(|s| !s.is_empty());
    let rows = sqlx::query_scalar::<_, String>(
        r#"
        SELECT tar.perm_id
        FROM tenant_app_resource tar
        INNER JOIN tenant_app ta ON tar.tenant_id = ta.tenant_id AND tar.app_id = ta.app_id
        WHERE tar.tenant_id = $1
          AND ta.forbidden = 0
          AND ta.delete_time = 0
          AND ($2::text IS NULL OR tar.app_id = $2)
        "#,
    )
    .bind(tenant_id)
    .bind(filter)
    .fetch_all(pool)
    .await
    .context("list_tenant_granted_perm_ids")?;
    Ok(rows)
}
