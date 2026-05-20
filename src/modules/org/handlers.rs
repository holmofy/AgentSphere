use summer_sa_token::LoginIdExtractor;
use summer_sqlx::ConnectPool;
use summer_web::axum::extract::{Path, Query};
use summer_web::axum::response::IntoResponse;
use summer_web::extractor::{Component, Json};
use summer_web::{get, post, put};

use crate::modules::org::dto::{
    DeleteOrgQuery, NodeMoveBody, OrgChildQuery, OrgNodeQuery, OrgSwitchBody, OrgTreeCreateBody,
    OrgTreeUpdateBody,
};
use crate::modules::org::service;

/// `GET /api/portal/v1/org/node/{id}` — 对齐 `OrgTreeController.getById`
#[get("/api/portal/v1/org/node/{id}")]
pub async fn org_get_by_id(
    Path(id): Path<String>,
    LoginIdExtractor(op_id): LoginIdExtractor,
    Component(pool): Component<ConnectPool>,
) -> impl IntoResponse {
    match service::get_by_id(&pool, &op_id, &id).await {
        Ok(row) => Json(row).into_response(),
        Err(e) => e.into_response(),
    }
}

/// `GET /api/portal/v1/org/tree` — 对齐 `OrgTreeController.getTree`
#[get("/api/portal/v1/org/tree")]
pub async fn org_tree(
    Query(vo): Query<OrgNodeQuery>,
    LoginIdExtractor(op_id): LoginIdExtractor,
    Component(pool): Component<ConnectPool>,
) -> impl IntoResponse {
    match service::tree(&pool, &op_id, vo).await {
        Ok(t) => Json(t).into_response(),
        Err(e) => e.into_response(),
    }
}

/// `GET /api/portal/v1/org/list` — 对齐 `OrgTreeController.list`
#[get("/api/portal/v1/org/list")]
pub async fn org_list(
    Query(vo): Query<OrgNodeQuery>,
    LoginIdExtractor(op_id): LoginIdExtractor,
    Component(pool): Component<ConnectPool>,
) -> impl IntoResponse {
    match service::list_flat(&pool, &op_id, vo).await {
        Ok(rows) => Json(rows).into_response(),
        Err(e) => e.into_response(),
    }
}

/// `GET /api/portal/v1/org/child` — 对齐 `OrgTreeController.getDirectChildren`
#[get("/api/portal/v1/org/child")]
pub async fn org_child(
    Query(q): Query<OrgChildQuery>,
    LoginIdExtractor(op_id): LoginIdExtractor,
    Component(pool): Component<ConnectPool>,
) -> impl IntoResponse {
    match service::list_direct_children(&pool, &op_id, q).await {
        Ok(rows) => Json(rows).into_response(),
        Err(e) => e.into_response(),
    }
}

/// `POST /api/portal/v1/org/node` — 对齐 `OrgTreeController.create`
#[post("/api/portal/v1/org/node")]
pub async fn org_create(
    LoginIdExtractor(op_id): LoginIdExtractor,
    Component(pool): Component<ConnectPool>,
    Json(vo): Json<OrgTreeCreateBody>,
) -> impl IntoResponse {
    match service::create(&pool, &op_id, vo).await {
        Ok(row) => Json(row).into_response(),
        Err(e) => e.into_response(),
    }
}

/// `PUT /api/portal/v1/org/node/{id}` — 对齐 `OrgTreeController.update`
#[put("/api/portal/v1/org/node/{id}")]
pub async fn org_update(
    Path(id): Path<String>,
    LoginIdExtractor(op_id): LoginIdExtractor,
    Component(pool): Component<ConnectPool>,
    Json(vo): Json<OrgTreeUpdateBody>,
) -> impl IntoResponse {
    match service::update(&pool, &id, &op_id, vo).await {
        Ok(row) => Json(row).into_response(),
        Err(e) => e.into_response(),
    }
}

/// `POST /api/portal/v1/org/node/status` — 对齐 `OrgTreeController.switchStatus`
#[post("/api/portal/v1/org/node/status")]
pub async fn org_switch_status(
    LoginIdExtractor(op_id): LoginIdExtractor,
    Component(pool): Component<ConnectPool>,
    Json(vo): Json<OrgSwitchBody>,
) -> impl IntoResponse {
    match service::switch_status(&pool, &op_id, vo).await {
        Ok(()) => Json(serde_json::json!({})).into_response(),
        Err(e) => e.into_response(),
    }
}

/// `PUT /api/portal/v1/org/node/move` — 对齐 `OrgTreeController.move`
#[put("/api/portal/v1/org/node/move")]
pub async fn org_move(
    LoginIdExtractor(op_id): LoginIdExtractor,
    Component(pool): Component<ConnectPool>,
    Json(vo): Json<NodeMoveBody>,
) -> impl IntoResponse {
    match service::move_node(&pool, &op_id, vo).await {
        Ok(()) => Json(serde_json::json!({})).into_response(),
        Err(e) => e.into_response(),
    }
}

/// `POST /api/portal/v1/org/node/delete` — 对齐 `OrgTreeController.delete`（`id` 为 query）
#[post("/api/portal/v1/org/node/delete")]
pub async fn org_delete(
    Query(q): Query<DeleteOrgQuery>,
    LoginIdExtractor(op_id): LoginIdExtractor,
    Component(pool): Component<ConnectPool>,
) -> impl IntoResponse {
    match service::delete(&pool, &op_id, q).await {
        Ok(()) => Json(serde_json::json!({})).into_response(),
        Err(e) => e.into_response(),
    }
}
