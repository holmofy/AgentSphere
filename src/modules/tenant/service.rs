//! 对齐 Java `TenantService`

use std::sync::OnceLock;

use regex::Regex;
use summer_sqlx::ConnectPool;
use summer_web::error::{KnownWebError, WebError};

use crate::constants::{DEFAULT_TENANT, PHONE_RE};
use crate::repo::tenant_db::{
    count_org_tree_tenant, count_tenants_filtered, count_user_org_tenant, create_tenant_with_bootstrap,
    get_tenant_dto, list_tenants_filtered, set_tenant_forbidden, soft_delete_tenant_cascade,
    switch_tenant_app_forbidden, tenant_app_exists, update_tenant_fields, TenantDto, TenantListFilter,
};

use super::dto::{PageResp, TenantForbiddenBody, TenantListQuery, TenantUpsertBody};

fn phone_regex() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(PHONE_RE).expect("PHONE_RE"))
}

fn validate_upsert(vo: &TenantUpsertBody) -> Result<(), WebError> {
    if vo.name_cn.is_empty() || vo.name_cn.len() > 20 {
        return Err(KnownWebError::bad_request("租户名称长度必须在1到20之间").into());
    }
    let short = vo.short_name.as_deref().unwrap_or("");
    if short.len() > 12 {
        return Err(KnownWebError::bad_request("租户简称长度不能超过12").into());
    }
    let logo = vo.logo.as_deref().unwrap_or("");
    if logo.len() > 255 {
        return Err(KnownWebError::bad_request("logo的url长度不能超过255").into());
    }
    let memo = vo.memo.as_deref().unwrap_or("");
    if memo.len() > 200 {
        return Err(KnownWebError::bad_request("备注长度不能超过200").into());
    }
    if vo.contact_user.is_empty() || vo.contact_user.len() > 20 {
        return Err(KnownWebError::bad_request("联系人不能为空").into());
    }
    if vo.contact_phone.is_empty() || !phone_regex().is_match(&vo.contact_phone) {
        return Err(KnownWebError::bad_request("手机号格式不正确").into());
    }
    Ok(())
}

pub async fn list(
    pool: &ConnectPool,
    q: TenantListQuery,
) -> Result<PageResp<TenantDto>, WebError> {
    let current = q.current.max(1);
    let size = q.size.clamp(1, 200);
    let offset = (current - 1) * size;
    let f = TenantListFilter {
        keyword: q.keyword.as_deref(),
        forbidden: q.forbidden,
        offset,
        limit: size,
    };
    let total = count_tenants_filtered(pool, &f)
        .await
        .map_err(|e| WebError::ServerError(e.into()))?;
    let records = list_tenants_filtered(pool, &f)
        .await
        .map_err(|e| WebError::ServerError(e.into()))?;
    let pages = (total + size - 1) / size;
    Ok(PageResp {
        records,
        total,
        size,
        current,
        pages,
    })
}

pub async fn get_by_id(pool: &ConnectPool, id: &str) -> Result<TenantDto, WebError> {
    get_tenant_dto(pool, id)
        .await
        .map_err(|e| WebError::ServerError(e.into()))?
        .ok_or_else(|| KnownWebError::not_found("指定租户不存在").into())
}

pub async fn create(
    pool: &ConnectPool,
    op_user_id: &str,
    vo: TenantUpsertBody,
) -> Result<TenantDto, WebError> {
    validate_upsert(&vo)?;
    let short = vo.short_name.unwrap_or_default();
    let logo = vo.logo.unwrap_or_default();
    let memo = vo.memo.unwrap_or_default();
    match create_tenant_with_bootstrap(
        pool,
        op_user_id,
        &vo.name_cn,
        &short,
        &logo,
        &memo,
        &vo.contact_user,
        &vo.contact_phone,
    )
    .await
    {
        Ok(t) => Ok(t),
        Err(e) => {
            let msg = e.to_string();
            if msg.contains("租户名称已存在") {
                return Err(KnownWebError::bad_request("租户名称已存在").into());
            }
            if msg.contains("duplicate key") || msg.contains("unique constraint") {
                return Err(KnownWebError::bad_request("请重试").into());
            }
            Err(WebError::ServerError(e.into()))
        }
    }
}

pub async fn update(
    pool: &ConnectPool,
    id: &str,
    op_user_id: &str,
    vo: TenantUpsertBody,
) -> Result<TenantDto, WebError> {
    validate_upsert(&vo)?;
    let _ = get_by_id(pool, id).await?;
    let short = vo.short_name.unwrap_or_default();
    let logo = vo.logo.unwrap_or_default();
    let memo = vo.memo.unwrap_or_default();
    update_tenant_fields(
        pool,
        id,
        &vo.name_cn,
        &short,
        &logo,
        &memo,
        &vo.contact_user,
        &vo.contact_phone,
        op_user_id,
    )
    .await
    .map_err(|e| {
        let s = e.to_string();
        if s.contains("duplicate key") || s.contains("unique constraint") {
            WebError::from(KnownWebError::bad_request("租户名称重复"))
        } else {
            WebError::ServerError(e.into())
        }
    })?;
    get_by_id(pool, id).await
}

pub async fn switch_status(
    pool: &ConnectPool,
    op_user_id: &str,
    vo: TenantForbiddenBody,
) -> Result<(), WebError> {
    if vo.tenant_id == DEFAULT_TENANT && vo.forbidden == 1 {
        return Err(KnownWebError::bad_request("系统租户不能被禁用").into());
    }
    let t = get_by_id(pool, &vo.tenant_id).await?;
    if t.forbidden == vo.forbidden {
        return Ok(());
    }
    set_tenant_forbidden(pool, &vo.tenant_id, vo.forbidden, op_user_id)
        .await
        .map_err(|e| WebError::ServerError(e.into()))?;
    switch_tenant_app_forbidden(pool, &vo.tenant_id, vo.forbidden, op_user_id)
        .await
        .map_err(|e| WebError::ServerError(e.into()))?;
    Ok(())
}

pub async fn delete(pool: &ConnectPool, id: &str, op_user_id: &str) -> Result<(), WebError> {
    if id == DEFAULT_TENANT {
        return Err(KnownWebError::bad_request("请勿删除系统租户").into());
    }
    if get_tenant_dto(pool, id)
        .await
        .map_err(|e| WebError::ServerError(e.into()))?
        .is_none()
    {
        return Ok(());
    }
    if tenant_app_exists(pool, id)
        .await
        .map_err(|e| WebError::ServerError(e.into()))?
    {
        return Err(KnownWebError::bad_request("请先取消该租户的所有应用授权").into());
    }
    let uo = count_user_org_tenant(pool, id)
        .await
        .map_err(|e| WebError::ServerError(e.into()))?;
    if uo > 1 {
        return Err(
            KnownWebError::bad_request("请先删除该租户下除默认管理员之外的所有用户").into(),
        );
    }
    let oc = count_org_tree_tenant(pool, id)
        .await
        .map_err(|e| WebError::ServerError(e.into()))?;
    if oc > 2 {
        return Err(KnownWebError::bad_request("请先删除该租户下除根组织外所有组织").into());
    }
    soft_delete_tenant_cascade(pool, id, op_user_id)
        .await
        .map_err(|e| WebError::ServerError(e.into()))?;
    Ok(())
}
