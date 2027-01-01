//! 严格交易日历：基于真实指数日线生成交易日序列，并校验数据集是否存在重复、乱序或非交易日 K 线。
use crate::domain::Dataset;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct TradingCalendar {
    pub dates: Vec<String>,
    pub source: String,
}

impl TradingCalendar {
    pub fn from_dates(dates: impl IntoIterator<Item = String>, source: impl Into<String>) -> Self {
        let mut dates: Vec<String> = dates.into_iter().filter(|d| d.len() >= 10).collect();
        dates.sort();
        dates.dedup();
        Self { dates, source: source.into() }
    }

    pub fn len(&self) -> usize {
        self.dates.len()
    }

    pub fn is_empty(&self) -> bool {
        self.dates.is_empty()
    }

    pub fn is_session(&self, date: &str) -> bool {
        self.dates.iter().any(|d| d == date)
    }

    pub fn next_session(&self, date: &str) -> Option<&str> {
        self.dates.iter().find(|d| d.as_str() > date).map(|s| s.as_str())
    }

    pub fn prev_session(&self, date: &str) -> Option<&str> {
        self.dates.iter().rev().find(|d| d.as_str() < date).map(|s| s.as_str())
    }

    /// [start, end] 区间内缺失的交易日。
    pub fn missing_between(&self, start: &str, end: &str) -> Vec<String> {
        self.dates.iter().filter(|d| d.as_str() >= start && d.as_str() <= end).cloned().collect()
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct CalendarValidation {
    pub strict_source: String,
    pub sessions: usize,
    pub start: String,
    pub end: String,
    pub duplicate_bars: usize,
    pub unsorted_bars: usize,
    pub non_trading_bars: usize,
    pub missing_sessions: usize,
    pub notes: Vec<String>,
}

/// 用真实指数交易日校验数据集；无索引提供时以数据集并集作为内部日历。
pub fn validate(dataset: &Dataset, official: Option<&TradingCalendar>) -> CalendarValidation {
    let mut template: Vec<String> = if let Some(cal) = official {
        cal.dates.clone()
    } else {
        dataset.calendar.clone()
    };
    template.sort();
    template.dedup();
    let start = template.first().cloned().unwrap_or_default();
    let end = template.last().cloned().unwrap_or_default();
    let mut v = CalendarValidation {
        strict_source: official.map(|c| c.source.clone()).unwrap_or_else(|| "dataset-union".into()),
        sessions: template.len(),
        start: start.clone(),
        end: end.clone(),
        ..Default::default()
    };
    if template.is_empty() {
        v.notes.push("日历为空".into());
        return v;
    }
    let is_session = |d: &str| template.binary_search_by(|x| x.as_str().cmp(d)).is_ok();
    for s in &dataset.series {
        let mut prev = "";
        for b in &s.bars {
            if b.date.as_str() < prev {
                v.unsorted_bars += 1;
            }
            prev = b.date.as_str();
            if b.date.as_str() >= start.as_str() && b.date.as_str() <= end.as_str() && !is_session(&b.date) {
                v.non_trading_bars += 1;
            }
        }
        let mut dates: Vec<&str> = s.bars.iter().map(|b| b.date.as_str()).collect();
        let before = dates.len();
        dates.sort_unstable();
        dates.dedup();
        v.duplicate_bars += before - dates.len();
    }
    // 并集日历相对官方日历缺失的交易日
    let mut union: Vec<String> = dataset.series.iter().flat_map(|s| s.bars.iter().map(|b| b.date.clone())).collect();
    union.sort();
    union.dedup();
    let union_set = |d: &str| union.binary_search_by(|x| x.as_str().cmp(d)).is_ok();
    v.missing_sessions = template.iter().filter(|d| !union_set(d.as_str())).count();
    if official.is_none() {
        v.notes.push("未提供官方指数交易日历，以数据集交易日并集校验".into());
    }
    if v.non_trading_bars > 0 {
        v.notes.push(format!("发现 {} 根非交易日 K 线（按官方交易日历）", v.non_trading_bars));
    }
    if v.unsorted_bars > 0 || v.duplicate_bars > 0 {
        v.notes.push(format!("K 线顺序/重复异常：乱序 {}，重复 {}", v.unsorted_bars, v.duplicate_bars));
    }
    if v.missing_sessions > 0 {
        v.notes.push(format!("并集相对交易日历缺失 {} 个交易日（可能停牌或数据缺口）", v.missing_sessions));
    }
    v
}

/// 按截止日期截断数据集（用于扩展窗口 Walk-forward）。
pub fn slice_dataset(dataset: &Dataset, end_date: &str) -> Dataset {
    let mut out = dataset.clone();
    out.calendar.retain(|d| d.as_str() <= end_date);
    for s in &mut out.series {
        s.bars.retain(|b| b.date.as_str() <= end_date);
    }
    out.series.retain(|s| s.bars.len() >= 2);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::demo_dataset;

    #[test]
    fn builds_sorted_unique_calendar() {
        let c = TradingCalendar::from_dates(vec!["2026-01-05".into(), "2026-01-02".into(), "2026-01-05".into()], "test");
        assert_eq!(c.dates, vec!["2026-01-02", "2026-01-05"]);
        assert!(c.is_session("2026-01-05"));
        assert_eq!(c.next_session("2026-01-02"), Some("2026-01-05"));
        assert_eq!(c.prev_session("2026-01-05"), Some("2026-01-02"));
    }

    #[test]
    fn validates_demo_dataset_and_slices() {
        let ds = demo_dataset();
        let cal = TradingCalendar::from_dates(ds.calendar.clone(), "demo");
        let v = validate(&ds, Some(&cal));
        assert_eq!(v.sessions, ds.calendar.len());
        assert_eq!(v.non_trading_bars, 0);
        assert_eq!(v.duplicate_bars, 0);
        let cut = ds.calendar[ds.calendar.len() - 21].clone();
        let sliced = slice_dataset(&ds, &cut);
        assert_eq!(sliced.calendar.last().map(|s| s.as_str()), Some(cut.as_str()));
        assert_eq!(sliced.calendar.len(), ds.calendar.len() - 20);
    }
}
