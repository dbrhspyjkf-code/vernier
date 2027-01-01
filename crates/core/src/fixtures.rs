//! 仅用于单元测试的确定性夹具（`#[cfg(test)]`，不参与任何发布产物）。
//! 生产代码不允许引用本模块：真实数据全部来自 providers/{tencent,eastmoney}。

use crate::domain::*;
use crate::indicators::{compute_snapshot, snapshot_extras};
use crate::providers::MarketDataProvider;
use crate::util::{normalize_symbol, today_str, Lcg};

pub const STOCKS: &[(&str, &str, &str, f64)] = &[
    ("600519", "贵州茅台", "食品饮料", 1518.0),
    ("000001", "平安银行", "银行", 11.2),
    ("300750", "宁德时代", "电力设备", 262.0),
    ("002594", "比亚迪", "汽车", 295.0),
    ("601318", "中国平安", "非银金融", 56.0),
    ("000858", "五粮液", "食品饮料", 128.0),
    ("600036", "招商银行", "银行", 42.0),
    ("601899", "紫金矿业", "有色金属", 19.5),
    ("300059", "东方财富", "非银金融", 24.0),
    ("000333", "美的集团", "家用电器", 78.0),
    ("600900", "长江电力", "公用事业", 28.0),
    ("601012", "隆基绿能", "电力设备", 17.0),
    ("002415", "海康威视", "电子", 30.0),
    ("600030", "中信证券", "非银金融", 29.0),
    ("601166", "兴业银行", "银行", 21.0),
    ("600276", "恒瑞医药", "医药生物", 48.0),
    ("002475", "立讯精密", "电子", 38.0),
    ("300124", "汇川技术", "机械设备", 63.0),
    ("600887", "伊利股份", "食品饮料", 28.5),
    ("601088", "中国神华", "煤炭", 41.0),
    ("000725", "京东方A", "电子", 4.3),
    ("002230", "科大讯飞", "计算机", 52.0),
    ("688981", "中芯国际", "电子", 92.0),
    ("603259", "药明康德", "医药生物", 61.0),
    ("300308", "中际旭创", "通信", 148.0),
    ("601857", "中国石油", "石油石化", 8.6),
    ("600309", "万华化学", "基础化工", 72.0),
    ("002371", "北方华创", "电子", 340.0),
    ("300760", "迈瑞医疗", "医药生物", 245.0),
    ("601398", "工商银行", "银行", 6.3),
];

pub fn known_stock(symbol: &str) -> Option<(&'static str, &'static str, f64)> {
    let s = normalize_symbol(symbol);
    STOCKS
        .iter()
        .find(|(code, _, _, _)| *code == s)
        .map(|(_, name, industry, price)| (*name, *industry, *price))
}

pub fn demo_name(symbol: &str) -> String {
    let s = normalize_symbol(symbol);
    known_stock(&s)
        .map(|(n, _, _)| n.to_string())
        .unwrap_or_else(|| {
            if crate::util::is_index(&s) {
                index_name(&s).to_string()
            } else {
                format!("演示股{s}")
            }
        })
}

pub fn demo_industry(symbol: &str) -> String {
    let s = normalize_symbol(symbol);
    known_stock(&s).map(|(_, i, _)| i.to_string()).unwrap_or_else(|| "综合".into())
}

fn seed_of(symbol: &str) -> u64 {
    let s = normalize_symbol(symbol);
    let mut h = 1469598103934665603u64;
    for b in s.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(1099511628211);
    }
    h.max(1)
}

pub fn demo_base_price(symbol: &str) -> f64 {
    let s = normalize_symbol(symbol);
    known_stock(&s).map(|(_, _, p)| p).unwrap_or_else(|| {
        let mut r = Lcg::new(seed_of(&s));
        5.0 + r.next_f64() * 80.0
    })
}

/// 生成最近 n 个工作日日期（YYYY-MM-DD），升序。
pub fn trading_dates(n: usize) -> Vec<String> {
    use chrono::{Duration, Local, NaiveDate};
    let mut out = Vec::with_capacity(n);
    let mut d = Local::now().date_naive();
    while out.len() < n {
        let wd = chrono::Datelike::weekday(&d);
        if wd != chrono::Weekday::Sat && wd != chrono::Weekday::Sun {
            out.push(d);
        }
        d -= Duration::days(1);
    }
    out.reverse();
    out.iter().map(|d: &NaiveDate| d.format("%Y-%m-%d").to_string()).collect()
}

fn generate_bars(symbol: &str, n: usize, base: f64, index_mode: bool, salt: u64) -> Vec<Bar> {
    let s = normalize_symbol(symbol);
    let mut rnd = Lcg::new(seed_of(&s) ^ salt);
    let drift = rnd.range(-0.18, 0.38) / 252.0;
    let vol = if index_mode { rnd.range(0.004, 0.010) } else { rnd.range(0.012, 0.042) };
    let cycle = rnd.range(18.0, 60.0);
    let phase = rnd.range(0.0, 6.28);
    let mut p = base * rnd.range(0.65, 0.95);
    let dates = trading_dates(n);
    let mut bars = Vec::with_capacity(n);
    for (i, date) in dates.into_iter().enumerate() {
        let cyc = (i as f64 / cycle + phase).sin() * 0.004;
        let shock = rnd.normal() * vol;
        let ret = drift + cyc + shock;
        let open = p * (1.0 + rnd.normal() * vol * 0.15);
        let close = (p * (1.0 + ret)).max(0.8);
        let hi = open.max(close) * (1.0 + rnd.range(0.002, 0.022));
        let lo = open.min(close) * (1.0 - rnd.range(0.002, 0.022));
        let base_vol = if index_mode { 2.0e8 } else { 2.0e6 };
        let volume = base_vol * rnd.range(0.5, 2.2) * (1.0 + ret.abs() * 20.0);
        let turnover = if index_mode { 0.0 } else { rnd.range(0.6, 8.0) * (1.0 + ret.abs() * 8.0) };
        let amount = volume * close;
        bars.push(Bar {
            date,
            open,
            high: hi.max(open).max(close),
            low: lo.min(open).min(close),
            close,
            volume,
            amount,
            turnover,
            change_pct: if p > 0.0 { (close / p - 1.0) * 100.0 } else { 0.0 },
            amplitude: if p > 0.0 { (hi.max(open).max(close) - lo.min(open).min(close)) / p * 100.0 } else { 0.0 },
            volume_ratio: 0.0,
        });
        p = close;
    }
    bars
}

/// 生成过去 `n` 个交易日的确定性合成个股日线。
pub fn demo_bars(symbol: &str, n: usize) -> Vec<Bar> {
    generate_bars(symbol, n, demo_base_price(symbol), false, 0x9e3779b97f4a7c15)
}

fn index_base(symbol: &str) -> f64 {
    match normalize_symbol(symbol).as_str() {
        "000001" => 3300.0,
        "399001" => 10500.0,
        "399006" => 2150.0,
        "000300" => 3900.0,
        "000905" => 5800.0,
        "000852" => 6100.0,
        "000016" => 2700.0,
        _ => 3000.0,
    }
}

/// 合成指数日线（与个股数据隔离，避免 000001 平安银行/上证指数冲突）。
pub fn demo_index_bars(symbol: &str, n: usize) -> Vec<Bar> {
    generate_bars(symbol, n, index_base(symbol), true, 0x517cc1b727220a95)
}

/// 合成指数行情。
pub fn demo_index_quote(symbol: &str) -> Quote {
    let s = normalize_symbol(symbol);
    let bars = demo_index_bars(&s, 60);
    let last = bars.last().cloned().unwrap_or_default();
    let prev = if bars.len() >= 2 { bars[bars.len() - 2].close } else { last.close };
    let round2 = |x: f64| (x * 100.0).round() / 100.0;
    Quote {
        symbol: s.clone(),
        name: index_name(&s).to_string(),
        price: round2(last.close),
        prev_close: round2(prev),
        open: round2(last.open),
        high: round2(last.high),
        low: round2(last.low),
        change: round2(last.close - prev),
        change_pct: if prev > 0.0 { round2((last.close / prev - 1.0) * 100.0) } else { 0.0 },
        volume: last.volume,
        amount: last.amount,
        turnover: 0.0,
        amplitude: if prev > 0.0 { round2((last.high - last.low) / prev * 100.0) } else { 0.0 },
        high_limit: 0.0,
        low_limit: 0.0,
        is_index: true,
        source: "demo".into(),
        updated_at: today_str(),
        ..Default::default()
    }
}

pub fn demo_fundamentals(symbol: &str) -> Fundamentals {
    let s = normalize_symbol(symbol);
    let mut r = Lcg::new(seed_of(&s) ^ 0x1234567);
    let board = Board::from_symbol(&s);
    // 对数均匀分布：覆盖 20 亿~800 亿流通市值，保证小盘/大盘策略都有足够样本。
    let float_cap = 10f64.powf(r.range(9.3, 11.9));
    let cap = float_cap * r.range(1.05, 1.6);
    let pe = if r.next_f64() < 0.1 { -r.range(5.0, 40.0) } else { r.range(6.0, 55.0) };
    let pb = r.range(0.6, 7.5);
    let roe = r.range(2.0, 26.0);
    let profit_ttm = cap / pe.abs().max(1.0) * if pe < 0.0 { -1.0 } else { 1.0 };
    let assets = cap / r.range(0.4, 1.6) * 1.2;
    let liabilities = assets * r.range(0.2, 0.72);
    let net_margin = r.range(3.0, 32.0);
    let sales = profit_ttm.abs().max(1.0) / (net_margin / 100.0);
    Fundamentals {
        cap,
        float_cap,
        pe,
        pb,
        ps: cap / sales.max(1.0),
        pcf: r.range(4.0, 60.0),
        div_yield: if r.next_f64() < 0.65 { r.range(0.2, 4.5) } else { 0.0 },
        roe,
        gross_margin: r.range(18.0, 62.0),
        net_margin,
        sales_yoy: r.range(-15.0, 45.0),
        profit_yoy: r.range(-25.0, 70.0),
        q_sales_yoy: r.range(-15.0, 55.0),
        q_profit_yoy: r.range(-30.0, 90.0),
        ocf_margin: r.range(-8.0, 28.0),
        assets,
        liabilities,
        profit_ttm,
        ocf_ttm: profit_ttm * r.range(0.5, 1.6),
        profit_growth242: if r.next_f64() < 0.12 { r.range(1000.0, 1800.0) } else { r.range(-30.0, 160.0) },
        ocf_growth242: if r.next_f64() < 0.25 { r.range(10.0, 120.0) } else { r.range(-25.0, 80.0) },
        industry: demo_industry(&s),
        st: false,
        board,
        ..Default::default()
    }
}

pub fn index_name(symbol: &str) -> &'static str {
    match normalize_symbol(symbol).as_str() {
        "000001" => "上证指数",
        "399001" => "深证成指",
        "399006" => "创业板指",
        "000300" => "沪深300",
        "000905" => "中证500",
        "000852" => "中证1000",
        "000016" => "上证50",
        _ => "指数",
    }
}

pub const DEFAULT_INDICES: &[&str] = &["000001", "399001", "399006", "000300", "000905", "000852"];

pub fn demo_quote(symbol: &str) -> Quote {
    let s = normalize_symbol(symbol);
    let bars = demo_bars(&s, 60);
    let last = bars.last().cloned().unwrap_or_default();
    let prev = if bars.len() >= 2 { bars[bars.len() - 2].close } else { last.close };
    let f = demo_fundamentals(&s);
    let is_index = false;
    let name = demo_name(&s);
    let board = Board::from_symbol(&s);
    let lp = crate::util::limit_pct(&s, &name, board);
    let round2 = |x: f64| (x * 100.0).round() / 100.0;
    Quote {
        symbol: s.clone(),
        name,
        price: round2(last.close),
        prev_close: round2(prev),
        open: round2(last.open),
        high: round2(last.high),
        low: round2(last.low),
        change: round2(last.close - prev),
        change_pct: if prev > 0.0 { round2((last.close / prev - 1.0) * 100.0) } else { 0.0 },
        volume: last.volume,
        amount: last.amount,
        turnover: last.turnover,
        amplitude: if prev > 0.0 { round2((last.high - last.low) / prev * 100.0) } else { 0.0 },
        pe: if is_index { 0.0 } else { f.pe },
        pb: if is_index { 0.0 } else { f.pb },
        market_cap: if is_index { 0.0 } else { f.cap },
        float_cap: if is_index { 0.0 } else { f.float_cap },
        volume_ratio: snapshot_extras(&bars).4,
        high_limit: if lp > 0.0 { round2(prev * (1.0 + lp)) } else { 0.0 },
        low_limit: if lp > 0.0 { round2(prev * (1.0 - lp)) } else { 0.0 },
        is_index,
        source: "fixture".into(),
        updated_at: today_str(),
        industry: demo_industry(&s),
        ..Default::default()
    }
}

pub fn demo_snapshot() -> Vec<StockSnapshot> {
    let mut out = Vec::new();
    for (i, (code, name, industry, _)) in STOCKS.iter().enumerate() {
        let bars = demo_bars(code, 80);
        let q = demo_quote(code);
        let f = demo_fundamentals(code);
        let snap = compute_snapshot(&bars);
        let (ch60, ch20, h20, l20, vr) = snapshot_extras(&bars);
        out.push(StockSnapshot {
            symbol: code.to_string(),
            name: name.to_string(),
            price: q.price,
            change_pct: q.change_pct,
            volume: q.volume,
            amount: q.amount,
            turnover: q.turnover,
            volume_ratio: vr,
            pe: f.pe,
            pb: f.pb,
            ps: f.ps,
            market_cap: f.cap,
            float_cap: f.float_cap,
            change_60d: ch60 * 100.0,
            change_20d: ch20 * 100.0,
            high_20d: h20,
            low_20d: l20,
            ma5: snap.ma5,
            ma10: snap.ma10,
            ma20: snap.ma20,
            ma60: snap.ma60,
            rsi14: snap.rsi14,
            macd_hist: snap.macd_hist,
            board: Board::from_symbol(code),
            industry: industry.to_string(),
            concepts: concepts_for(industry, i),
            st: name.contains("ST"),
            div_yield: f.div_yield,
            roe: f.roe,
            sales_yoy: f.sales_yoy,
            profit_yoy: f.profit_yoy,
            net_margin: f.net_margin,
            ..Default::default()
        });
    }
    out
}

fn concepts_for(industry: &str, idx: usize) -> Vec<String> {
    let mut v = vec![industry.to_string()];
    let extras = ["融资融券", "沪股通", "深股通", "人工智能", "新能源", "央企国企改革", "半导体", "消费"];
    v.push(extras[idx % extras.len()].to_string());
    if idx % 3 == 0 {
        v.push(extras[(idx * 2 + 1) % extras.len()].to_string());
    }
    v
}

pub fn demo_limit_up() -> Vec<LimitUpStock> {
    let items = [
        ("000725", "京东方A", 4.73, 10.0, 5, "09:32", "09:32", 0, "电子", "面板涨价", 3.2e8, 8.5, 1.8e11),
        ("002230", "科大讯飞", 57.2, 10.0, 3, "09:41", "10:12", 2, "计算机", "AI 大模型", 1.8e8, 12.1, 1.3e11),
        ("601899", "紫金矿业", 21.45, 10.0, 2, "10:05", "10:05", 0, "有色金属", "金价新高", 5.6e8, 4.2, 5.7e11),
        ("300308", "中际旭创", 162.8, 20.0, 2, "09:45", "14:20", 4, "通信", "光模块订单", 2.4e8, 9.8, 1.6e11),
        ("002594", "比亚迪", 324.5, 10.0, 1, "13:10", "13:10", 0, "汽车", "新能源车销量", 9.1e8, 2.1, 9.4e11),
        ("600887", "伊利股份", 31.35, 10.0, 1, "09:55", "11:02", 1, "食品饮料", "业绩预增", 2.2e8, 3.4, 2.0e11),
        ("300750", "宁德时代", 288.2, 20.0, 1, "10:22", "10:22", 0, "电力设备", "储能大单", 7.8e8, 1.9, 1.2e12),
    ];
    items
        .iter()
        .map(|(code, name, price, pct, streak, ft, lt, opens, ind, reason, seal, turn, cap)| LimitUpStock {
            symbol: code.to_string(),
            name: name.to_string(),
            price: *price,
            change_pct: *pct,
            streak: *streak,
            first_time: ft.to_string(),
            last_time: lt.to_string(),
            open_times: *opens,
            industry: ind.to_string(),
            reason: reason.to_string(),
            seal_amount: *seal,
            turnover: *turn,
            market_cap: *cap,
            ..Default::default()
        })
        .collect()
}

pub fn demo_themes() -> Vec<ThemeInfo> {
    let items = [
        ("AI算力", 4.8, 92.0, 36, "中际旭创", "主升", "海外算力资本开支上修"),
        ("黄金有色", 3.2, 81.0, 28, "紫金矿业", "主升", "金价创历史新高"),
        ("新能源车", 2.1, 72.0, 41, "比亚迪", "发酵", "销量与出口数据超预期"),
        ("半导体", 1.4, 66.0, 33, "北方华创", "轮动", "国产替代加速"),
        ("大消费", -0.6, 42.0, 18, "贵州茅台", "退潮", "需求恢复偏慢"),
        ("光模块", 3.9, 86.0, 15, "中际旭创", "主升", "800G 出货放量"),
    ];
    items
        .iter()
        .map(|(n, pct, heat, up, leader, stage, reason)| ThemeInfo {
            name: n.to_string(),
            change_pct: *pct,
            heat: *heat,
            up_count: *up,
            leader: leader.to_string(),
            stage: stage.to_string(),
            reason: reason.to_string(),
        })
        .collect()
}

pub fn demo_news(symbol: Option<&str>) -> Vec<NewsItem> {
    let sym = symbol.map(normalize_symbol);
    let name = sym.as_deref().map(demo_name).unwrap_or_else(|| "A股市场".into());
    let now = chrono::Local::now();
    let fmt = |h: i64| (now - chrono::Duration::hours(h)).format("%m-%d %H:%M").to_string();
    vec![
        NewsItem {
            title: format!("{name} 近期经营情况与行业景气度跟踪"),
            summary: "公司订单与产能利用率保持稳定，机构关注后续盈利弹性与现金流质量。".into(),
            source: "演示快讯".into(),
            time: fmt(1),
            url: String::new(),
            symbol: sym.clone(),
        },
        NewsItem {
            title: format!("{name} 所在板块今日资金净流入居前"),
            summary: "板块成交活跃度提升，龙头股带动效应明显，短线情绪回暖。".into(),
            source: "演示快讯".into(),
            time: fmt(3),
            url: String::new(),
            symbol: sym.clone(),
        },
        NewsItem {
            title: "央行开展逆回购操作，市场流动性保持合理充裕".into(),
            summary: "资金面平稳，短端利率围绕政策利率波动，权益市场风险偏好边际改善。".into(),
            source: "演示宏观".into(),
            time: fmt(5),
            url: String::new(),
            symbol: None,
        },
        NewsItem {
            title: "北向资金今日净买入，主要流向电子、有色与通信".into(),
            summary: "外资延续结构性加仓，成长与周期资源方向获得增量资金关注。".into(),
            source: "演示资金".into(),
            time: fmt(7),
            url: String::new(),
            symbol: None,
        },
        NewsItem {
            title: format!("{name} 最新公告：董事会审议通过年度经营计划"),
            summary: "公告内容为合成演示，用于展示公告与事件驱动模块。".into(),
            source: "演示公告".into(),
            time: fmt(20),
            url: String::new(),
            symbol: sym.clone(),
        },
    ]
}

pub fn demo_dataset() -> Dataset {
    let series: Vec<StockSeries> = STOCKS
        .iter()
        .take(18)
        .map(|(code, name, _, _)| StockSeries {
            symbol: code.to_string(),
            name: name.to_string(),
            bars: demo_bars(code, 320),
            fundamentals: demo_fundamentals(code),
            pit: Vec::new(),
        })
        .collect();
    let calendar = series
        .first()
        .map(|s| s.bars.iter().map(|b| b.date.clone()).collect())
        .unwrap_or_default();
    Dataset {
        id: "demo".into(),
        name: "合成行情（离线演示）".into(),
        source: "synthetic".into(),
        series,
        calendar,
    }
}

pub struct DemoProvider;

impl MarketDataProvider for DemoProvider {
    fn name(&self) -> &'static str {
        "demo"
    }

    fn quotes(&self, symbols: &[String]) -> Result<Vec<Quote>, String> {
        Ok(symbols.iter().map(|s| demo_quote(s)).collect())
    }

    fn kline(&self, symbol: &str, _period: Period, limit: usize) -> Result<Vec<Bar>, String> {
        Ok(demo_bars(symbol, limit.clamp(30, 480)))
    }

    fn indices(&self) -> Result<Vec<Quote>, String> {
        Ok(DEFAULT_INDICES.iter().map(|s| demo_index_quote(s)).collect())
    }

    fn market_snapshot(&self) -> Result<Vec<StockSnapshot>, String> {
        Ok(demo_snapshot())
    }

    fn limit_up_pool(&self) -> Result<Vec<LimitUpStock>, String> {
        Ok(demo_limit_up())
    }

    fn themes(&self) -> Result<Vec<ThemeInfo>, String> {
        Ok(demo_themes())
    }

    fn news(&self, symbol: Option<&str>) -> Result<Vec<NewsItem>, String> {
        Ok(demo_news(symbol))
    }
}



/// 测试用股票上下文（含真实形状的 F10/资金流/研报/公告，供 agents/research 单测使用）。
pub fn sample_stock_context() -> crate::providers::service::StockContext {
    use crate::decision::{build_dashboard, DecisionInput};
    use crate::indicators::{chip_distribution, compute_snapshot};
    use crate::signal::{evaluate, Sensitivity};
    let symbol = "600519";
    let bars = demo_bars(symbol, 260);
    let quote = demo_quote(symbol);
    let indicators = compute_snapshot(&bars);
    let chip = chip_distribution(&bars, 120);
    let signal = evaluate(&bars, symbol, "贵州茅台", Sensitivity::Standard);
    let news = demo_news(Some(symbol));
    let dashboard = build_dashboard(DecisionInput { quote: &quote, bars: &bars, ind: &indicators, chip: &chip, signal: &signal, news: &news });
    let mut fundamentals = demo_fundamentals(symbol);
    fundamentals.report_date = "2026-09-30".into();
    fundamentals.report_type = "2026三季报".into();
    fundamentals.eps = 51.53;
    fundamentals.bvps = 191.35;
    fundamentals.revenue_ttm = 1.6e11;
    fundamentals.net_profit = 7.8e10;
    fundamentals.deducted_profit = 7.7e10;
    fundamentals.total_shares = 1.25e9;
    fundamentals.float_shares = 1.25e9;
    let profile = CompanyProfile {
        symbol: symbol.into(),
        name: "贵州茅台".into(),
        full_name: "贵州茅台酒股份有限公司".into(),
        industry: "食品饮料".into(),
        profile: "高端白酒龙头".into(),
        main_business: "茅台酒及系列酒的生产与销售".into(),
        listing_date: "2001-08-27".into(),
        control_holder: "中国贵州茅台酒厂(集团)有限责任公司".into(),
        control_ratio: 54.5,
        concepts: vec!["白酒".into(), "超级品牌".into(), "沪股通".into()],
        source: "fixture".into(),
        ..Default::default()
    };
    let f10 = F10Snapshot {
        symbol: symbol.into(),
        fundamentals: Some(fundamentals.clone()),
        history: Vec::new(),
        profile: Some(profile),
        holders: vec![HolderItem { report_date: "2026-09-30".into(), name: "中国贵州茅台酒厂(集团)有限责任公司".into(), hold_num: 6.8e8, hold_ratio: 54.5, change: "不变".into(), rank: 1, holder_type: "其它".into() }],
        dividends: vec![DividendRecord { report_date: "2026-09-30".into(), ex_date: "2026-12-18".into(), plan: "10派256.00元".into(), cash_per_10: 256.0, progress: "实施分配".into(), ..Default::default() }],
        core_themes: vec![CoreTheme { code: "BK1".into(), name: "白酒".into(), reason: "高端白酒龙头".into(), rank: 1 }],
        lockups: Vec::new(),
        source: "fixture".into(),
        fetched_at: "2026-12-23 12:00:00".into(),
    };
    let flow = MoneyFlow {
        symbol: symbol.into(),
        latest: FlowPoint { date: "2026-12-23".into(), main: 4.94e7, small: -1.38e5, medium: -4.93e7, large: 8.7e7, super_large: -3.76e7 },
        history: vec![FlowPoint { date: "2026-12-23".into(), main: 4.94e7, ..Default::default() }],
        source: "fixture".into(),
        updated_at: "2026-12-23 12:00:00".into(),
    };
    let reports = vec![ResearchReportItem {
        title: "利润略超预期".into(),
        stock_name: "贵州茅台".into(),
        stock_code: symbol.into(),
        org: "中邮证券".into(),
        publish_date: "2026-11-19".into(),
        rating: "买入".into(),
        eps_this_year: 66.87,
        pe_this_year: 21.5,
        ..Default::default()
    }];
    let lhb = LhbItem { symbol: symbol.into(), name: "贵州茅台".into(), date: "2026-12-22".into(), net_buy: 1.2e8, reason: "日涨幅偏离值达7%".into(), ..Default::default() };
    crate::providers::service::StockContext {
        quote,
        bars,
        indicators,
        chip,
        signal,
        dashboard,
        news,
        sensitivity: Sensitivity::Standard,
        fundamentals: Some(fundamentals),
        f10: Some(f10),
        flow: Some(flow),
        intraday: None,
        reports,
        announcements: Vec::new(),
        lhb: Some(lhb),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn demo_is_deterministic_and_valid() {
        let a = demo_bars("600519", 60);
        let b = demo_bars("600519", 60);
        assert_eq!(a.len(), 60);
        assert_eq!(a.last().unwrap().close, b.last().unwrap().close);
        for bar in &a {
            assert!(bar.high >= bar.open && bar.high >= bar.close);
            assert!(bar.low <= bar.open && bar.low <= bar.close);
            assert!(bar.volume > 0.0);
        }
        let q = demo_quote("600519");
        assert!(q.price > 0.0 && q.name == "贵州茅台");
        let snap = demo_snapshot();
        assert!(snap.len() >= 25);
    }

    #[test]
    fn demo_dataset_has_enough_history() {
        let ds = demo_dataset();
        assert_eq!(ds.series.len(), 18);
        assert!(ds.series[0].bars.len() >= 250);
        assert!(!ds.calendar.is_empty());
    }
}
