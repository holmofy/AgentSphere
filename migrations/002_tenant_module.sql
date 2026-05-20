-- 模块二：租户删除校验、状态联动所需 `tenant_app`（对齐 Java 表名）

CREATE TABLE IF NOT EXISTS tenant_app (
    id VARCHAR(26) PRIMARY KEY,
    app_id VARCHAR(50) NOT NULL,
    tenant_id VARCHAR(20) NOT NULL,
    org_tree VARCHAR(50) NOT NULL DEFAULT '',
    grant_all SMALLINT NOT NULL DEFAULT 0,
    forbidden SMALLINT NOT NULL DEFAULT 0,
    delete_time BIGINT NOT NULL DEFAULT 0,
    create_time TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    update_time TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    create_user VARCHAR(26) NOT NULL DEFAULT '',
    update_user VARCHAR(26) NOT NULL DEFAULT ''
);

CREATE UNIQUE INDEX IF NOT EXISTS ux_tenant_app_alive
    ON tenant_app (app_id, tenant_id)
    WHERE delete_time = 0;

CREATE INDEX IF NOT EXISTS ix_tenant_app_tenant ON tenant_app (tenant_id);

-- 与 Java `ux_name`（未删除租户名称唯一）等价
CREATE UNIQUE INDEX IF NOT EXISTS ux_tenant_name_cn_alive ON tenant (name_cn) WHERE delete_time = 0;
