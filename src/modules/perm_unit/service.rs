//! 对齐 Java `PermUnitService` / `PermUnitController`

use std::collections::HashMap;

use sqlx::Error as SqlxError;
use summer_sqlx::ConnectPool;
use summer_web::error::{KnownWebError, WebError};

use crate::constants::perm_role_id;
use crate::repo::perm_group_db;
use crate::repo::perm_unit_db::{
    self, PermUnitListFilter, PermUnitListRow, PermUnitRow,
};
use crate::repo::user_ctx;

use super::dto::{
    BatchDeleteBody, PermUnitDeleteQuery, PermUnitForbidBody, PermUnitListDto, PermUnitListQuery,
    PermUnitPageResp, PermUnitUpsertBody,
};

fn se(e: anyhow::Error) -> WebError {
    WebError::ServerError(e.into())
}

fn map_perm_unit_sqlx(e: SqlxError) -> WebError {
    if let SqlxError::Database(ref dbe) = e {
        if dbe.code().as_deref() == Some("23505") {
            return KnownWebError::bad_request("同一分组下名称不能重复").into();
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

fn validate_upsert(name_cn: &str, memo: &str) -> Result<(), WebError> {
    if name_cn.is_empty() || name_cn.len() > 50 {
        return Err(KnownWebError::bad_request("名称长度必须在1到50之间").into());
    }
    if memo.len() > 200 {
        return Err(KnownWebError::bad_request("说明长度不能超过200").into());
    }
    Ok(())
}

fn validate_list_query(q: &PermUnitListQuery) -> Result<(), WebError> {
    if q.level < 0 || q.level > 2 {
        return Err(KnownWebError::bad_request("查询级别错误").into());
    }
    Ok(())
}

pub async fn get_by_id(
    pool: &ConnectPool,
    op_user_id: &str,
    id: &str,
) -> Result<PermUnitRow, WebError> {
    let tenant = tenant_for_login_user(pool, op_user_id).await?;
    let row = perm_unit_db::get_perm_unit(pool, id, &tenant)
        .await
        .map_err(se)?
        .ok_or_else(|| KnownWebError::bad_request("指定ID不存在"))?;
    Ok(row)
}

pub async fn list(
    pool: &ConnectPool,
    op_user_id: &str,
    q: PermUnitListQuery,
) -> Result<PermUnitPageResp, WebError> {
    validate_list_query(&q)?;
    let tenant = tenant_for_login_user(pool, op_user_id).await?;
    let current = q.current.max(1);
    let size = q.size.clamp(1, 200);
    let offset = (current - 1) * size;

    let name_pat = q
        .name
        .as_deref()
        .filter(|s| !s.is_empty())
        .map(|n| format!("%{n}%"));

    let mut belong_exact: Option<&str> = None;
    let mut group_path_like: Option<String> = None;

    if let Some(ref b) = q.belong_to {
        if !b.is_empty() {
            if q.level > 0 {
                let g = perm_group_db::get_group_id_path(pool, b, &tenant)
                    .await
                    .map_err(se)?;
                let Some(g) = g else {
                    return Ok(PermUnitPageResp {
                        records: vec![],
                        total: 0,
                        size,
                        current,
                        pages: 0,
                    });
                };
                let pat = perm_unit_db::group_path_pattern_for_level(&g.id_path, q.level);
                group_path_like = Some(pat);
            } else {
                belong_exact = Some(b.as_str());
            }
        }
    }

    let filter = PermUnitListFilter {
        tenant_id: tenant.as_str(),
        name_pat,
        belong_to: belong_exact,
        group_id_path_like: group_path_like,
        forbidden: q.forbidden,
        offset,
        limit: size,
    };

    let total = perm_unit_db::count_perm_unit_list(pool, &filter)
        .await
        .map_err(se)?;
    let rows = perm_unit_db::list_perm_unit_page(pool, &filter)
        .await
        .map_err(se)?;
    let pages = if size > 0 {
        (total + size - 1) / size
    } else {
        0
    };

    let records = enrich_list_rows(pool, rows).await?;

    Ok(PermUnitPageResp {
        records,
        total,
        size,
        current,
        pages,
    })
}

async fn enrich_list_rows(
    pool: &ConnectPool,
    rows: Vec<PermUnitListRow>,
) -> Result<Vec<PermUnitListDto>, WebError> {
    if rows.is_empty() {
        return Ok(vec![]);
    }
    let ids: Vec<String> = rows.iter().map(|r| r.id.clone()).collect();
    let apps = perm_unit_db::select_unit_app_names(pool, &ids)
        .await
        .map_err(se)?;
    let mut map: HashMap<String, Vec<String>> = HashMap::new();
    for a in apps {
        map.entry(a.unit_id).or_default().push(a.app_name);
    }
    for v in map.values_mut() {
        v.sort();
        v.dedup();
    }
    Ok(rows
        .into_iter()
        .map(|r| {
            let app_names = map.get(&r.id).cloned();
            PermUnitListDto {
                id: r.id,
                name_cn: r.name_cn,
                policy_model: r.policy_model,
                belong_to: r.belong_to,
                group_name: r.group_name,
                app_names: if app_names.as_ref().map_or(true, |x| x.is_empty()) {
                    None
                } else {
                    app_names
                },
                memo: r.memo,
                forbidden: r.forbidden,
                tenant_id: r.tenant_id,
                create_user: r.create_user,
                update_user: r.update_user,
                create_time: r.create_time,
                update_time: r.update_time,
            }
        })
        .collect())
}

pub async fn create(
    pool: &ConnectPool,
    op_user_id: &str,
    vo: PermUnitUpsertBody,
) -> Result<PermUnitRow, WebError> {
    let memo = vo.memo.as_deref().unwrap_or("");
    validate_upsert(&vo.name_cn, memo)?;
    let tenant = tenant_for_login_user(pool, op_user_id).await?;
    perm_group_db::get_group_id_path(pool, &vo.belong_to, &tenant)
        .await
        .map_err(se)?
        .ok_or_else(|| KnownWebError::bad_request("指定分组不存在"))?;
    let cnt = perm_unit_db::count_perm_units_tenant(pool, &tenant)
        .await
        .map_err(se)? as i32;
    let id = perm_role_id(&tenant, cnt);
    const POLICY_RBAC: i16 = 0;
    perm_unit_db::insert_perm_unit(
        pool,
        &id,
        &tenant,
        &vo.name_cn,
        POLICY_RBAC,
        &vo.belong_to,
        memo,
        op_user_id,
    )
    .await
    .map_err(map_perm_unit_sqlx)?;
    perm_unit_db::get_perm_unit(pool, &id, &tenant)
        .await
        .map_err(se)?
        .ok_or_else(|| KnownWebError::bad_request("创建失败").into())
}

pub async fn update(
    pool: &ConnectPool,
    id: &str,
    op_user_id: &str,
    vo: PermUnitUpsertBody,
) -> Result<PermUnitRow, WebError> {
    let memo = vo.memo.as_deref().unwrap_or("");
    validate_upsert(&vo.name_cn, memo)?;
    let tenant = tenant_for_login_user(pool, op_user_id).await?;
    let entity = perm_unit_db::get_perm_unit(pool, id, &tenant)
        .await
        .map_err(se)?
        .ok_or_else(|| KnownWebError::bad_request("指定ID不存在"))?;
    if entity.tenant_id != tenant {
        return Err(KnownWebError::unauthorized("无权限").into());
    }
    if vo.belong_to != entity.belong_to {
        perm_group_db::get_group_id_path(pool, &vo.belong_to, &tenant)
            .await
            .map_err(se)?
            .ok_or_else(|| KnownWebError::bad_request("指定分组不存在"))?;
    }
    let n = perm_unit_db::update_perm_unit(
        pool,
        id,
        &tenant,
        &vo.name_cn,
        memo,
        &vo.belong_to,
        op_user_id,
    )
    .await
    .map_err(map_perm_unit_sqlx)?;
    if n == 0 {
        return Err(KnownWebError::bad_request("更新失败").into());
    }
    perm_unit_db::get_perm_unit(pool, id, &tenant)
        .await
        .map_err(se)?
        .ok_or_else(|| KnownWebError::bad_request("更新失败").into())
}

pub async fn forbid(
    pool: &ConnectPool,
    op_user_id: &str,
    vo: PermUnitForbidBody,
) -> Result<(), WebError> {
    let tenant = tenant_for_login_user(pool, op_user_id).await?;
    let pu = perm_unit_db::get_perm_unit(pool, &vo.unit_id, &tenant)
        .await
        .map_err(se)?
        .ok_or_else(|| KnownWebError::bad_request("权限单元不存在"))?;
    if pu.forbidden == vo.forbidden {
        return Ok(());
    }
    let n = perm_unit_db::set_perm_unit_forbidden(
        pool,
        &vo.unit_id,
        &tenant,
        vo.forbidden,
        op_user_id,
    )
    .await
    .map_err(se)?;
    if n == 0 {
        return Err(KnownWebError::bad_request("权限单元不存在").into());
    }
    perm_unit_db::cascade_forbid_perm_unit_users(pool, &vo.unit_id, vo.forbidden)
        .await
        .map_err(se)?;
    Ok(())
}

pub async fn delete_one(
    pool: &ConnectPool,
    op_user_id: &str,
    q: PermUnitDeleteQuery,
) -> Result<(), WebError> {
    batch_delete(pool, op_user_id, BatchDeleteBody { ids: vec![q.id] }).await
}

pub async fn batch_delete(
    pool: &ConnectPool,
    op_user_id: &str,
    vo: BatchDeleteBody,
) -> Result<(), WebError> {
    if vo.ids.is_empty() {
        return Ok(());
    }
    let tenant = tenant_for_login_user(pool, op_user_id).await?;
    let units = perm_unit_db::list_perm_units_for_delete(pool, &tenant, &vo.ids)
        .await
        .map_err(se)?;
    if units.is_empty() {
        return Ok(());
    }
    for u in &units {
        if u.forbidden == 0 {
            return Err(KnownWebError::bad_request("删除前请先禁用").into());
        }
        if u.tenant_id != tenant {
            return Err(KnownWebError::unauthorized("无权限").into());
        }
    }
    let valid_ids: Vec<String> = units.iter().map(|u| u.id.clone()).collect();
    perm_unit_db::delete_perm_unit_users_by_units(pool, &valid_ids)
        .await
        .map_err(se)?;
    perm_unit_db::delete_perm_unit_resources_by_units(pool, &valid_ids)
        .await
        .map_err(se)?;
    let ts = chrono::Utc::now().timestamp_millis();
    perm_unit_db::soft_delete_perm_units(pool, &tenant, &valid_ids, ts, op_user_id)
        .await
        .map_err(se)?;
    Ok(())
}
