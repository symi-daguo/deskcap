//! Secret redaction for commercial-safe capture + agent hygiene.

use regex::Regex;
use std::sync::OnceLock;

/// Redact credentials / tokens in plain text. Returns (text, did_redact).
pub fn redact_secrets(input: &str) -> (String, bool) {
    if input.is_empty() {
        return (String::new(), false);
    }
    let mut out = input.to_string();
    let mut changed = false;
    for re in secret_patterns() {
        if re.is_match(&out) {
            out = re.replace_all(&out, "[REDACTED]").into_owned();
            changed = true;
        }
    }
    (out, changed)
}

fn secret_patterns() -> &'static [Regex] {
    static PATS: OnceLock<Vec<Regex>> = OnceLock::new();
    PATS.get_or_init(|| {
        let raw = [
            // DeskCap / generic bearer
            r"(?i)\bdc_[a-f0-9]{16,}\b",
            r"(?i)\bBearer\s+[A-Za-z0-9\-._~+/]+=*",
            // Cloud / SaaS tokens
            r"\bsk-[A-Za-z0-9]{16,}\b",
            r"\bghp_[A-Za-z0-9]{20,}\b",
            r"\bgho_[A-Za-z0-9]{20,}\b",
            r"\bxox[baprs]-[A-Za-z0-9-]{10,}\b",
            r"\bAKIA[0-9A-Z]{12,}\b",
            // Key-value style
            r"(?i)\b(api[_-]?key|access[_-]?token|refresh[_-]?token|client[_-]?secret|secret[_-]?key|auth[_-]?token)\s*[:=]\s*\S+",
            r"(?i)\b(password|passwd|pwd|口令|密码)\s*[:=：]\s*\S+",
            // PEM blocks
            r"-----BEGIN [A-Z0-9 ]*PRIVATE KEY-----[\s\S]*?-----END [A-Z0-9 ]*PRIVATE KEY-----",
            r"-----BEGIN OPENSSH PRIVATE KEY-----[\s\S]*?-----END OPENSSH PRIVATE KEY-----",
        ];
        raw.iter()
            .filter_map(|p| Regex::new(p).ok())
            .collect()
    })
}

/// Agent HTTP API 输出层脱敏版本与规则清单（随响应 `privacy` 字段一并返回，让调用方看得见）。
pub const AGENT_REDACTION_VERSION: &str = "secrets+pii_v1";

pub fn agent_redaction_rules() -> [&'static str; 9] {
    [
        "api_token/bearer (dc_*, Bearer *)",
        "api/cloud keys (sk-*, ghp_*, gho_*, xox*, AKIA*)",
        "kv secrets (api_key/token/client_secret/password/密码/口令)",
        "private_key PEM blocks",
        "cn_mobile_phone (1[3-9]xxxxxxxxx -> [手机号])",
        "cn_id_card (18位 -> [身份证])",
        "bank_card (16-19位且过 Luhn 校验 -> [银行卡])",
        "local_absolute_paths (HTTP 路径字段只给文件名，不返回 /Users 绝对路径)",
        "agent_second_pass_required (Agent 入库前仍须按 Skill 做二次脱敏)",
    ]
}

fn luhn_ok(digits: &str) -> bool {
    let bytes: Vec<u32> = digits.bytes().filter(|b| b.is_ascii_digit()).map(|b| (b - b'0') as u32).collect();
    if bytes.len() < 16 || bytes.len() > 19 {
        return false;
    }
    let mut sum = 0u32;
    for (i, &d) in bytes.iter().rev().enumerate() {
        if i % 2 == 1 {
            let v = d * 2;
            sum += if v > 9 { v - 9 } else { v };
        } else {
            sum += d;
        }
    }
    sum % 10 == 0
}

fn pii_patterns() -> &'static [(Regex, &'static str)] {
    static PATS: OnceLock<Vec<(Regex, &'static str)>> = OnceLock::new();
    PATS.get_or_init(|| {
        vec![
            (Regex::new(r"\b1[3-9][0-9]{9}\b").unwrap(), "[手机号]"),
            (Regex::new(r"\b[0-9]{17}[0-9Xx]\b").unwrap(), "[身份证]"),
        ]
    })
}

/// 面向局域网 Agent 的 HTTP 响应脱敏：先做密钥脱敏，再脱手机号 / 身份证 / Luhn 银行卡。
/// 本地原始日账已做过密钥脱敏；此函数在 API 出口再兜一层 PII，避免历史/剪贴板里的敏感号码直接发给 Agent。
pub fn redact_for_agent(input: &str) -> (String, bool) {
    if input.is_empty() {
        return (String::new(), false);
    }
    let (mut out, mut changed) = redact_secrets(input);
    for (re, repl) in pii_patterns() {
        if re.is_match(&out) {
            out = re.replace_all(&out, *repl).into_owned();
            changed = true;
        }
    }
    { let re = init_card_re();
        if re.is_match(&out) {
            let next = re
                .replace_all(&out, |caps: &regex::Captures| {
                    let m = caps.get(0).map(|m| m.as_str()).unwrap_or("");
                    if luhn_ok(m) { "[银行卡]".to_string() } else { m.to_string() }
                })
                .into_owned();
            if next != out {
                out = next;
                changed = true;
            }
        }
    }
    (out, changed)
}

static CARD_RE: OnceLock<Regex> = OnceLock::new();
fn init_card_re() -> &'static Regex {
    CARD_RE.get_or_init(|| Regex::new(r"\b[0-9]{16,19}\b").unwrap())
}



#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redacts_deskcap_token() {
        let (t, ok) = redact_secrets("token=dc_3d8c014210524b57bf99a543d0e067da ok");
        assert!(ok);
        assert!(t.contains("[REDACTED]"));
        assert!(!t.contains("dc_3d8c"));
    }

    #[test]
    fn keeps_normal_prose() {
        let (t, ok) = redact_secrets("我们讨论一下 token 这个词怎么翻译");
        assert!(!ok);
        assert!(t.contains("token"));
    }

    #[test]
    fn redacts_password_kv() {
        let (t, ok) = redact_secrets("password: hunter2\n下一条");
        assert!(ok);
        assert!(t.contains("[REDACTED]"));
        assert!(!t.contains("hunter2"));
    }

    #[test]
    fn redact_agent_pii_and_luhn_card() {
        let (t, ok) = redact_for_agent("联系 13812345678 身份证 11010119900307777X 卡号 4111111111111111 普通长数字 1234567812345678");
        assert!(ok);
        assert!(!t.contains("13812345678"), "手机号未脱敏: {t}");
        assert!(t.contains("[手机号]"));
        assert!(!t.contains("11010119900307777X"), "身份证未脱敏: {t}");
        assert!(t.contains("[身份证]"));
        assert!(t.contains("[银行卡]"), "Luhn 测试卡未脱敏: {t}");
        assert!(t.contains("1234567812345678"), "非 Luhn 长数字不应误脱: {t}");
    }

    #[test]
    fn luhn_sanity() {
        assert!(luhn_ok("4111111111111111"));
        assert!(!luhn_ok("1234567812345678"));
    }
}
