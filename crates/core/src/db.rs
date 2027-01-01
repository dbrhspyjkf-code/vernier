//! SQLite 历史行情数据库（bundled SQLite，WAL）。
//!
//! 表结构：
//! - `bars`：全市场日/周/月 K 线（OHLC、成交量、成交额、换手率、涨跌幅、振幅、量比）
//! - `bar_series`：每只股票每周期的更新时间/最新日期/根数，用于缓存新鲜度判断
//! - `cache_entries`：F10、全市场快照等行情附加数据的持久化缓存
//! - `sync_meta`：全市场历史同步状态
//!
//! 所有 K 线读写均走参数化预编译语句与事务；数据目录为 `data/vernier.db`。

use crate::domain::{Bar, PitFinancial};
use rusqlite::{params, Connection, OptionalExtension};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct DbStats {
    pub stock_count: usize,
    pub daily_bars: u64,
    pub total_bars: u64,
    pub earliest: String,
    pub latest: String,
    pub size_bytes: u64,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct HistorySyncStatus {
    pub running: bool,
    pub total: usize,
    pub done: usize,
    pub ok: usize,
    pub failed: usize,
    pub updated_at: String,
    pub message: String,
    pub history_days: u32,
    pub stock_count: usize,
    pub daily_bars: u64,
    pub earliest: String,
    pub latest: String,
    pub size_bytes: u64,
    pub db_path: String,
}

#[derive(Clone, Debug, Default)]
pub struct SeriesMeta {
    pub updated_ts: i64,
    pub latest_date: String,
    pub bar_count: usize,
    pub source: String,
}

pub struct MarketDb {
    conn: Mutex<Connection>,
    path: PathBuf,
}

fn err(e: impl std::fmt::Display) -> String {
    format!("SQLite: {e}")
}

fn finite(v: f64) -> f64 {
    if v.is_finite() { v } else { 0.0 }
}

impl MarketDb {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, String> {
        let path = path.as_ref().to_path_buf();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("创建数据目录失败：{e}"))?;
        }
        let conn = Connection::open(&path).map_err(err)?;
        let db = Self::init(conn, path)?;
        Ok(db)
    }

    pub fn open_in_memory() -> Result<Self, String> {
        let conn = Connection::open_in_memory().map_err(err)?;
        Self::init(conn, PathBuf::from(":memory:"))
    }

    fn init(conn: Connection, path: PathBuf) -> Result<Self, String> {
        conn.busy_timeout(std::time::Duration::from_secs(10)).map_err(err)?;
        conn.execute_batch(
            "PRAGMA journal_mode=WAL;
             PRAGMA synchronous=NORMAL;
             PRAGMA temp_store=MEMORY;
             PRAGMA foreign_keys=ON;
             CREATE TABLE IF NOT EXISTS bars (
                 symbol TEXT NOT NULL,
                 period TEXT NOT NULL,
                 trade_date TEXT NOT NULL,
                 open REAL NOT NULL,
                 high REAL NOT NULL,
                 low REAL NOT NULL,
                 close REAL NOT NULL,
                 volume REAL NOT NULL DEFAULT 0,
                 amount REAL NOT NULL DEFAULT 0,
                 turnover REAL NOT NULL DEFAULT 0,
                 change_pct REAL NOT NULL DEFAULT 0,
                 amplitude REAL NOT NULL DEFAULT 0,
                 volume_ratio REAL NOT NULL DEFAULT 0,
                 source TEXT NOT NULL DEFAULT '',
                 updated_at TEXT NOT NULL,
                 PRIMARY KEY (symbol, period, trade_date)
             ) WITHOUT ROWID;
             CREATE INDEX IF NOT EXISTS idx_bars_period_date ON bars(period, trade_date);
             CREATE TABLE IF NOT EXISTS bar_series (
                 symbol TEXT NOT NULL,
                 period TEXT NOT NULL,
                 updated_ts INTEGER NOT NULL,
                 updated_at TEXT NOT NULL,
                 latest_date TEXT NOT NULL DEFAULT '',
                 bar_count INTEGER NOT NULL DEFAULT 0,
                 source TEXT NOT NULL DEFAULT '',
                 PRIMARY KEY (symbol, period)
             ) WITHOUT ROWID;
             CREATE TABLE IF NOT EXISTS cache_entries (
                 cache_key TEXT PRIMARY KEY,
                 ts INTEGER NOT NULL,
                 data TEXT NOT NULL
             ) WITHOUT ROWID;
             CREATE TABLE IF NOT EXISTS sync_meta (
                 key TEXT PRIMARY KEY,
                 value TEXT NOT NULL
             ) WITHOUT ROWID;
             CREATE TABLE IF NOT EXISTS financial_reports (
                 symbol TEXT NOT NULL,
                 report_date TEXT NOT NULL,
                 notice_date TEXT NOT NULL,
                 report_type TEXT NOT NULL DEFAULT '',
                 data TEXT NOT NULL,
                 fetched_at TEXT NOT NULL,
                 PRIMARY KEY (symbol, report_date)
             ) WITHOUT ROWID;
             CREATE INDEX IF NOT EXISTS idx_fin_notice ON financial_reports(symbol, notice_date);",
        )
        .map_err(err)?;
        Ok(Self { conn: Mutex::new(conn), path })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Connection> {
        self.conn.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// 写入一段按日期升序的 K 线（同键覆盖，适合盘中更新最新 bar）。
    pub fn upsert_bars(&self, symbol: &str, period: &str, bars: &[Bar], source: &str) -> Result<usize, String> {
        if bars.is_empty() {
            return Ok(0);
        }
        let now = crate::util::now_ts();
        let now_text = crate::util::now_str();
        let mut conn = self.lock();
        let tx = conn.transaction().map_err(err)?;
        let mut latest_date = String::new();
        {
            let mut stmt = tx
                .prepare_cached(
                    "INSERT INTO bars(
                        symbol, period, trade_date, open, high, low, close,
                        volume, amount, turnover, change_pct, amplitude, volume_ratio, source, updated_at
                     ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15)
                     ON CONFLICT(symbol, period, trade_date) DO UPDATE SET
                        open=excluded.open, high=excluded.high, low=excluded.low, close=excluded.close,
                        volume=excluded.volume, amount=excluded.amount, turnover=excluded.turnover,
                        change_pct=excluded.change_pct, amplitude=excluded.amplitude,
                        volume_ratio=excluded.volume_ratio, source=excluded.source, updated_at=excluded.updated_at",
                )
                .map_err(err)?;
            for b in bars {
                if latest_date.is_empty() || b.date > latest_date {
                    latest_date = b.date.clone();
                }
                stmt.execute(params![
                    symbol,
                    period,
                    b.date,
                    finite(b.open),
                    finite(b.high),
                    finite(b.low),
                    finite(b.close),
                    finite(b.volume),
                    finite(b.amount),
                    finite(b.turnover),
                    finite(b.change_pct),
                    finite(b.amplitude),
                    finite(b.volume_ratio),
                    source,
                    now_text
                ])
                .map_err(err)?;
            }
        }
        let count: i64 = tx
            .query_row(
                "SELECT COUNT(*) FROM bars WHERE symbol=?1 AND period=?2",
                params![symbol, period],
                |r| r.get(0),
            )
            .map_err(err)?;
        let latest: String = tx
            .query_row(
                "SELECT COALESCE(MAX(trade_date), '') FROM bars WHERE symbol=?1 AND period=?2",
                params![symbol, period],
                |r| r.get(0),
            )
            .map_err(err)?;
        tx.execute(
            "INSERT INTO bar_series(symbol, period, updated_ts, updated_at, latest_date, bar_count, source)
             VALUES (?1,?2,?3,?4,?5,?6,?7)
             ON CONFLICT(symbol, period) DO UPDATE SET
                updated_ts=excluded.updated_ts, updated_at=excluded.updated_at,
                latest_date=excluded.latest_date, bar_count=excluded.bar_count, source=excluded.source",
            params![symbol, period, now, now_text, latest, count, source],
        )
        .map_err(err)?;
        tx.commit().map_err(err)?;
        Ok(bars.len())
    }

    /// 读取某只股票某周期最近 `limit` 根 K 线（按日期升序）。
    pub fn load_bars(&self, symbol: &str, period: &str, limit: usize) -> Result<Vec<Bar>, String> {
        let conn = self.lock();
        let mut stmt = conn
            .prepare(
                "SELECT trade_date, open, high, low, close, volume, amount, turnover, change_pct, amplitude, volume_ratio
                 FROM (
                    SELECT trade_date, open, high, low, close, volume, amount, turnover, change_pct, amplitude, volume_ratio
                    FROM bars WHERE symbol=?1 AND period=?2 ORDER BY trade_date DESC LIMIT ?3
                 ) ORDER BY trade_date ASC",
            )
            .map_err(err)?;
        let rows = stmt
            .query_map(params![symbol, period, limit.max(1) as i64], |r| {
                Ok(Bar {
                    date: r.get(0)?,
                    open: r.get(1)?,
                    high: r.get(2)?,
                    low: r.get(3)?,
                    close: r.get(4)?,
                    volume: r.get(5)?,
                    amount: r.get(6)?,
                    turnover: r.get(7)?,
                    change_pct: r.get(8)?,
                    amplitude: r.get(9)?,
                    volume_ratio: r.get(10)?,
                })
            })
            .map_err(err)?;
        let mut out = Vec::new();
        for b in rows {
            out.push(b.map_err(err)?);
        }
        Ok(out)
    }

    /// 写入 PIT 财务报告（按 symbol + report_date 覆盖）。
    pub fn upsert_pit_financials(&self, symbol: &str, reports: &[PitFinancial]) -> Result<usize, String> {
        if reports.is_empty() {
            return Ok(0);
        }
        let now = crate::util::now_str();
        let mut conn = self.lock();
        let tx = conn.transaction().map_err(err)?;
        {
            let mut stmt = tx
                .prepare_cached(
                    "INSERT INTO financial_reports(symbol, report_date, notice_date, report_type, data, fetched_at)
                     VALUES (?1,?2,?3,?4,?5,?6)
                     ON CONFLICT(symbol, report_date) DO UPDATE SET
                        notice_date=excluded.notice_date, report_type=excluded.report_type,
                        data=excluded.data, fetched_at=excluded.fetched_at",
                )
                .map_err(err)?;
            for r in reports {
                let data = serde_json::to_string(r).map_err(err)?;
                let notice = if r.notice_date.is_empty() { r.report_date.as_str() } else { r.notice_date.as_str() };
                stmt.execute(params![symbol, r.report_date, notice, r.report_type, data, now]).map_err(err)?;
            }
        }
        tx.commit().map_err(err)?;
        Ok(reports.len())
    }

    /// 读取某只股票全部 PIT 报告（按报告期倒序）。
    pub fn load_pit_financials(&self, symbol: &str, limit: usize) -> Result<Vec<PitFinancial>, String> {
        let conn = self.lock();
        let mut stmt = conn
            .prepare("SELECT data FROM financial_reports WHERE symbol=?1 ORDER BY report_date DESC LIMIT ?2")
            .map_err(err)?;
        let rows = stmt.query_map(params![symbol, limit.max(1) as i64], |r| r.get::<_, String>(0)).map_err(err)?;
        let mut out = Vec::new();
        for row in rows {
            let data = row.map_err(err)?;
            if let Ok(r) = serde_json::from_str::<PitFinancial>(&data) {
                out.push(r);
            }
        }
        out.sort_by(|a, b| b.report_date.cmp(&a.report_date));
        Ok(out)
    }

    /// 时点查询：返回公告日 <= date 的最新一份财务报告；尚无公告日时退回报告期。
    pub fn pit_financial_asof(&self, symbol: &str, date: &str) -> Result<Option<PitFinancial>, String> {
        let reports = self.load_pit_financials(symbol, 80)?;
        Ok(reports
            .into_iter()
            .filter(|r| {
                let notice = if r.notice_date.is_empty() { &r.report_date } else { &r.notice_date };
                notice.as_str() <= date
            })
            .max_by(|a, b| a.report_date.cmp(&b.report_date)))
    }

    pub fn series_meta(&self, symbol: &str, period: &str) -> Result<Option<SeriesMeta>, String> {
        let conn = self.lock();
        conn.query_row(
            "SELECT updated_ts, latest_date, bar_count, source FROM bar_series WHERE symbol=?1 AND period=?2",
            params![symbol, period],
            |r| {
                Ok(SeriesMeta {
                    updated_ts: r.get(0)?,
                    latest_date: r.get(1)?,
                    bar_count: r.get::<_, i64>(2)? as usize,
                    source: r.get(3)?,
                })
            },
        )
        .optional()
        .map_err(err)
    }

    pub fn stats(&self) -> Result<DbStats, String> {
        let conn = self.lock();
        let stock_count: i64 = conn
            .query_row("SELECT COUNT(DISTINCT symbol) FROM bars WHERE period='daily'", [], |r| r.get(0))
            .map_err(err)?;
        let daily_bars: i64 = conn
            .query_row("SELECT COUNT(*) FROM bars WHERE period='daily'", [], |r| r.get(0))
            .map_err(err)?;
        let total_bars: i64 = conn
            .query_row("SELECT COUNT(*) FROM bars", [], |r| r.get(0))
            .map_err(err)?;
        let (earliest, latest): (String, String) = conn
            .query_row(
                "SELECT COALESCE(MIN(trade_date), ''), COALESCE(MAX(trade_date), '') FROM bars WHERE period='daily'",
                [],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .map_err(err)?;
        let size_bytes = fs::metadata(&self.path).map(|m| m.len()).unwrap_or(0);
        Ok(DbStats {
            stock_count: stock_count as usize,
            daily_bars: daily_bars as u64,
            total_bars: total_bars as u64,
            earliest,
            latest,
            size_bytes,
        })
    }

    pub fn delete_bars_before(&self, period: &str, cutoff: &str) -> Result<usize, String> {
        let mut conn = self.lock();
        let tx = conn.transaction().map_err(err)?;
        let n = tx
            .execute("DELETE FROM bars WHERE period=?1 AND trade_date < ?2", params![period, cutoff])
            .map_err(err)?;
        tx.execute(
            "DELETE FROM bar_series WHERE period=?1 AND NOT EXISTS (
                SELECT 1 FROM bars b WHERE b.symbol=bar_series.symbol AND b.period=bar_series.period
             )",
            params![period],
        )
        .map_err(err)?;
        tx.execute(
            "UPDATE bar_series SET
                bar_count=(SELECT COUNT(*) FROM bars b WHERE b.symbol=bar_series.symbol AND b.period=bar_series.period),
                latest_date=COALESCE((SELECT MAX(trade_date) FROM bars b WHERE b.symbol=bar_series.symbol AND b.period=bar_series.period), '')
             WHERE period=?1",
            params![period],
        )
        .map_err(err)?;
        tx.commit().map_err(err)?;
        Ok(n)
    }

    pub fn cache_get<T: DeserializeOwned>(&self, key: &str) -> Option<(i64, T)> {
        let conn = self.lock();
        let row: Option<(i64, String)> = conn
            .query_row(
                "SELECT ts, data FROM cache_entries WHERE cache_key=?1",
                params![key],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()
            .ok()?;
        let (ts, text) = row?;
        let data = serde_json::from_str(&text).ok()?;
        Some((ts, data))
    }

    pub fn cache_put<T: Serialize>(&self, key: &str, ts: i64, data: &T) -> Result<(), String> {
        let text = serde_json::to_string(data).map_err(|e| e.to_string())?;
        let conn = self.lock();
        conn.execute(
            "INSERT INTO cache_entries(cache_key, ts, data) VALUES (?1,?2,?3)
             ON CONFLICT(cache_key) DO UPDATE SET ts=excluded.ts, data=excluded.data",
            params![key, ts, text],
        )
        .map_err(err)?;
        Ok(())
    }

    pub fn cache_clear(&self) -> Result<usize, String> {
        let conn = self.lock();
        conn.execute("DELETE FROM cache_entries", []).map_err(err)
    }

    pub fn meta_get(&self, key: &str) -> Option<String> {
        let conn = self.lock();
        conn.query_row("SELECT value FROM sync_meta WHERE key=?1", params![key], |r| r.get(0))
            .optional()
            .ok()
            .flatten()
    }

    pub fn meta_set(&self, key: &str, value: &str) -> Result<(), String> {
        let conn = self.lock();
        conn.execute(
            "INSERT INTO sync_meta(key, value) VALUES (?1, ?2)
             ON CONFLICT(key) DO UPDATE SET value=excluded.value",
            params![key, value],
        )
        .map_err(err)?;
        Ok(())
    }

    /// 结束时截断 WAL，确保拷贝/打包的单个数据库文件完整。
    pub fn checkpoint(&self) {
        let conn = self.lock();
        let _ = conn.execute_batch("PRAGMA wal_checkpoint(TRUNCATE);");
    }

    /// 导入旧版本 JSON 月缓存并清理旧缓存文件（一次性迁移）。
    pub fn import_legacy_cache_dir(&self, cache_dir: &Path) -> Result<(usize, usize), String> {
        if !cache_dir.exists() {
            return Ok((0, 0));
        }
        let mut files: Vec<PathBuf> = fs::read_dir(cache_dir)
            .map_err(|e| e.to_string())?
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().map(|x| x == "json").unwrap_or(false))
            .collect();
        files.sort();
        let mut symbols = 0usize;
        let mut bars_added = 0usize;
        for path in &files {
            let name = path.file_name().and_then(|s| s.to_str()).unwrap_or("");
            if !name.starts_with("all_a_month_") {
                continue;
            }
            let Ok(text) = fs::read_to_string(path) else { continue };
            #[derive(Deserialize)]
            struct LegacyMonthFile {
                #[serde(default)]
                items: BTreeMap<String, Vec<Bar>>,
            }
            let Ok(file) = serde_json::from_str::<LegacyMonthFile>(&text) else { continue };
            let mut ok = true;
            for (sym, list) in file.items {
                let normalized = crate::providers::cache::normalize_bars(list);
                if normalized.is_empty() {
                    continue;
                }
                match self.upsert_bars(&sym, "daily", &normalized, "legacy-json") {
                    Ok(n) => {
                        symbols += 1;
                        bars_added += n;
                    }
                    Err(_) => {
                        ok = false;
                        break;
                    }
                }
            }
            if ok {
                let _ = fs::remove_file(path);
            }
        }
        // 旧版单只 K 线/F10/全市场 JSON 缓存迁移后直接清理，避免继续写 JSON。
        for path in files {
            if path.exists() {
                let _ = fs::remove_file(path);
            }
        }
        Ok((symbols, bars_added))
    }

    /// 历史数据库健康统计与同步状态组装。
    pub fn build_status(&self, history_days: u32) -> HistorySyncStatus {
        let stats = self.stats().unwrap_or_default();
        HistorySyncStatus {
            running: false,
            total: self.meta_get("history_total").and_then(|s| s.parse().ok()).unwrap_or(stats.stock_count),
            done: 0,
            ok: self.meta_get("history_ok").and_then(|s| s.parse().ok()).unwrap_or(stats.stock_count),
            failed: self.meta_get("history_failed").and_then(|s| s.parse().ok()).unwrap_or(0),
            updated_at: self.meta_get("history_updated_at").unwrap_or_default(),
            message: if stats.daily_bars == 0 {
                "历史数据库尚未同步".into()
            } else {
                format!("已缓存 {} 只股票日K，{} 条记录", stats.stock_count, stats.daily_bars)
            },
            history_days,
            stock_count: stats.stock_count,
            daily_bars: stats.daily_bars,
            earliest: stats.earliest,
            latest: stats.latest,
            size_bytes: stats.size_bytes,
            db_path: self.path.to_string_lossy().to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_bar(date: &str, close: f64, vol: f64) -> Bar {
        Bar {
            date: date.into(),
            open: close - 0.5,
            high: close + 1.0,
            low: close - 1.0,
            close,
            volume: vol,
            amount: close * vol,
            turnover: 2.5,
            change_pct: 1.2,
            amplitude: 0.0,
            volume_ratio: 0.0,
        }
    }

    #[test]
    fn bars_roundtrip_and_upsert() {
        let db = MarketDb::open_in_memory().unwrap();
        let bars = vec![sample_bar("2026-12-24", 10.0, 100.0), sample_bar("2026-12-25", 10.5, 250.0)];
        db.upsert_bars("600519", "daily", &bars, "test").unwrap();
        let loaded = db.load_bars("600519", "daily", 10).unwrap();
        assert_eq!(loaded.len(), 2);
        assert_eq!(loaded[1].date, "2026-12-25");
        assert!((loaded[1].close - 10.5).abs() < 1e-9);
        let meta = db.series_meta("600519", "daily").unwrap().unwrap();
        assert_eq!(meta.bar_count, 2);
        assert_eq!(meta.latest_date, "2026-12-25");
        // 同键覆盖
        let updated = vec![sample_bar("2026-12-25", 11.0, 300.0)];
        db.upsert_bars("600519", "daily", &updated, "test").unwrap();
        let loaded = db.load_bars("600519", "daily", 10).unwrap();
        assert_eq!(loaded.len(), 2);
        assert!((loaded[1].close - 11.0).abs() < 1e-9);
        let stats = db.stats().unwrap();
        assert_eq!(stats.stock_count, 1);
        assert_eq!(stats.daily_bars, 2);
    }

    #[test]
    fn pit_financials_respect_notice_date() {
        let db = MarketDb::open_in_memory().unwrap();
        let r1 = PitFinancial { symbol: "600519".into(), report_date: "2025-12-31".into(), notice_date: "2026-03-28".into(), revenue: 100.0, ..Default::default() };
        let r2 = PitFinancial { symbol: "600519".into(), report_date: "2026-03-31".into(), notice_date: "2026-04-25".into(), revenue: 120.0, ..Default::default() };
        db.upsert_pit_financials("600519", &[r2.clone(), r1.clone()]).unwrap();
        let loaded = db.load_pit_financials("600519", 10).unwrap();
        assert_eq!(loaded.len(), 2);
        assert_eq!(db.pit_financial_asof("600519", "2026-03-27").unwrap().map(|r| r.report_date), None);
        assert_eq!(db.pit_financial_asof("600519", "2026-03-28").unwrap().map(|r| r.report_date), Some("2025-12-31".into()));
        assert_eq!(db.pit_financial_asof("600519", "2026-05-01").unwrap().map(|r| r.report_date), Some(r2.report_date));
    }

    #[test]
    fn cache_entries_and_prune() {
        let db = MarketDb::open_in_memory().unwrap();
        db.cache_put("k", 123, &vec![1, 2, 3]).unwrap();
        let (ts, v): (i64, Vec<i32>) = db.cache_get("k").unwrap();
        assert_eq!(ts, 123);
        assert_eq!(v, vec![1, 2, 3]);
        db.upsert_bars("000001", "daily", &[sample_bar("2024-01-02", 9.0, 100.0), sample_bar("2026-12-25", 10.0, 100.0)], "test").unwrap();
        let removed = db.delete_bars_before("daily", "2025-01-01").unwrap();
        assert_eq!(removed, 1);
        let loaded = db.load_bars("000001", "daily", 10).unwrap();
        assert_eq!(loaded.len(), 1);
        assert_eq!(loaded[0].date, "2026-12-25");
    }

    #[test]
    fn legacy_month_json_is_imported_and_removed() {
        let dir = std::env::temp_dir().join(format!("vernier_legacy_import_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let legacy = serde_json::json!({
            "month": "2099-01",
            "updated_at": "2099-01-02 15:00:00",
            "items": {
                "600519": [sample_bar("2099-01-02", 1500.0, 100.0)],
                "000001": [sample_bar("2099-01-02", 11.0, 500.0)]
            }
        });
        let file = dir.join("all_a_month_2099-01.json");
        fs::write(&file, serde_json::to_string(&legacy).unwrap()).unwrap();
        let db = MarketDb::open_in_memory().unwrap();
        let (symbols, bars) = db.import_legacy_cache_dir(&dir).unwrap();
        assert_eq!(symbols, 2);
        assert_eq!(bars, 2);
        assert!(!file.exists());
        assert_eq!(db.load_bars("600519", "daily", 10).unwrap().len(), 1);
        let _ = fs::remove_dir_all(&dir);
    }
}
