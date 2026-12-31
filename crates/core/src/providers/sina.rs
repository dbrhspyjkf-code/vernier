//! 新浪公开行情接口（hq.sinajs.cn）。
//! 仅作为实时行情第三备用源：腾讯（含五档）→ 东财 → 新浪。
//! 单次最多返回约 80 只，支持五档盘口、成交量与成交额。

use crate::domain::*;
use crate::providers::http::HttpClient;
use crate::providers::MarketDataProvider;
use crate::util::{limit_pct, normalize_symbol};

#[derive(Clone)]
pub struct SinaProvider {
    client: HttpClient,
}

impl SinaProvider {
    pub fn new(proxy: Option<&str>) -> Self {
        Self { client: HttpClient::new(proxy) }
    }
}

impl MarketDataProvider for SinaProvider {
    fn name(&self) -> &'static str {
        "sina"
    }

    fn quotes(&self, symbols: &[String]) -> Result<Vec<Quote>, String> {
        if symbols.is_empty() {
            return Err("无代码".into());
        }
        let mut out = Vec::new();
        for chunk in symbols.chunks(60) {
            let list: Vec<String> = chunk
                .iter()
                .map(|s| {
                    let code = normalize_symbol(s);
                    if code.starts_with('6') {
                        format!("sh{code}")
                    } else if code.starts_with('4') || code.starts_with('8') || code.starts_with('9') {
                        format!("bj{code}")
                    } else {
                        format!("sz{code}")
                    }
                })
                .collect();
            // 新浪 HTTPS 对 rustls 客户端返回 400，公开行情接口使用 HTTP 可稳定获取。
            let url = format!("http://hq.sinajs.cn/list={}", list.join(","));
            let text = self.client.get_gbk(&url, Some("https://finance.sina.com.cn/"))?;
            out.extend(parse_sina_quotes(&text));
        }
        if out.is_empty() {
            return Err("新浪行情返回为空".into());
        }
        Ok(out)
    }
}

fn f(parts: &[&str], idx: usize) -> f64 {
    parts.get(idx).and_then(|s| s.trim().parse::<f64>().ok()).unwrap_or(0.0)
}

/// 解析新浪 `var hq_str_sh600519="...";` 响应（GBK 已解码）。
pub fn parse_sina_quotes(text: &str) -> Vec<Quote> {
    let mut out = Vec::new();
    for item in text.split(';') {
        let Some((head, body)) = item.split_once('=') else { continue };
        let Some(raw_code) = head.split("hq_str_").nth(1) else { continue };
        let body = body.trim().trim_matches('"');
        if body.is_empty() {
            continue;
        }
        let parts: Vec<&str> = body.split(',').collect();
        if parts.len() < 32 {
            continue;
        }
        let symbol = normalize_symbol(raw_code);
        if symbol.is_empty() {
            continue;
        }
        let name = parts[0].trim().to_string();
        let open = f(&parts, 1);
        let prev_close = f(&parts, 2);
        let price = f(&parts, 3);
        let high = f(&parts, 4);
        let low = f(&parts, 5);
        if price <= 0.0 && prev_close <= 0.0 {
            continue;
        }
        let volume = f(&parts, 8);
        let amount = f(&parts, 9);
        let change = price - prev_close;
        let change_pct = if prev_close > 0.0 { change / prev_close * 100.0 } else { 0.0 };
        let amplitude = if prev_close > 0.0 { (high - low) / prev_close * 100.0 } else { 0.0 };
        let board = Board::from_symbol(&symbol);
        let lp = limit_pct(&symbol, &name, board);
        let high_limit = if lp > 0.0 { (prev_close * (1.0 + lp) * 100.0).round() / 100.0 } else { 0.0 };
        let low_limit = if lp > 0.0 { (prev_close * (1.0 - lp) * 100.0).round() / 100.0 } else { 0.0 };
        let mut bids = Vec::new();
        let mut asks = Vec::new();
        for i in 0..5 {
            let bv = f(&parts, 10 + i * 2);
            let bp = f(&parts, 11 + i * 2);
            if bp > 0.0 {
                bids.push(OrderBookLevel { price: bp, volume: bv });
            }
            let av = f(&parts, 20 + i * 2);
            let ap = f(&parts, 21 + i * 2);
            if ap > 0.0 {
                asks.push(OrderBookLevel { price: ap, volume: av });
            }
        }
        let date = parts.get(30).copied().unwrap_or("").trim();
        let time = parts.get(31).copied().unwrap_or("").trim();
        let updated_at = if date.is_empty() { crate::util::now_str() } else { format!("{date} {time}") };
        out.push(Quote {
            symbol,
            name,
            price,
            prev_close,
            open,
            high,
            low,
            change,
            change_pct,
            volume,
            amount,
            turnover: 0.0,
            amplitude,
            high_limit,
            low_limit,
            source: "sina".into(),
            updated_at,
            avg_price: if volume > 0.0 { amount / volume } else { 0.0 },
            order_book: if bids.is_empty() && asks.is_empty() { None } else { Some(OrderBook { bids, asks, outer_vol: 0.0, inner_vol: 0.0, avg_price: 0.0 }) },
            ..Default::default()
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"var hq_str_sh600519="贵州茅台,1567.900,1568.000,1557.250,1576.000,1556.580,1557.180,1557.300,1559254,2439040161.000,200,1557.180,100,1557.170,100,1557.110,400,1557.100,100,1557.050,400,1557.300,200,1558.480,700,1558.500,700,1558.530,100,1558.620,2026-12-31,11:30:00,00";"#;

    #[test]
    fn parses_quote_and_order_book() {
        let q = &parse_sina_quotes(SAMPLE)[0];
        assert_eq!(q.symbol, "600519");
        assert_eq!(q.name, "贵州茅台");
        assert!((q.price - 1557.25).abs() < 1e-6);
        assert!((q.prev_close - 1568.0).abs() < 1e-6);
        assert!((q.change_pct - ((1557.25 - 1568.0) / 1568.0 * 100.0)).abs() < 1e-6);
        assert!((q.volume - 1_559_254.0).abs() < 1e-6);
        assert!((q.amount - 2_439_040_161.0).abs() < 1e-6);
        assert!((q.high_limit - 1724.8).abs() < 1e-6);
        let ob = q.order_book.as_ref().expect("order book");
        assert_eq!(ob.bids.len(), 5);
        assert_eq!(ob.asks.len(), 5);
        assert!((ob.bids[0].price - 1557.18).abs() < 1e-6);
        assert!((ob.asks[4].price - 1558.62).abs() < 1e-6);
        assert_eq!(q.updated_at, "2026-12-31 11:30:00");
        assert_eq!(q.source, "sina");
    }
}
