//! 腾讯公开行情接口（qt.gtimg.cn / web.ifzq.gtimg.cn）。
//! 免 Key、支持批量与五档盘口；作为实时行情首选、K 线/分时备用源。

use crate::domain::*;
use crate::providers::http::HttpClient;
use crate::providers::MarketDataProvider;
use crate::util::{index_tencent_code, limit_pct, normalize_symbol, tencent_code};

#[derive(Clone)]
pub struct TencentProvider {
    client: HttpClient,
}

impl TencentProvider {
    pub fn new(proxy: Option<&str>) -> Self {
        Self { client: HttpClient::new(proxy) }
    }

    fn fetch_quotes(&self, codes: &[String], force_index: bool) -> Result<Vec<Quote>, String> {
        if codes.is_empty() {
            return Err("无代码".into());
        }
        let mut out = Vec::new();
        for chunk in codes.chunks(60) {
            let url = format!("https://qt.gtimg.cn/q={}", chunk.join(","));
            let text = self.client.get_gbk(&url, Some("https://gu.qq.com/"))?;
            out.extend(parse_tencent_quotes(&text, force_index));
        }
        if out.is_empty() {
            return Err("腾讯行情返回为空".into());
        }
        Ok(out)
    }
}

fn f(parts: &[&str], idx: usize) -> f64 {
    parts.get(idx).and_then(|s| s.trim().parse::<f64>().ok()).unwrap_or(0.0)
}

fn fmt_time(raw: &str) -> String {
    if raw.len() == 14 && raw.chars().all(|c| c.is_ascii_digit()) {
        format!("{}-{}-{} {}:{}:{}", &raw[0..4], &raw[4..6], &raw[6..8], &raw[8..10], &raw[10..12], &raw[12..14])
    } else {
        crate::util::now_str()
    }
}

/// 解析腾讯 `v_sh600519="..."` 响应（GBK 已解码）。
pub fn parse_tencent_quotes(text: &str, force_index: bool) -> Vec<Quote> {
    let mut out = Vec::new();
    for item in text.split(';') {
        let Some((_head, body)) = item.split_once('=') else { continue };
        let body = body.trim().trim_matches('"');
        if body.is_empty() {
            continue;
        }
        let parts: Vec<&str> = body.split('~').collect();
        if parts.len() < 35 {
            continue;
        }
        let symbol = normalize_symbol(parts.get(2).copied().unwrap_or(""));
        if symbol.is_empty() {
            continue;
        }
        let name = parts.get(1).copied().unwrap_or("").to_string();
        let price = f(&parts, 3);
        let prev = f(&parts, 4);
        if price <= 0.0 && prev <= 0.0 {
            continue;
        }
        let is_idx = force_index;
        let board = Board::from_symbol(&symbol);
        let lp = if is_idx { 0.0 } else { limit_pct(&symbol, &name, board) };
        let raw_up = f(&parts, 47);
        let raw_down = f(&parts, 48);
        let high_limit = if raw_up > 0.0 { raw_up } else if lp > 0.0 { (prev * (1.0 + lp) * 100.0).round() / 100.0 } else { 0.0 };
        let low_limit = if raw_down > 0.0 { raw_down } else if lp > 0.0 { (prev * (1.0 - lp) * 100.0).round() / 100.0 } else { 0.0 };
        let change = f(&parts, 31);
        let pct = f(&parts, 32);
        let volume = f(&parts, 6) * 100.0;
        let amount = f(&parts, 37) * 10_000.0;
        let outer = f(&parts, 7) * 100.0;
        let inner = f(&parts, 8) * 100.0;
        let mut bids = Vec::new();
        let mut asks = Vec::new();
        if !is_idx {
            for i in 0..5 {
                let bp = f(&parts, 9 + i * 2);
                let bv = f(&parts, 10 + i * 2) * 100.0;
                if bp > 0.0 {
                    bids.push(OrderBookLevel { price: bp, volume: bv });
                }
                let ap = f(&parts, 19 + i * 2);
                let av = f(&parts, 20 + i * 2) * 100.0;
                if ap > 0.0 {
                    asks.push(OrderBookLevel { price: ap, volume: av });
                }
            }
        }
        let avg_price = f(&parts, 51);
        let timestamp = parts.get(30).copied().unwrap_or("");
        let order_book = if bids.is_empty() && asks.is_empty() {
            None
        } else {
            Some(OrderBook { bids, asks, outer_vol: outer, inner_vol: inner, avg_price })
        };
        out.push(Quote {
            symbol,
            name,
            price,
            prev_close: prev,
            open: f(&parts, 5),
            high: f(&parts, 33),
            low: f(&parts, 34),
            change: if change != 0.0 { change } else { price - prev },
            change_pct: if pct != 0.0 || prev <= 0.0 { pct } else { (price / prev - 1.0) * 100.0 },
            volume,
            amount,
            turnover: f(&parts, 38),
            amplitude: f(&parts, 43),
            pe: f(&parts, 39),
            pb: f(&parts, 46),
            market_cap: f(&parts, 45) * 1e8,
            float_cap: f(&parts, 44) * 1e8,
            volume_ratio: f(&parts, 49),
            high_limit,
            low_limit,
            is_index: is_idx,
            source: "tencent".into(),
            updated_at: fmt_time(timestamp),
            industry: String::new(),
            order_book,
            avg_price,
        });
    }
    out
}

impl MarketDataProvider for TencentProvider {
    fn name(&self) -> &'static str {
        "tencent"
    }

    fn quotes(&self, symbols: &[String]) -> Result<Vec<Quote>, String> {
        let codes: Vec<String> = symbols.iter().map(|s| tencent_code(s)).collect();
        self.fetch_quotes(&codes, false)
    }

    fn indices(&self) -> Result<Vec<Quote>, String> {
        let codes: Vec<String> = INDEX_SYMBOLS.iter().map(|s| index_tencent_code(s)).collect();
        self.fetch_quotes(&codes, true)
    }

    fn kline(&self, symbol: &str, period: Period, limit: usize) -> Result<Vec<Bar>, String> {
        fetch_kline_code(&self.client, &tencent_code(symbol), period, limit)
    }

    fn index_kline(&self, symbol: &str, period: Period, limit: usize) -> Result<Vec<Bar>, String> {
        let s = normalize_symbol(symbol);
        let code = if s.starts_with("399") || s.starts_with("899") { format!("sz{s}") } else { format!("sh{s}") };
        fetch_kline_code(&self.client, &code, period, limit)
    }

    fn intraday(&self, symbol: &str) -> Result<Intraday, String> {
        let code = tencent_code(symbol);
        let url = format!("https://web.ifzq.gtimg.cn/appstock/app/minute/query?code={code}");
        let json = self.client.get_json(&url, Some("https://gu.qq.com/"))?;
        let d = json
            .get("data")
            .and_then(|x| x.get(&code))
            .and_then(|x| x.get("data"))
            .ok_or_else(|| "腾讯分时无数据".to_string())?;
        let date_raw = d.get("date").and_then(|v| v.as_str()).unwrap_or("").to_string();
        let date = if date_raw.len() == 8 {
            format!("{}-{}-{}", &date_raw[0..4], &date_raw[4..6], &date_raw[6..8])
        } else {
            crate::util::today_str()
        };
        let rows = d.get("data").and_then(|v| v.as_array()).cloned().unwrap_or_default();
        let mut points = Vec::with_capacity(rows.len());
        let mut prev_vol = 0.0;
        let mut prev_amt = 0.0;
        for row in &rows {
            let Some(line) = row.as_str() else { continue };
            let p: Vec<&str> = line.split_whitespace().collect();
            if p.len() < 4 {
                continue;
            }
            let time = p[0];
            let price: f64 = p[1].parse().unwrap_or(0.0);
            let cum_vol: f64 = p[2].parse().unwrap_or(0.0);
            let cum_amt: f64 = p[3].parse().unwrap_or(0.0);
            let ratio = if cum_vol > 0.0 { 1.0 } else { 1.0 };
            let dv = (cum_vol - prev_vol).max(0.0) * 100.0 * ratio;
            let da = (cum_amt - prev_amt).max(0.0);
            prev_vol = cum_vol;
            prev_amt = cum_amt;
            if time.len() != 4 || price <= 0.0 {
                continue;
            }
            points.push(MinutePoint {
                time: format!("{}:{}", &time[0..2], &time[2..4]),
                price,
                avg_price: if cum_vol > 0.0 { cum_amt / (cum_vol * 100.0) } else { price },
                volume: dv,
                amount: da,
            });
        }
        if points.is_empty() {
            return Err("腾讯分时解析为空".into());
        }
        Ok(Intraday { symbol: normalize_symbol(symbol), date, prev_close: 0.0, points, source: "tencent".into() })
    }

    fn universe(&self) -> Result<Vec<StockSnapshot>, String> {
        // 腾讯沪深京 A 股榜单作为东财选股列表全挂时的真实备胎（行业/概念留空，其余字段齐全）。
        let mut out: Vec<StockSnapshot> = Vec::new();
        let mut seen = std::collections::HashSet::new();
        for board in ["aStock", "bjs"] {
            for page in 0..40 {
                let offset = page * 200;
                let url = format!(
                    "https://proxy.finance.qq.com/cgi/cgi-bin/rank/hs/getBoardRankList?board_code={board}&sort_type=price&direct=down&offset={offset}&count=200&_appver=11.17.0"
                );
                let v = self.client.get_json(&url, Some("https://stockapp.finance.qq.com/mstats"))?;
                let list = v.pointer("/data/rank_list").and_then(|d| d.as_array()).cloned().unwrap_or_default();
                if list.is_empty() {
                    break;
                }
                let n = list.len();
                for r in &list {
                    let raw = r.get("code").and_then(|x| x.as_str()).unwrap_or("");
                    let symbol = normalize_symbol(raw);
                    let name = r.get("name").and_then(|x| x.as_str()).unwrap_or("").to_string();
                    let price = r.get("zxj").and_then(|x| x.as_str()).and_then(|s| s.parse::<f64>().ok()).unwrap_or(0.0);
                    if symbol.is_empty() || price <= 0.0 || !seen.insert(symbol.clone()) {
                        continue;
                    }
                    let f = |k: &str| r.get(k).and_then(|x| x.as_str()).and_then(|s| s.parse::<f64>().ok()).unwrap_or(0.0);
                    out.push(StockSnapshot {
                        symbol: symbol.clone(),
                        name: name.clone(),
                        price,
                        change_pct: f("zdf"),
                        volume: f("volume") * 100.0,
                        amount: f("turnover") * 10_000.0,
                        turnover: f("hsl"),
                        volume_ratio: f("lb"),
                        pe: f("pe_ttm"),
                        pb: f("pn"),
                        ps: 0.0,
                        market_cap: f("zsz") * 1e8,
                        float_cap: f("ltsz") * 1e8,
                        change_60d: f("zdf_d60"),
                        change_20d: f("zdf_d20"),
                        change_5d: f("zdf_d5"),
                        main_net: f("zljlr") * 10_000.0,
                        main_ratio: if f("zllr") + f("zllc") > 0.0 { f("zllr") / (f("zllr") + f("zllc")) * 100.0 } else { 0.0 },
                        board: Board::from_symbol(&symbol),
                        st: name.to_uppercase().contains("ST") || name.contains('退'),
                        ..Default::default()
                    });
                }
                if n < 200 {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(80));
            }
        }
        if out.len() < 1000 {
            return Err(format!("腾讯全市场榜单不完整：{} 只", out.len()));
        }
        Ok(out)
    }

    fn boards(&self) -> Result<Vec<BoardInfo>, String> {
        let mut out = Vec::new();
        for (kind, bt) in [("industry", "hy"), ("concept", "gn")] {
            for page in 0..4 {
                let offset = page * 100;
                let url = format!(
                    "https://proxy.finance.qq.com/cgi/cgi-bin/rank/pt/getRank?board_type={bt}&sort_type=priceRatio&direct=down&offset={offset}&count=100"
                );
                let v = match self.client.get_json(&url, Some("https://stockapp.finance.qq.com/mstats")) {
                    Ok(v) => v,
                    Err(e) => {
                        if page == 0 && kind == "industry" {
                            return Err(format!("腾讯板块榜单失败: {e}"));
                        }
                        break;
                    }
                };
                let list = v.pointer("/data/rank_list").and_then(|d| d.as_array()).cloned().unwrap_or_default();
                if list.is_empty() {
                    break;
                }
                for r in &list {
                    let name = r.get("name").and_then(|x| x.as_str()).unwrap_or("").to_string();
                    if name.is_empty() {
                        continue;
                    }
                    let pct = r.get("zdf").and_then(|x| x.as_str()).and_then(|s| s.parse::<f64>().ok()).unwrap_or(0.0);
                    let (up, total) = r
                        .get("zgb")
                        .and_then(|x| x.as_str())
                        .and_then(|s| s.split_once('/'))
                        .map(|(a, b)| (a.parse::<u32>().unwrap_or(0), b.parse::<u32>().unwrap_or(0)))
                        .unwrap_or((0, 0));
                    let main_net = r.get("zljlr").and_then(|x| x.as_str()).and_then(|s| s.parse::<f64>().ok()).unwrap_or(0.0) * 10_000.0;
                    let inflow = r.get("zllr").and_then(|x| x.as_str()).and_then(|s| s.parse::<f64>().ok()).unwrap_or(0.0);
                    let outflow = r.get("zllc").and_then(|x| x.as_str()).and_then(|s| s.parse::<f64>().ok()).unwrap_or(0.0);
                    let main_ratio = if inflow + outflow > 0.0 { inflow / (inflow + outflow) * 100.0 } else { 0.0 };
                    let leader = r.get("lzg").cloned().unwrap_or_default();
                    let up_ratio = if total > 0 { up as f64 / total as f64 } else { 0.5 };
                    let heat = (50.0 + pct * 6.0 + (up_ratio - 0.5) * 40.0 + main_ratio * 0.35).clamp(0.0, 100.0);
                    let stage = if pct >= 3.0 && up_ratio > 0.7 {
                        "主升"
                    } else if pct >= 1.2 && up_ratio >= 0.55 {
                        "发酵"
                    } else if pct >= -0.8 {
                        "轮动"
                    } else if pct >= -2.5 {
                        "分歧"
                    } else {
                        "退潮"
                    };
                    let f = |k: &str| r.get(k).and_then(|x| x.as_str()).and_then(|s| s.parse::<f64>().ok()).unwrap_or(0.0);
                    out.push(BoardInfo {
                        code: r.get("code").and_then(|x| x.as_str()).unwrap_or("").to_string(),
                        name,
                        kind: kind.to_string(),
                        value: f("zxj"),
                        change_pct: pct,
                        change_5d: f("zdf_d5"),
                        change_20d: f("zdf_d20"),
                        turnover: f("hsl"),
                        up_count: up,
                        down_count: total.saturating_sub(up),
                        leader: leader.get("name").and_then(|x| x.as_str()).unwrap_or("").to_string(),
                        leader_code: normalize_symbol(leader.get("code").and_then(|x| x.as_str()).unwrap_or("")),
                        leader_pct: leader.get("zdf").and_then(|x| x.as_str()).and_then(|s| s.parse::<f64>().ok()).unwrap_or(0.0),
                        main_net,
                        main_ratio,
                        heat,
                        stage: stage.to_string(),
                    });
                }
                if list.len() < 100 {
                    break;
                }
            }
        }
        if out.is_empty() {
            return Err("腾讯板块榜单为空".into());
        }
        Ok(out)
    }

    fn money_flow(&self, symbol: &str) -> Result<MoneyFlow, String> {
        let s = normalize_symbol(symbol);
        let code = tencent_code(&s);
        let url = format!(
            "https://proxy.finance.qq.com/cgi/cgi-bin/fundflow/hsfundtab?code={code}&type=historyFundFlow,todayFundFlow,fiveDayFundFlow&klineNeedDay=30"
        );
        let v = self.client.get_json(&url, Some("https://gu.qq.com/"))?;
        let data = v.get("data").ok_or_else(|| "腾讯资金流无 data".to_string())?;
        let hist = data.pointer("/historyFundFlow/oneDayKlineList").and_then(|d| d.as_array()).cloned().unwrap_or_default();
        if hist.is_empty() {
            return Err("腾讯资金流日线为空".into());
        }
        let today = data.get("todayFundFlow").cloned().unwrap_or_default();
        let pf = |row: &serde_json::Value, key: &str| row.get(key).and_then(|x| x.as_str()).and_then(|s| s.parse::<f64>().ok()).unwrap_or(0.0);
        let mut history: Vec<FlowPoint> = Vec::new();
        let mut dates: Vec<String> = hist.iter().map(|r| r.get("date").and_then(|x| x.as_str()).unwrap_or("").to_string()).collect();
        dates.sort_by(|a, b| b.cmp(a));
        dates.dedup();
        for d in dates.iter().take(20) {
            let row = hist.iter().find(|r| r.get("date").and_then(|x| x.as_str()) == Some(d.as_str()));
            let main = row.map(|r| pf(r, "mainNetIn")).unwrap_or(0.0);
            let is_latest = Some(d) == dates.first();
            history.push(FlowPoint {
                date: d.clone(),
                main,
                small: if is_latest { pf(&today, "smallFlow") } else { 0.0 },
                medium: if is_latest { pf(&today, "normalFlow") } else { 0.0 },
                large: if is_latest { pf(&today, "bigFlow") } else { 0.0 },
                super_large: if is_latest { pf(&today, "superFlow") } else { 0.0 },
            });
        }
        let latest = history[0].clone();
        Ok(MoneyFlow { symbol: s, latest, history, source: "tencent:fundflow".into(), updated_at: crate::util::now_str() })
    }
}

fn fetch_kline_code(client: &HttpClient, code: &str, period: Period, limit: usize) -> Result<Vec<Bar>, String> {
    let kind = match period {
        Period::Daily => "day",
        Period::Weekly => "week",
        Period::Monthly => "month",
        Period::Min5 => "m5",
        Period::Min15 => "m15",
        Period::Min30 => "m30",
        Period::Min60 => "m60",
    };
    let n = limit.clamp(20, 640);
    let url = format!("https://web.ifzq.gtimg.cn/appstock/app/newfqkline/get?param={code},{kind},,,{n},qfq");
    let json = client
        .get_json(&url, Some("https://gu.qq.com/"))
        .or_else(|_| {
            let old = format!("https://web.ifzq.gtimg.cn/appstock/app/fqkline/get?param={code},{kind},,,{n},qfq");
            client.get_json(&old, Some("https://gu.qq.com/"))
        })?;
    let data = json.get("data").and_then(|d| d.get(code)).cloned().unwrap_or_default();
    let arr = data
        .get(format!("qfq{kind}"))
        .or_else(|| data.get(kind))
        .and_then(|d| d.as_array())
        .cloned()
        .ok_or_else(|| "腾讯K线无数据".to_string())?;
    let mut bars = Vec::with_capacity(arr.len());
    let mut prev_close = 0.0;
    for row in &arr {
        let Some(items) = row.as_array() else { continue };
        if items.len() < 6 {
            continue;
        }
        let gs = |i: usize| items.get(i).and_then(|v| v.as_str()).unwrap_or("").to_string();
        let gf = |i: usize| items.get(i).and_then(|v| v.as_str()).and_then(|s| s.parse::<f64>().ok()).unwrap_or(0.0);
        let date = gs(0);
        let open = gf(1);
        let close = gf(2);
        let high = gf(3);
        let low = gf(4);
        let volume = gf(5) * 100.0;
        if date.is_empty() || close <= 0.0 {
            continue;
        }
        let amount = if items.len() > 8 { gf(8) * 10_000.0 } else { 0.0 };
        let turnover = if items.len() > 7 { gf(7) } else { 0.0 };
        bars.push(Bar {
            date,
            open,
            high,
            low,
            close,
            volume,
            amount,
            turnover,
            change_pct: if prev_close > 0.0 { (close / prev_close - 1.0) * 100.0 } else { 0.0 },
            amplitude: if prev_close > 0.0 { (high - low) / prev_close * 100.0 } else { 0.0 },
            volume_ratio: 0.0,
        });
        prev_close = close;
    }
    if bars.is_empty() {
        return Err("腾讯K线解析为空".into());
    }
    Ok(bars)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "v_sh600519=\"1~贵州茅台~600519~1530.10~1530.00~1527.00~13535~6924~6611~1530.10~9~1530.01~14~1529.32~2~1529.00~5~1528.76~1~1530.57~1~1530.58~2~1530.60~2~1530.67~1~1530.99~1~~20261223120556~0.10~0.01~1539.75~1519.11~1530.10/13535/2069990890~13535~206999~0.11~23.28~~1539.75~1519.11~1.35~19127.50~19127.50~8.00~1683.00~1377.00~0.88~24~1529.39~22.25~23.24~0~0~0~0~0~0~206999.0890~0~0\";";

    #[test]
    fn parses_quote_orderbook_and_limits() {
        let q = &parse_tencent_quotes(SAMPLE, false)[0];
        assert_eq!(q.symbol, "600519");
        assert_eq!(q.name, "贵州茅台");
        assert!((q.price - 1530.10).abs() < 1e-6);
        assert!((q.change_pct - 0.01).abs() < 1e-6);
        assert!((q.high_limit - 1683.0).abs() < 1e-6);
        assert!((q.low_limit - 1377.0).abs() < 1e-6);
        assert!((q.avg_price - 1529.39).abs() < 1e-6);
        let ob = q.order_book.as_ref().expect("order book");
        assert_eq!(ob.bids.len(), 5);
        assert_eq!(ob.asks.len(), 5);
        assert!((ob.bids[0].price - 1530.10).abs() < 1e-6);
        assert!((ob.bids[0].volume - 900.0).abs() < 1e-6);
        assert_eq!(q.updated_at, "2026-12-23 12:05:56");
        assert!(q.industry.is_empty());
    }
}
