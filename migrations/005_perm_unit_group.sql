-- 权限单元分组 + 扩展 `perm_unit`（对齐 Java `PermUnit` / `PermUnitGroup` / `PermUnitMapper.xml`）

CREATE TABLE IF NOT EXISTS perm_unit_group (
    id VARCHAR(50) PRIMARY KEY,
    node_name VARCHAR(100) NOT NULL DEFAULT '',
    memo VARCHAR(200) NOT NULL DEFAULT '',
    parent_id VARCHAR(50) NOT NULL DEFAULT '',
    id_path VARCHAR(768) NOT NULL DEFAULT '',
    show_order INT NOT NULL DEFAULT 0,
    tenant_id VARCHAR(20) NOT NULL,
    delete_time BIGINT NOT NULL DEFAULT 0,
    create_time TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    update_time TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    create_user VARCHAR(26) NOT NULL DEFAULT '0',
    update_user VARCHAR(26) NOT NULL DEFAULT '0'
);

CREATE INDEX IF NOT EXISTS ix_perm_unit_group_tenant ON perm_unit_group (tenant_id);
CREATE INDEX IF NOT EXISTS ix_perm_unit_group_id_path ON perm_unit_group (id_path);

-- 扩展 004 中的 perm_unit
ALTER TABLE perm_unit ADD COLUMN IF NOT EXISTS policy_model SMALLINT NOT NULL DEFAULT 0;
ALTER TABLE perm_unit ADD COLUMN IF NOT EXISTS belong_to VARCHAR(50) NOT NULL DEFAULT '';
ALTER TABLE perm_unit ADD COLUMN IF NOT EXISTS memo VARCHAR(200) NOT NULL DEFAULT '';
ALTER TABLE perm_unit ADD COLUMN IF NOT EXISTS delete_time BIGINT NOT NULL DEFAULT 0;

-- 同租户、同分组、同名且未删除时唯一（对齐「同一分组下名称不能重复」）
CREATE UNIQUE INDEX IF NOT EXISTS ux_perm_unit_tenant_belong_name_alive
    ON perm_unit (tenant_id, belong_to, name_cn) WHERE delete_time = 0;
