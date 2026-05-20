-- 模块一：登录鉴权所需最小表结构（对齐 Java portal_auth_center 命名）
-- 后续「租户管理 / 组织树 / 权限」模块会扩展或追加迁移

CREATE EXTENSION IF NOT EXISTS "pgcrypto";

CREATE TABLE IF NOT EXISTS tenant (
    id VARCHAR(20) PRIMARY KEY,
    name_cn VARCHAR(20) NOT NULL,
    short_name VARCHAR(12) NOT NULL DEFAULT '',
    logo VARCHAR(255) NOT NULL DEFAULT '',
    memo VARCHAR(200) NOT NULL DEFAULT '',
    forbidden SMALLINT NOT NULL DEFAULT 0,
    contact_user VARCHAR(20) NOT NULL DEFAULT '',
    contact_phone VARCHAR(20) NOT NULL DEFAULT '',
    admin_id VARCHAR(26) NOT NULL DEFAULT '',
    delete_time BIGINT NOT NULL DEFAULT 0,
    create_user VARCHAR(26) NOT NULL DEFAULT '0',
    update_user VARCHAR(26) NOT NULL DEFAULT '0',
    create_time TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    update_time TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS org_tree (
    id VARCHAR(20) PRIMARY KEY,
    node_name VARCHAR(100) NOT NULL,
    short_name VARCHAR(12) NOT NULL DEFAULT '',
    memo VARCHAR(200) NOT NULL DEFAULT '',
    node_type SMALLINT NOT NULL DEFAULT 1,
    exist_type SMALLINT NOT NULL DEFAULT 0,
    node_category SMALLINT NOT NULL DEFAULT 1,
    parent_id VARCHAR(50) NOT NULL DEFAULT '',
    forbidden SMALLINT NOT NULL DEFAULT 0,
    id_path VARCHAR(768) NOT NULL DEFAULT '',
    show_order INT NOT NULL DEFAULT 0,
    tenant_id VARCHAR(20) NOT NULL,
    relate_id VARCHAR(50),
    delete_time BIGINT NOT NULL DEFAULT 0,
    create_user VARCHAR(26) NOT NULL DEFAULT '0',
    update_user VARCHAR(26) NOT NULL DEFAULT '0',
    create_time TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    update_time TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS ix_org_tree_tenant ON org_tree (tenant_id);
CREATE INDEX IF NOT EXISTS ix_org_tree_id_path ON org_tree (id_path);

CREATE TABLE IF NOT EXISTS sys_user (
    id VARCHAR(26) PRIMARY KEY,
    phone VARCHAR(20) NOT NULL DEFAULT '',
    account VARCHAR(50),
    real_name VARCHAR(20) NOT NULL DEFAULT '',
    passwd VARCHAR(100) NOT NULL DEFAULT '',
    email VARCHAR(200),
    avatar VARCHAR(255) NOT NULL DEFAULT '',
    forbidden SMALLINT NOT NULL DEFAULT 0,
    tenant_id VARCHAR(20) NOT NULL,
    last_login TIMESTAMPTZ,
    delete_time BIGINT NOT NULL DEFAULT 0,
    create_user VARCHAR(26) NOT NULL DEFAULT '0',
    update_user VARCHAR(26) NOT NULL DEFAULT '0',
    create_time TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    update_time TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE UNIQUE INDEX IF NOT EXISTS ux_sys_user_tenant_account
    ON sys_user (account, tenant_id) WHERE delete_time = 0 AND account IS NOT NULL;
CREATE UNIQUE INDEX IF NOT EXISTS ux_sys_user_tenant_phone
    ON sys_user (phone, tenant_id) WHERE delete_time = 0 AND phone <> '';
CREATE UNIQUE INDEX IF NOT EXISTS ux_sys_user_tenant_email
    ON sys_user (email, tenant_id) WHERE delete_time = 0 AND email IS NOT NULL;

CREATE TABLE IF NOT EXISTS user_org (
    id VARCHAR(26) PRIMARY KEY,
    user_id VARCHAR(26) NOT NULL,
    org_id VARCHAR(20) NOT NULL,
    node_id VARCHAR(20) NOT NULL,
    tenant_id VARCHAR(20) NOT NULL,
    main_job SMALLINT NOT NULL DEFAULT 0,
    create_user VARCHAR(26) NOT NULL DEFAULT '0',
    update_user VARCHAR(26) NOT NULL DEFAULT '0',
    create_time TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    update_time TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (user_id, node_id)
);

CREATE INDEX IF NOT EXISTS ix_user_org_user ON user_org (user_id);

-- 种子数据：租户 / 组织 / 用户（密码明文 admin123，bcrypt 由 htpasswd 生成）
-- htpasswd -nbBC 10 _u admin123
INSERT INTO tenant (id, name_cn, short_name, forbidden, admin_id)
VALUES ('tid0000000000000001', '演示租户', 'demo', 0, '01ARZ3NDEKTSV4RRFFQ69G5FAV')
ON CONFLICT (id) DO NOTHING;

INSERT INTO org_tree (id, node_name, parent_id, id_path, tenant_id, forbidden, delete_time)
VALUES ('org0000000000000001', '根组织', '', '/org0000000000000001/', 'tid0000000000000001', 0, 0)
ON CONFLICT (id) DO NOTHING;

INSERT INTO sys_user (id, phone, account, real_name, passwd, tenant_id, forbidden, delete_time)
VALUES (
    '01ARZ3NDEKTSV4RRFFQ69G5FAV',
    '13800000000',
    'admin',
    '管理员',
    '$2y$10$FbrGxamfST6THJjJTEuOdO6tpj3w5oGPfydnMXGYoEV1rgrtg55kW',
    'tid0000000000000001',
    0,
    0
)
ON CONFLICT (id) DO NOTHING;

INSERT INTO user_org (id, user_id, org_id, node_id, tenant_id, main_job)
VALUES (
    '01BRZ3NDEKTSV4RRFFQ69G5FAV',
    '01ARZ3NDEKTSV4RRFFQ69G5FAV',
    'org0000000000000001',
    'org0000000000000001',
    'tid0000000000000001',
    1
)
ON CONFLICT (user_id, node_id) DO NOTHING;
