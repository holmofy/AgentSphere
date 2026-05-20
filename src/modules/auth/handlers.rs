use summer_sa_token::SaTokenExtractor;
use summer_sqlx::ConnectPool;
use summer_web::axum::response::IntoResponse;
use summer_web::extractor::{Component, Config, Json};
use summer_web::{get, post};

use crate::app_settings::UserAuthSettings;
use crate::auth_state::AuthState;
use crate::modules::auth::dto::LoginVo;
use crate::modules::auth::service;

/// `GET /api/portal/v1/auth/captcha` — 对齐 `UserAuthController.getCaptcha`
#[get("/api/portal/v1/auth/captcha")]
pub async fn auth_captcha(Component(state): Component<AuthState>) -> impl IntoResponse {
    Json(service::issue_captcha(&state)).into_response()
}

/// `POST /api/portal/v1/auth/login` — 对齐 `UserAuthController.login`
#[post("/api/portal/v1/auth/login")]
pub async fn auth_login(
    Config(settings): Config<UserAuthSettings>,
    Component(pool): Component<ConnectPool>,
    Component(state): Component<AuthState>,
    Json(vo): Json<LoginVo>,
) -> impl IntoResponse {
    match service::login(&pool, &state, &settings, vo).await {
        Ok(r) => r,
        Err(e) => e.into_response(),
    }
}

/// `POST /api/portal/v1/auth/logout` — 对齐 `UserAuthController.logout`（需登录）
#[post("/api/portal/v1/auth/logout")]
pub async fn auth_logout(
    SaTokenExtractor(token): SaTokenExtractor,
    Component(pool): Component<ConnectPool>,
    Component(state): Component<AuthState>,
) -> impl IntoResponse {
    match service::logout_current(&pool, &state, &token).await {
        Ok(()) => Json(serde_json::json!({})).into_response(),
        Err(e) => e.into_response(),
    }
}
