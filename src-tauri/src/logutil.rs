//! Tiny rotating file log under DeskCap data root — for Win/Linux dogfood without a console.

use parking_lot::Mutex;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

static LOG_PATH: Mutex<Option<PathBuf>> = Mutex::new(None);
/// Per-call-site throttle state, keyed by `where_`.
static LAST_LAG_LOG: Mutex<Vec<(String, Instant)>> = Mutex::new(Vec::new());
/// INFO 级节流桶（与 WARN/ERROR 桶分开，避免两类日志互相压制）。
static LAST_INFO_LOG: Mutex<Vec<(String, Instant)>> = Mutex::new(Vec::new());

const LAG_ERROR_MS: u64 = 1000;
const LAG_BUCKETS_MAX: usize = 16;
const MAX_BYTES: u64 = 2 * 1024 * 1024;

pub fn init(data_dir: &std::path::Path) {
    let root = data_dir
        .parent()
        .filter(|p| p.file_name().and_then(|n| n.to_str()) == Some("DeskCap"))
        .map(|p| p.to_path_buf())
        .unwrap_or_else(|| data_dir.to_path_buf());
    let dir = root.join("logs");
    let _ = fs::create_dir_all(&dir);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(&dir, fs::Permissions::from_mode(0o700));
        for p in [dir.join("deskcap.log"), dir.join("deskcap.log.1")] {
            if p.exists() {
                let _ = fs::set_permissions(&p, fs::Permissions::from_mode(0o600));
            }
        }
    }
    *LOG_PATH.lock() = Some(dir.join("deskcap.log"));
    info("DeskCap log ready");
}

pub fn info(msg: &str) {
    write_line("INFO", msg);
}

/// INFO 级按 `key` 节流：每 `min_interval_secs` 最多 1 条。
/// 用于 `wechat pre_send stage=miss` 这类高频「尽力恢复但没命中」的结果：
/// 命中结果仍完整记录，miss 不再刷屏、不反复擦盘。
pub fn info_throttled(key: &str, min_interval_secs: u64, msg: &str) {
    {
        let mut buckets = LAST_INFO_LOG.lock();
        if let Some((_, t)) = buckets.iter().find(|(k, _)| k == key) {
            if t.elapsed() < Duration::from_secs(min_interval_secs) {
                return;
            }
        }
        buckets.retain(|(k, _)| k != key);
        buckets.push((key.to_string(), Instant::now()));
        if buckets.len() > LAG_BUCKETS_MAX {
            let drop = buckets.len() - LAG_BUCKETS_MAX;
            buckets.drain(0..drop);
        }
    }
    info(msg);
}

pub fn warn(msg: &str) {
    write_line("WARN", msg);
}

/// ERROR tier — 用于「不是抖动，是某一步真的阻塞了」的情况（≥1s）。
pub fn error(msg: &str) {
    write_line("ERROR", msg);
}

/// Log only if `elapsed_ms` is high; throttle to ≤1 line / 2s **per call-site** so hooks stay light.
pub fn lag_ms(where_: &str, elapsed_ms: u64) {
    if elapsed_ms < 8 {
        return;
    }
    {
        let mut buckets = LAST_LAG_LOG.lock();
        if let Some((_, t)) = buckets.iter().find(|(k, _)| k == where_) {
            if t.elapsed() < Duration::from_secs(2) {
                return;
            }
        }
        buckets.retain(|(k, _)| k != where_);
        buckets.push((where_.to_string(), Instant::now()));
        if buckets.len() > LAG_BUCKETS_MAX {
            let drop = buckets.len() - LAG_BUCKETS_MAX;
            buckets.drain(0..drop);
        }
    }
    if elapsed_ms >= LAG_ERROR_MS {
        error(&format!("lag {where_}={elapsed_ms}ms"));
    } else {
        warn(&format!("lag {where_}={elapsed_ms}ms"));
    }
}

fn write_line(level: &str, msg: &str) {
    let Some(path) = LOG_PATH.lock().clone() else {
        return;
    };
    let _ = rotate_if_needed(&path);
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let mut opts = OpenOptions::new();
    opts.create(true).append(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600);
    }
    if let Ok(mut f) = opts.open(&path) {
        let _ = writeln!(f, "{ts} {level} {msg}");
    }
}

fn rotate_if_needed(path: &std::path::Path) {
    let Ok(meta) = fs::metadata(path) else {
        return;
    };
    if meta.len() < MAX_BYTES {
        return;
    }
    let bak = path.with_extension("log.1");
    let _ = fs::remove_file(&bak);
    let _ = fs::rename(path, &bak);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn info_throttled_keeps_first_and_drops_burst() {
        let prev = LOG_PATH.lock().clone();
        let dir = std::env::temp_dir().join(format!("deskcap-log-test-{}", std::process::id()));
        let _ = fs::create_dir_all(&dir);
        let data = dir.join("sessions");
        init(&data);
        info_throttled("unit_throttle_k1", 60, "first");
        info_throttled("unit_throttle_k1", 60, "second");
        info_throttled("unit_throttle_k2", 60, "other-bucket");
        let log = data.join("logs/deskcap.log");
        let raw = fs::read_to_string(&log).unwrap_or_default();
        assert_eq!(raw.matches("first").count(), 1);
        assert!(!raw.contains("second"));
        assert!(raw.contains("other-bucket"));
        *LOG_PATH.lock() = prev;
        let _ = fs::remove_dir_all(&dir);
    }
}
