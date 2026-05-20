use summer_sa_token::LoginIdExtractor;
use summer_sqlx::ConnectPool;
use summer_web::axum::extract::{Path, Query};
use summer_web::axum::http::StatusCode;
use summer_web::axum::response::IntoResponse;
use summer_web::extractor::{Component, Json};
use summer_web::{get, post, put};

use crate::modules::org::dto::NodeMoveBody;
use crate::modules::perm_group::dto::{
    PermGroupDeleteQuery, PermUnitGroupChildQuery, PermUnitGroupCreateBody, PermUnitGroupTreeQuery,
    PermUnitGroupUpsertBody,
};
use crate::modules::perm_group::service;

/// `GET /api/portal/v1/perm/group/node/{id}` — 对齐 `PermUnitGroupController.getById`
#[get("/api/portal/v1/perm/group/node/{id}")]
pub async fn perm_group_get(
    Path(id): Path<String>,
    LoginIdExtractor(op_id): LoginIdExtractor,
    Component(pool): Component<ConnectPool>,
) -> impl IntoResponse {
    match service::get_detail(&pool, &op_id, &id).await {
        Ok(Some(d)) => Json(d).into_response(),
        Ok(None) => StatusCode::NOT_FOUND.into_response(),
        Err(e) => e.into_response(),
    }
}

/// `GET /api/portal/v1/perm/group/tree` — 对齐 `PermUnitGroupController.getTree`
#[get("/api/portal/v1/perm/group/tree")]
pub async fn perm_group_tree(
    Query(q): Query<PermUnitGroupTreeQuery>,
    LoginIdExtractor(op_id): LoginIdExtractor,
    Component(pool): Component<ConnectPool>,
) -> impl IntoResponse {
    match service::tree(&pool, &op_id, q).await {
        Ok(t) => Json(t).into_response(),
        Err(e) => e.into_response(),
    }
}

/// `GET /api/portal/v1/perm/group/child` — 对齐 `PermUnitGroupController.getDirectChildren`
#[get("/api/portal/v1/perm/group/child")]
pub async fn perm_group_child(
    Query(q): Query<PermUnitGroupChildQuery>,
    LoginIdExtractor(op_id): LoginIdExtractor,
    Component(pool): Component<ConnectPool>,
) -> impl IntoResponse {
    match service::list_direct_children(&pool, &op_id, q).await {
        Ok(rows) => Json(rows).into_response(),
        Err(e) => e.into_response(),
    }
}

/// `POST /api/portal/v1/perm/group` — 对齐 `PermUnitGroupController.create`
#[post("/api/portal/v1/perm/group")]
pub async fn perm_group_create(
    LoginIdExtractor(op_id): LoginIdExtractor,
    Component(pool): Component<ConnectPool>,
    Json(vo): Json<PermUnitGroupCreateBody>,
) -> impl IntoResponse {
    match service::create(&pool, &op_id, vo).await {
        Ok(row) => Json(row).into_response(),
        Err(e) => e.into_response(),
    }
}

/// `PUT /api/portal/v1/perm/group/{id}` — 对齐 `PermUnitGroupController.update`
#[put("/api/portal/v1/perm/group/{id}")]
pub async fn perm_group_update(
    Path(id): Path<String>,
    LoginIdExtractor(op_id): LoginIdExtractor,
    Component(pool): Component<ConnectPool>,
    Json(vo): Json<PermUnitGroupUpsertBody>,
) -> impl IntoResponse {
    match service::update(&pool, &id, &op_id, vo).await {
        Ok(row) => Json(row).into_response(),
        Err(e) => e.into_response(),
    }
}

/// `PUT /api/portal/v1/perm/group/move` — 对齐 `PermUnitGroupController.move`
#[put("/api/portal/v1/perm/group/move")]
pub async fn perm_group_move(
    LoginIdExtractor(op_id): LoginIdExtractor,
    Component(pool): Component<ConnectPool>,
    Json(vo): Json<NodeMoveBody>,
) -> impl IntoResponse {
    match service::move_node(&pool, &op_id, vo).await {
        Ok(()) => Json(serde_json::json!({})).into_response(),
        Err(e) => e.into_response(),
    }
}

/// `POST /api/portal/v1/perm/group/delete` — 对齐 `PermUnitGroupController.delete`
#[post("/api/portal/v1/perm/group/delete")]
pub async fn perm_group_delete(
    Query(q): Query<PermGroupDeleteQuery>,
    LoginIdExtractor(op_id): LoginIdExtractor,
    Component(pool): Component<ConnectPool>,
) -> impl IntoResponse {
    match service::delete(&pool, &op_id, q).await {
        Ok(()) => Json(serde_json::json!({})).into_response(),
        Err(e) => e.into_response(),
    }
}
