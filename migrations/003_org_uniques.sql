-- 与 Java `org_tree` 唯一约束对齐（同租户、同父级下名称/简称不重复）
CREATE UNIQUE INDEX IF NOT EXISTS ux_org_tree_tenant_parent_name_alive
    ON org_tree (tenant_id, parent_id, node_name) WHERE delete_time = 0;

CREATE UNIQUE INDEX IF NOT EXISTS ux_org_tree_tenant_parent_short_alive
    ON org_tree (tenant_id, parent_id, short_name) WHERE delete_time = 0 AND short_name <> '';
