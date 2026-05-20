//! 当前登录用户上下文（对齐从网关/Java `UserContext` 取 tenantId）

use summer_sqlx::sqlx;
use summer_sqlx::ConnectPool;

pub async fn tenant_id_for_user(pool: &ConnectPool, user_id: &str) -> anyhow::Result<Option<String>> {
    let row: Option<(String,)> =
        sqlx::query_as(r#"SELECT tenant_id FROM sys_user WHERE id = $1 AND delete_time = 0"#)
            .bind(user_id)
            .fetch_optional(pool)
            .await?;
    Ok(row.map(|r| r.0))
}
