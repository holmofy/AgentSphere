-- 权限刷新所需核心表（对齐 Java `InnerService.refreshUserPerms` 依赖的表）
-- 管理端 CRUD（PermUnit*Controller）后续迁移时可再补字段/索引

CREATE TABLE IF NOT EXISTS app (
    id VARCHAR(26) PRIMARY KEY,
    name_cn VARCHAR(100) NOT NULL DEFAULT '',
    memo VARCHAR(500) NOT NULL DEFAULT '',
    icon VARCHAR(255) NOT NULL DEFAULT '',
    app_type SMALLINT NOT NULL DEFAULT 0,
    app_url VARCHAR(500) NOT NULL DEFAULT '',
    show_order INT NOT NULL DEFAULT 0,
    delete_time BIGINT NOT NULL DEFAULT 0,
    create_time TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    update_time TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    create_user VARCHAR(26) NOT NULL DEFAULT '0',
    update_user VARCHAR(26) NOT NULL DEFAULT '0'
);

CREATE TABLE IF NOT EXISTS resource_perm (
    id VARCHAR(26) PRIMARY KEY,
    app_id VARCHAR(26) NOT NULL,
    res_id VARCHAR(26) NOT NULL DEFAULT '',
    perm_name VARCHAR(100) NOT NULL DEFAULT '',
    perm_code VARCHAR(100) NOT NULL DEFAULT '',
    create_time TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    update_time TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    create_user VARCHAR(26) NOT NULL DEFAULT '0',
    update_user VARCHAR(26) NOT NULL DEFAULT '0'
);

CREATE INDEX IF NOT EXISTS ix_resource_perm_app_id ON resource_perm (app_id);

CREATE TABLE IF NOT EXISTS tenant_app (
    id VARCHAR(26) PRIMARY KEY,
    app_id VARCHAR(26) NOT NULL,
    tenant_id VARCHAR(20) NOT NULL,
    grant_all SMALLINT NOT NULL DEFAULT 0,
    org_tree VARCHAR(50) NOT NULL DEFAULT '',
    forbidden SMALLINT NOT NULL DEFAULT 0,
    delete_time BIGINT NOT NULL DEFAULT 0,
    create_time TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    update_time TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    create_user VARCHAR(26) NOT NULL DEFAULT '0',
    update_user VARCHAR(26) NOT NULL DEFAULT '0',
    UNIQUE (tenant_id, app_id)
);

CREATE INDEX IF NOT EXISTS ix_tenant_app_tenant ON tenant_app (tenant_id);

CREATE TABLE IF NOT EXISTS tenant_app_resource (
    id VARCHAR(26) PRIMARY KEY,
    tenant_id VARCHAR(20) NOT NULL,
    app_id VARCHAR(26) NOT NULL,
    perm_id VARCHAR(26) NOT NULL,
    create_time TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    update_time TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    create_user VARCHAR(26) NOT NULL DEFAULT '0',
    update_user VARCHAR(26) NOT NULL DEFAULT '0'
);

CREATE INDEX IF NOT EXISTS ix_tenant_app_resource_tenant ON tenant_app_resource (tenant_id);

CREATE TABLE IF NOT EXISTS perm_unit (
    id VARCHAR(26) PRIMARY KEY,
    tenant_id VARCHAR(20) NOT NULL,
    name_cn VARCHAR(100) NOT NULL DEFAULT '',
    forbidden SMALLINT NOT NULL DEFAULT 0,
    create_time TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    update_time TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    create_user VARCHAR(26) NOT NULL DEFAULT '0',
    update_user VARCHAR(26) NOT NULL DEFAULT '0'
);

CREATE INDEX IF NOT EXISTS ix_perm_unit_tenant ON perm_unit (tenant_id);

CREATE TABLE IF NOT EXISTS perm_unit_resource (
    id VARCHAR(26) PRIMARY KEY,
    unit_id VARCHAR(26) NOT NULL,
    app_id VARCHAR(26) NOT NULL,
    perm_id VARCHAR(26) NOT NULL,
    tenant_id VARCHAR(20) NOT NULL,
    create_time TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    update_time TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    create_user VARCHAR(26) NOT NULL DEFAULT '0',
    update_user VARCHAR(26) NOT NULL DEFAULT '0'
);

CREATE INDEX IF NOT EXISTS ix_perm_unit_resource_unit ON perm_unit_resource (unit_id);

CREATE TABLE IF NOT EXISTS perm_unit_user (
    id VARCHAR(26) PRIMARY KEY,
    unit_id VARCHAR(26) NOT NULL,
    user_id VARCHAR(26) NOT NULL,
    org_id VARCHAR(50) NOT NULL,
    tenant_id VARCHAR(20) NOT NULL,
    forbidden SMALLINT NOT NULL DEFAULT 0,
    create_time TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    update_time TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    create_user VARCHAR(26) NOT NULL DEFAULT '0',
    update_user VARCHAR(26) NOT NULL DEFAULT '0'
);

CREATE INDEX IF NOT EXISTS ix_perm_unit_user_user ON perm_unit_user (user_id);
CREATE INDEX IF NOT EXISTS ix_perm_unit_user_tenant ON perm_unit_user (tenant_id);
