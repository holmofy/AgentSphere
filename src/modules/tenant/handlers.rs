use summer_web::axum::extract::{Path, Query};
use summer_sa_token::LoginIdExtractor;
use summer_sqlx::ConnectPool;
use summer_web::axum::response::IntoResponse;
use summer_web::extractor::{Component, Json};
use summer_web::{get, post, put};

use crate::modules::tenant::dto::{DeleteTenantQuery, TenantForbiddenBody, TenantListQuery, TenantUpsertBody};
use crate::modules::tenant::service;

/// `GET /api/portal/v1/tenant` — 对齐 `TenantController.list`
#[get("/api/portal/v1/tenant")]
pub async fn tenant_list(
    Query(q): Query<TenantListQuery>,
    Component(pool): Component<ConnectPool>,
) -> impl IntoResponse {
    match service::list(&pool, q).await {
        Ok(p) => Json(p).into_response(),
        Err(e) => e.into_response(),
    }
}

/// `GET /api/portal/v1/tenant/{id}` — 对齐 `TenantController.getById`
#[get("/api/portal/v1/tenant/{id}")]
pub async fn tenant_get(
    Path(id): Path<String>,
    Component(pool): Component<ConnectPool>,
) -> impl IntoResponse {
    match service::get_by_id(&pool, &id).await {
        Ok(t) => Json(t).into_response(),
        Err(e) => e.into_response(),
    }
}

/// `POST /api/portal/v1/tenant` — 对齐 `TenantController.create`
#[post("/api/portal/v1/tenant")]
pub async fn tenant_create(
    LoginIdExtractor(op_id): LoginIdExtractor,
    Component(pool): Component<ConnectPool>,
    Json(vo): Json<TenantUpsertBody>,
) -> impl IntoResponse {
    match service::create(&pool, &op_id, vo).await {
        Ok(t) => Json(t).into_response(),
        Err(e) => e.into_response(),
    }
}

/// `PUT /api/portal/v1/tenant/{id}` — 对齐 `TenantController.update`
#[put("/api/portal/v1/tenant/{id}")]
pub async fn tenant_update(
    Path(id): Path<String>,
    LoginIdExtractor(op_id): LoginIdExtractor,
    Component(pool): Component<ConnectPool>,
    Json(vo): Json<TenantUpsertBody>,
) -> impl IntoResponse {
    match service::update(&pool, &id, &op_id, vo).await {
        Ok(t) => Json(t).into_response(),
        Err(e) => e.into_response(),
    }
}

/// `POST /api/portal/v1/tenant/status` — 对齐 `TenantController.switchStatus`
#[post("/api/portal/v1/tenant/status")]
pub async fn tenant_status(
    LoginIdExtractor(op_id): LoginIdExtractor,
    Component(pool): Component<ConnectPool>,
    Json(vo): Json<TenantForbiddenBody>,
) -> impl IntoResponse {
    match service::switch_status(&pool, &op_id, vo).await {
        Ok(()) => Json(serde_json::json!({})).into_response(),
        Err(e) => e.into_response(),
    }
}

/// `POST /api/portal/v1/tenant/delete?id=` — 对齐 `TenantController.delete`（Spring 多为 query 参数 `id`）
#[post("/api/portal/v1/tenant/delete")]
pub async fn tenant_delete(
    Query(q): Query<DeleteTenantQuery>,
    LoginIdExtractor(op_id): LoginIdExtractor,
    Component(pool): Component<ConnectPool>,
) -> impl IntoResponse {
    match service::delete(&pool, &q.id, &op_id).await {
        Ok(()) => Json(serde_json::json!({})).into_response(),
        Err(e) => e.into_response(),
    }
}
