//! AgentSphere — 认证中心 Rust 版（按 Java 模块逐步迁移）
//!
//! 已完成：**模块一 · 门户认证**、**模块二 · 租户管理**、**模块三 · 组织树**、**模块四 · 权限刷新**、**模块五 · 权限单元**、**模块六 · 权限单元分组**

mod app_settings;
mod auth_state;
mod components;
mod config;
mod constants;
mod inner_service;
mod modules;
mod repo;
mod tenant_id;
mod util;

use summer::{auto_config, App};
use summer_sa_token::{SaTokenAuthConfigurator, SaTokenPlugin};
use summer_sqlx::SqlxPlugin;
use summer_web::{WebConfigurator, WebPlugin};

use crate::config::AuthPathConfig;

#[auto_config(WebConfigurator)]
#[tokio::main]
async fn main() {
    App::new()
        .add_plugin(SqlxPlugin)
        .add_plugin(SaTokenPlugin)
        .add_plugin(WebPlugin)
        .sa_token_configure(AuthPathConfig)
        .run()
        .await;
}
