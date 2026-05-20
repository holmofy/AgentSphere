//! 对齐 Java `TenantIdUtils.convertToTitle`

use crate::constants::DEFAULT_TENANT;

/// `n` 为「下一个序号」：已有 `count` 个未删除租户时传入 `count + 1`
pub fn convert_to_title(n: i64) -> String {
    if n == 1 {
        return DEFAULT_TENANT.to_string();
    }
    let mut n = n - 1;
    let mut col = String::new();
    while n > 0 {
        n -= 1;
        let c = (b'A' + (n % 26) as u8) as char;
        col.push(c);
        n /= 26;
    }
    col.chars().rev().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_java_samples() {
        assert_eq!(convert_to_title(1), "0");
        assert_eq!(convert_to_title(2), "A");
        assert_eq!(convert_to_title(3), "B");
    }
}
