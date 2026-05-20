use summer_sa_token::LoginIdExtractor;
use summer_sqlx::ConnectPool;
use summer_web::axum::extract::{Path, Query};
use summer_web::axum::response::IntoResponse;
use summer_web::extractor::{Component, Json};
use summer_web::{get, post, put};

use crate::modules::perm_unit::dto::{
    BatchDeleteBody, PermUnitDeleteQuery, PermUnitForbidBody, PermUnitListQuery, PermUnitUpsertBody,
};
use crate::modules::perm_unit::service;

/// `GET /api/portal/v1/perm/unit/{id}` — 对齐 `PermUnitController.getById`
#[get("/api/portal/v1/perm/unit/{id}")]
pub async fn perm_unit_get(
    Path(id): Path<String>,
    LoginIdExtractor(op_id): LoginIdExtractor,
    Component(pool): Component<ConnectPool>,
) -> impl IntoResponse {
    match service::get_by_id(&pool, &op_id, &id).await {
        Ok(row) => Json(row).into_response(),
        Err(e) => e.into_response(),
    }
}

/// `GET /api/portal/v1/perm/unit` — 对齐 `PermUnitController.list`
#[get("/api/portal/v1/perm/unit")]
pub async fn perm_unit_list(
    Query(q): Query<PermUnitListQuery>,
    LoginIdExtractor(op_id): LoginIdExtractor,
    Component(pool): Component<ConnectPool>,
) -> impl IntoResponse {
    match service::list(&pool, &op_id, q).await {
        Ok(p) => Json(p).into_response(),
        Err(e) => e.into_response(),
    }
}

/// `POST /api/portal/v1/perm/unit` — 对齐 `PermUnitController.create`
#[post("/api/portal/v1/perm/unit")]
pub async fn perm_unit_create(
    LoginIdExtractor(op_id): LoginIdExtractor,
    Component(pool): Component<ConnectPool>,
    Json(vo): Json<PermUnitUpsertBody>,
) -> impl IntoResponse {
    match service::create(&pool, &op_id, vo).await {
        Ok(row) => Json(row).into_response(),
        Err(e) => e.into_response(),
    }
}

/// `PUT /api/portal/v1/perm/unit/{id}` — 对齐 `PermUnitController.update`
#[put("/api/portal/v1/perm/unit/{id}")]
pub async fn perm_unit_update(
    Path(id): Path<String>,
    LoginIdExtractor(op_id): LoginIdExtractor,
    Component(pool): Component<ConnectPool>,
    Json(vo): Json<PermUnitUpsertBody>,
) -> impl IntoResponse {
    match service::update(&pool, &id, &op_id, vo).await {
        Ok(row) => Json(row).into_response(),
        Err(e) => e.into_response(),
    }
}

/// `POST /api/portal/v1/perm/unit/forbidden` — 对齐 `PermUnitController.forbid`
#[post("/api/portal/v1/perm/unit/forbidden")]
pub async fn perm_unit_forbid(
    LoginIdExtractor(op_id): LoginIdExtractor,
    Component(pool): Component<ConnectPool>,
    Json(vo): Json<PermUnitForbidBody>,
) -> impl IntoResponse {
    match service::forbid(&pool, &op_id, vo).await {
        Ok(()) => Json(serde_json::json!({})).into_response(),
        Err(e) => e.into_response(),
    }
}

/// `POST /api/portal/v1/perm/unit/delete` — 对齐 `PermUnitController.delete`（query `id`）
#[post("/api/portal/v1/perm/unit/delete")]
pub async fn perm_unit_delete(
    Query(q): Query<PermUnitDeleteQuery>,
    LoginIdExtractor(op_id): LoginIdExtractor,
    Component(pool): Component<ConnectPool>,
) -> impl IntoResponse {
    match service::delete_one(&pool, &op_id, q).await {
        Ok(()) => Json(serde_json::json!({})).into_response(),
        Err(e) => e.into_response(),
    }
}

/// `POST /api/portal/v1/perm/unit/delete-batch` — 对齐 `PermUnitController.batchDelete`
#[post("/api/portal/v1/perm/unit/delete-batch")]
pub async fn perm_unit_delete_batch(
    LoginIdExtractor(op_id): LoginIdExtractor,
    Component(pool): Component<ConnectPool>,
    Json(vo): Json<BatchDeleteBody>,
) -> impl IntoResponse {
    match service::batch_delete(&pool, &op_id, vo).await {
        Ok(()) => Json(serde_json::json!({})).into_response(),
        Err(e) => e.into_response(),
    }
}
