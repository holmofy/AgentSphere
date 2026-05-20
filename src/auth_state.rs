//! 模块一：验证码 / 登录失败计数 / 锁定（Java 版用 Redis；此处为进程内实现，后续可换存储）
//! 模块四：用户权限集合缓存（对齐 `InnerService.refreshUserPerms` → Redis `USER_PERM_CACHE_PREFIX`）

use std::collections::HashSet;
use std::sync::Arc;
use std::time::{Duration, Instant};

use dashmap::DashMap;

use crate::constants::user_perm_cache_key;

#[derive(Clone)]
pub struct AuthState {
    captcha: Arc<DashMap<String, (String, Instant)>>,
    login_fail: Arc<DashMap<String, (u32, Instant)>>,
    lock_until: Arc<DashMap<String, Instant>>,
    /// `(perm_id 集合, 写入时间)` — TTL 与配置 `user.auth.perm_expire_secs` 对齐，在读取时可做失效判断
    user_perm: Arc<DashMap<String, (HashSet<String>, Instant)>>,
}

impl Default for AuthState {
    fn default() -> Self {
        Self {
            captcha: Arc::new(DashMap::new()),
            login_fail: Arc::new(DashMap::new()),
            lock_until: Arc::new(DashMap::new()),
            user_perm: Arc::new(DashMap::new()),
        }
    }
}

impl AuthState {
    const CAPTCHA_TTL: Duration = Duration::from_secs(120);

    pub fn captcha_put(&self, id: impl Into<String>, answer: String) {
        self.captcha.insert(id.into(), (answer, Instant::now()));
    }

    pub fn captcha_peek(&self, id: &str) -> Option<String> {
        self.captcha.get(id).and_then(|e| {
            if e.value().1.elapsed() > Self::CAPTCHA_TTL {
                None
            } else {
                Some(e.value().0.clone())
            }
        })
    }

    pub fn captcha_remove(&self, id: &str) {
        self.captcha.remove(id);
    }

    /// 返回剩余锁定时长（秒）；未锁定返回 0
    pub fn lock_remaining_secs(&self, user_id: &str) -> u64 {
        if let Some(e) = self.lock_until.get(user_id) {
            let until = *e.value();
            if until > Instant::now() {
                return until.duration_since(Instant::now()).as_secs();
            }
            drop(e);
            self.lock_until.remove(user_id);
        }
        0
    }

    pub fn lock_user(&self, user_id: impl Into<String>, d: Duration) {
        self.lock_until.insert(user_id.into(), Instant::now() + d);
    }

    /// 失败计数 +1；超过 max 返回 true（调用方应加锁）
    pub fn record_login_fail(&self, user_id: &str, max: u32, window: Duration) -> bool {
        let now = Instant::now();
        let next = if let Some(r) = self.login_fail.get(user_id) {
            let (c, t) = *r.value();
            if now.duration_since(t) > window {
                (1u32, now)
            } else {
                (c + 1, t)
            }
        } else {
            (1u32, now)
        };
        let hit_max = next.0 >= max;
        self.login_fail.insert(user_id.to_string(), next);
        hit_max
    }

    pub fn clear_login_fail(&self, user_id: &str) {
        self.login_fail.remove(user_id);
    }

    /// 覆盖写入权限缓存（登录成功 / 刷新权限）
    pub fn put_user_perm_cache(
        &self,
        user_id: &str,
        org_id: &str,
        perms: HashSet<String>,
        _ttl: Duration,
    ) {
        let key = user_perm_cache_key(user_id, org_id);
        self.user_perm.insert(key, (perms, Instant::now()));
    }

    /// 登出时按用户关联组织删除缓存（对齐 Java `UserAuthService.logout` 删 Redis key）
    pub fn remove_user_perm_for_orgs(&self, user_id: &str, org_ids: &[String]) {
        for oid in org_ids {
            self.user_perm.remove(&user_perm_cache_key(user_id, oid));
        }
    }
}
