//! 对齐 Java `InnerService` 中与登录相关的 `refreshUserPerms`

use std::collections::HashSet;
use std::time::Duration;

use summer_sqlx::ConnectPool;

use crate::auth_state::AuthState;
use crate::repo::org_db;
use crate::repo::perm_refresh_db;
use crate::repo::tenant_db;

/// 对齐 `InnerService.refreshUserPerms`：计算权限 ID 集合并写入进程内缓存（Java 为 Redis Set + TTL）
pub async fn refresh_user_perms(
    pool: &ConnectPool,
    auth: &AuthState,
    perm_ttl: Duration,
    user_id: &str,
    org_id: &str,
    tenant_id: &str,
) -> anyhow::Result<()> {
    let mut perm_ids = HashSet::new();

    let tenant = match tenant_db::get_tenant_brief(pool, tenant_id).await? {
        Some(t) => t,
        None => {
            auth.put_user_perm_cache(user_id, org_id, perm_ids, perm_ttl);
            return Ok(());
        }
    };

    if tenant.forbidden != 0 {
        auth.put_user_perm_cache(user_id, org_id, perm_ids, perm_ttl);
        return Ok(());
    }

    if tenant.admin_id == user_id {
        let apps = perm_refresh_db::list_tenant_apps(pool, tenant_id).await?;
        if apps.is_empty() {
            auth.put_user_perm_cache(user_id, org_id, perm_ids, perm_ttl);
            return Ok(());
        }
        let grant_all: Vec<String> = apps
            .iter()
            .filter(|a| a.grant_all == 1)
            .map(|a| a.app_id.clone())
            .collect();
        if !grant_all.is_empty() {
            for pid in perm_refresh_db::list_resource_perm_ids_for_apps(pool, &grant_all).await? {
                perm_ids.insert(pid);
            }
        }
        for pid in perm_refresh_db::list_tenant_granted_perm_ids(pool, tenant_id, None).await? {
            perm_ids.insert(pid);
        }
        auth.put_user_perm_cache(user_id, org_id, perm_ids, perm_ttl);
        return Ok(());
    }

    let org = match org_db::get_org(pool, org_id, tenant_id).await? {
        Some(o) => o,
        None => {
            auth.put_user_perm_cache(user_id, org_id, perm_ids, perm_ttl);
            return Ok(());
        }
    };
    if org.forbidden != 0 {
        auth.put_user_perm_cache(user_id, org_id, perm_ids, perm_ttl);
        return Ok(());
    }
    for pid in perm_refresh_db::list_user_perm_ids(pool, user_id, &org.id_path).await? {
        perm_ids.insert(pid);
    }
    auth.put_user_perm_cache(user_id, org_id, perm_ids, perm_ttl);
    Ok(())
}
