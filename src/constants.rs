//! 与 Java `GatewayConstants` / `G` 对齐的常量

pub const SESSION_TENANT_ID: &str = "tenantId";
pub const SESSION_ORG_ID: &str = "orgId";
pub const SESSION_USER_NAME: &str = "userName";

/// 对齐 `G.DEFAULT_TENANT`
pub const DEFAULT_TENANT: &str = "0";

/// 对齐 `G.ID_PATH_SPLITTER`
pub const ID_PATH_SPLITTER: &str = "/";

/// 对齐 `OrgTree.ORG_ID_TEMPLATE`：`%s-ORG-%06d`
pub fn org_id(tenant_id: &str, seq: i32) -> String {
    format!("{tenant_id}-ORG-{seq:06}")
}

/// 对齐 `OrgTree.DEPT_ID_TEMPLATE`：`%s-DEP-%06d`
pub fn dept_id(tenant_id: &str, seq: i32) -> String {
    format!("{tenant_id}-DEP-{seq:06}")
}

/// 对齐 `PermUnit.ROLE_ID_TEMPLATE`：`%s-ROLE-%06d`
pub fn perm_role_id(tenant_id: &str, seq: i32) -> String {
    format!("{tenant_id}-ROLE-{seq:06}")
}

/// 对齐 `PermUnitGroup.RBAC_ID_TEMPLATE`
pub fn perm_role_group_id(tenant_id: &str, seq: i32) -> String {
    format!("{tenant_id}-ROLEGRP-{seq:06}")
}

/// 对齐 `PermUnitGroup.ABAC_ID_TEMPLATE`
pub fn perm_policy_group_id(tenant_id: &str, seq: i32) -> String {
    format!("{tenant_id}-POLICYGRP-{seq:06}")
}

/// 对齐 `G.PHONE_PATTERN`（不含国际前缀的宽松校验：1 开头 11 位）
pub static PHONE_RE: &str = r"^(?:\+?86)?1[3-9]\d{9}$";

/// 对齐 `GatewayConstants.USER_PERM_CACHE_PREFIX`：`portal:auth:user:perm:%s:%s`
#[inline]
pub fn user_perm_cache_key(user_id: &str, org_id: &str) -> String {
    format!("portal:auth:user:perm:{user_id}:{org_id}")
}
