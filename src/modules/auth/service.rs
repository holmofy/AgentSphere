//! 对齐 Java `UserAuthService` 登录主流程（含 `InnerService.refreshUserPerms`）

use std::time::Duration;

use anyhow::Context;
use bcrypt::{hash, verify, DEFAULT_COST};
use rand::Rng;
use serde_json::json;
use summer_sqlx::ConnectPool;
use summer_web::axum::http::StatusCode;
use summer_web::axum::response::{IntoResponse, Response};
use summer_web::axum::Json;
use ulid::Ulid;

use crate::app_settings::UserAuthSettings;
use crate::auth_state::AuthState;
use crate::constants::{SESSION_ORG_ID, SESSION_TENANT_ID, SESSION_USER_NAME};
use crate::inner_service;
use crate::modules::auth::dto::{CaptchaDto, LoginRespDto, LoginVo};
use crate::repo::auth_db::{self, TenantRow, UserOrgRow};
use crate::util::map_sa_token;
use sa_token_core::token::TokenValue;
use summer_sa_token::StpUtil;
use summer_web::error::{KnownWebError, WebError};

pub fn issue_captcha(state: &AuthState) -> CaptchaDto {
    let mut rng = rand::thread_rng();
    let a: u8 = rng.gen_range(1..10);
    let b: u8 = rng.gen_range(1..10);
    let answer = (a as i32 + b as i32).to_string();
    let text = format!("{a} + {b} = ?");
    let svg = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="130" height="48"><rect width="100%" height="100%" fill="#f5f5f5"/><text x="12" y="32" font-size="20" font-family="sans-serif">{text}</text></svg>"##
    );
    let base64 = base64::Engine::encode(
        &base64::engine::general_purpose::STANDARD,
        svg.as_bytes(),
    );
    let id = Ulid::new().to_string();
    state.captcha_put(id.clone(), answer);
    CaptchaDto { id, base64 }
}

fn norm(s: Option<String>) -> Option<String> {
    s.filter(|x| !x.trim().is_empty())
        .map(|x| x.trim().to_string())
}

/// 多租户：HTTP 400 + `code=100`（对齐 Java `ClientError`）
fn tenant_choice_response(tenants: Vec<TenantRow>) -> Response {
    let body = serde_json::json!({
        "code": 100,
        "message": "请选择租户",
        "data": tenants,
    });
    (StatusCode::BAD_REQUEST, Json(body)).into_response()
}

pub async fn login(
    pool: &ConnectPool,
    state: &AuthState,
    settings: &UserAuthSettings,
    vo: LoginVo,
) -> Result<Response, WebError> {
    let account = norm(vo.account);
    let phone = norm(vo.phone);
    let email = norm(vo.email);
    let tenant_filter = norm(vo.tenant_id);

    if account.is_none() && phone.is_none() && email.is_none() {
        return Err(KnownWebError::bad_request("请输入账号/手机号/邮箱").into());
    }

    let captcha_expected = state
        .captcha_peek(&vo.captcha_id)
        .ok_or_else(|| KnownWebError::bad_request("验证码已过期"))?;
    if !captcha_expected.eq_ignore_ascii_case(vo.captcha_code.trim()) {
        state.captcha_remove(&vo.captcha_id);
        return Err(KnownWebError::bad_request("验证码错误").into());
    }

    if let Some(ref tid) = tenant_filter {
        if let Some(t) = auth_db::get_tenant(pool, tid)
            .await
            .map_err(|e| WebError::ServerError(e.into()))?
        {
            if t.forbidden != 0 {
                return Err(KnownWebError::bad_request("租户被禁用").into());
            }
        }
    }

    let users = auth_db::find_users_for_login(
        pool,
        account.as_deref(),
        phone.as_deref(),
        email.as_deref(),
        tenant_filter.as_deref(),
    )
    .await
    .map_err(|e| WebError::ServerError(e.into()))?;

    if users.is_empty() {
        return Err(KnownWebError::bad_request("账号或密码错误").into());
    }

    let mut hit_tenant_ids: Vec<String> = Vec::new();
    let mut tried_ids: Vec<String> = Vec::new();
    for u in &users {
        match verify(&vo.password, &u.passwd) {
            Ok(true) => hit_tenant_ids.push(u.tenant_id.clone()),
            Ok(false) => tried_ids.push(u.id.clone()),
            Err(_) => tried_ids.push(u.id.clone()),
        }
    }

    if hit_tenant_ids.is_empty() {
        let window = Duration::from_secs(settings.retry_time_secs);
        let lock_dur = Duration::from_secs(settings.lock_time_secs);
        for uid in tried_ids {
            if state.record_login_fail(&uid, settings.max_retry, window) {
                state.lock_user(&uid, lock_dur);
                return Err(KnownWebError::unauthorized("登录失败次数过多，请稍后再试").into());
            }
        }
        return Err(KnownWebError::unauthorized("账号或密码错误").into());
    }

    hit_tenant_ids.sort();
    hit_tenant_ids.dedup();

    if hit_tenant_ids.len() > 1 {
        let tenants = auth_db::get_tenants_by_ids(pool, &hit_tenant_ids)
            .await
            .map_err(|e| WebError::ServerError(e.into()))?;
        return Ok(tenant_choice_response(tenants));
    }

    let target_tid = hit_tenant_ids
        .into_iter()
        .next()
        .expect("hit tenant");
    let chosen = users
        .into_iter()
        .find(|u| u.tenant_id == target_tid)
        .ok_or_else(|| KnownWebError::bad_request("账号或密码错误"))?;

    let lock_secs = state.lock_remaining_secs(&chosen.id);
    if lock_secs > 0 {
        return Err(
            KnownWebError::unauthorized(format!("登录被锁定，请等待{lock_secs}秒")).into(),
        );
    }

    if chosen.forbidden != 0 {
        return Err(KnownWebError::unauthorized("账号已被禁用，请联系管理员").into());
    }

    state.clear_login_fail(&chosen.id);

    let tenant = auth_db::get_tenant(pool, &chosen.tenant_id)
        .await
        .map_err(|e| WebError::ServerError(e.into()))?
        .ok_or_else(|| KnownWebError::unauthorized("租户已被禁用，请联系管理员"))?;

    if tenant.forbidden != 0 {
        return Err(KnownWebError::unauthorized("租户已被禁用，请联系管理员").into());
    }

    let orgs = auth_db::list_user_orgs(pool, &[chosen.id.clone()], false)
        .await
        .map_err(|e| WebError::ServerError(e.into()))?;
    if orgs.is_empty() {
        return Err(
            KnownWebError::unauthorized("您所在的组织已被禁用，请联系管理员！").into(),
        );
    }

    let org_id = pick_main_org(&orgs);

    // 多租户二次登录时仍校验验证码；成功后删除验证码
    state.captcha_remove(&vo.captcha_id);

    inner_service::refresh_user_perms(
        pool,
        state,
        Duration::from_secs(settings.perm_expire_secs),
        &chosen.id,
        org_id,
        &chosen.tenant_id,
    )
    .await
    .map_err(|e| WebError::ServerError(e.into()))?;

    let extra = json!({
        SESSION_TENANT_ID: chosen.tenant_id,
        SESSION_ORG_ID: org_id,
        SESSION_USER_NAME: chosen.real_name,
    });

    let token = StpUtil::login_with_extra(&chosen.id, extra)
        .await
        .map_err(map_sa_token)?;
    let token_str = token.as_str().to_string();

    let admin_flag = if tenant.admin_id == chosen.id { 1 } else { 0 };
    let last_login_time = chosen.last_login;

    auth_db::update_last_login(pool, &chosen.id)
        .await
        .map_err(|e| WebError::ServerError(e.into()))?;

    let resp = LoginRespDto {
        token: token_str,
        user_id: chosen.id.clone(),
        tenant_id: chosen.tenant_id.clone(),
        admin_flag,
        org_id: org_id.to_string(),
        real_name: chosen.real_name.clone(),
        avatar: chosen.avatar.clone(),
        last_login_time,
    };

    Ok(Json(resp).into_response())
}

fn pick_main_org(orgs: &[UserOrgRow]) -> &str {
    if orgs.len() == 1 {
        return orgs[0].org_id.as_str();
    }
    orgs.iter()
        .find(|o| o.main_job > 0)
        .map(|o| o.org_id.as_str())
        .unwrap_or(orgs[0].org_id.as_str())
}

/// 登出当前 token；对齐 Java 删除 `USER_PERM_CACHE_PREFIX` 各组织 key
pub async fn logout_current(
    pool: &ConnectPool,
    state: &AuthState,
    token: &TokenValue,
) -> Result<(), WebError> {
    let user_id = StpUtil::get_login_id(token)
        .await
        .map_err(map_sa_token)?;
    let org_ids = auth_db::list_org_ids_for_user(pool, &user_id)
        .await
        .map_err(|e| WebError::ServerError(e.into()))?;
    state.remove_user_perm_for_orgs(&user_id, &org_ids);
    StpUtil::logout(token).await.map_err(map_sa_token)?;
    Ok(())
}

/// 开发辅助：生成 bcrypt 密码串（与 Java `BCryptPasswordEncoder` 兼容）
#[allow(dead_code)]
pub fn bcrypt_hash(plain: &str) -> anyhow::Result<String> {
    hash(plain, DEFAULT_COST).context("bcrypt hash")
}
