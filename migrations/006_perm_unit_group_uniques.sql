-- 对齐 Java `PermUnitGroup` 同级重名校验（DuplicateKeyException →「同一层级的名称不能重复」）
CREATE UNIQUE INDEX IF NOT EXISTS ux_perm_unit_group_tenant_parent_name_alive
    ON perm_unit_group (tenant_id, parent_id, node_name) WHERE delete_time = 0;
