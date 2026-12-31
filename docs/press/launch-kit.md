# Vernier·微尔 launch kit

Canonical link: https://github.com/yaoyue123/vernier
Website: https://yaoyue123.github.io/vernier/
Release: https://github.com/yaoyue123/vernier/releases/latest

## One-liner
Vernier·微尔 (formerly ATW) — A-share research, natively. 量出零头看清市场 · Measure every tick. See the market clearly. Real-time A-share data, SQLite history, K-line workspace, screening, 41 backtest strategies, DeepSeek agents and a 44-tool MCP server in one native Rust + GPUI binary for Windows.

## Short description (150 chars)
Open-source A-share research terminal for Windows: real data, SQLite history, backtests, DeepSeek agents and local MCP. Vernier·微尔, formerly ATW. Rust + GPUI, MIT.

## X / Twitter
I built Vernier·微尔 (formerly ATW) — a native A-share research terminal in Rust + GPUI. 量出零头看清市场.

- Real-time quotes, K-lines, intraday and order book
- Full-market screener + 41 backtest strategies + 65 factors on local SQLite history
- DeepSeek multi-agent research and deep reports
- Local REST + 44 MCP tools
- Windows portable, single exe, MIT

https://github.com/yaoyue123/vernier

#rust #gpui #ashare #quant #opensource

## Hacker News (Show HN)
Title: Show HN: Vernier – Native A-share research terminal in Rust and GPUI

Body:
Vernier is a Windows desktop workbench for China A-share research. It combines real-time market data, a K-line workspace, a full-market screener, backtesting, factor research, optional DeepSeek multi-agent analysis, portfolio risk analytics, and a local REST/MCP API in a single Rust binary.

A few implementation notes:
- GPUI 0.3 + GPUI Component 1.2 for the native UI; charts and dense tables render on the GPU.
- Relations are stored in SQLite (WAL); full-market daily/weekly/monthly bars and snapshot caches are shared by charts, screeners, factors and backtests.
- Providers are capability chains with retries, TTL caching and circuit breakers.
- Optional DeepSeek key enables AI chat, natural-language screening, multi-agent analysis and deep research.
- Local read-only REST API + 44 MCP tools share the same workflows as the UI.

Repo: https://github.com/yaoyue123/vernier
Portable Windows build: https://github.com/yaoyue123/vernier/releases/latest

It is an independent research project, not investment advice. Feedback welcome.

## Reddit (r/SideProject or similar)
Title: I built a native A-share research terminal in Rust + GPUI

I wanted a desktop research workspace for China A-shares that didn't depend on a browser stack or Python runtime, so I built Vernier.

It has real-time quotes and K-lines, a full-market screener, 41 backtest strategies, 65 factors, a local SQLite history database, optional DeepSeek multi-agent research, portfolio risk analytics and a local MCP API.

It's a single portable Windows exe (MIT), with local SQLite history and a local MCP server.

Repo + download: https://github.com/yaoyue123/vernier

## Product Hunt
Tagline: A-share research, natively.
Description: Open-source Windows terminal for China A-share research. Real market data, K-line workspace, screening, 41 backtest strategies, 65 factors, SQLite history, DeepSeek agents and local MCP. Built with Rust, GPUI and SQLite.
Links: GitHub + website + latest release.

## V2EX (分享创造)
标题：开源了一个 Rust + GPUI 的原生 A 股投研终端 Vernier·微尔（曾用名 ATW）

正文：
做了一个 Windows 原生 A 股投研工作台 Vernier·微尔（曾用名 ATW），口号是「量出零头看清市场」，想解决浏览器套壳 + Python 环境依赖的问题。

- 真实行情/K线/分时/五档/涨停池/板块/资金流/龙虎榜/F10/公告研报/资讯
- 全市场选股、41 个回测策略、65 个因子、SQLite 历史库（图表/选股/因子/回测共用）
- 可选 DeepSeek：AI 问答、问财选股、多智能体研究、深度研究
- 本地只读 REST API + 44 个 MCP 工具
- 单 exe 便携版，MIT 开源

项目：https://github.com/yaoyue123/vernier
主页：https://yaoyue123.github.io/vernier/
下载：https://github.com/yaoyue123/vernier/releases/latest

单 exe 便携运行，内置 SQLite 历史库与本地 MCP 服务。不是投资建议，欢迎反馈。

## 掘金 / Linux.do
标题：用 Rust + GPUI 写了一个原生 A 股投研终端 Vernier·微尔（开源 / 单 exe / SQLite / MCP）

正文：介绍真实数据源能力链、SQLite 历史库、41 策略回测、65 因子、GPUI 图表与 MCP 接口；附 GitHub、主页和 release 链接。避免重复贴宣传语，按社区规则放在「分享创造 / 开发调优」等合适节点，每个社区只发一次。

## 配图
- docs/assets/hero.png（banner / OG）
- docs/screenshots/01_dashboard_dark.png（深色总览）
- docs/screenshots/02_stock_kline.png（K 线）
- docs/screenshots/04_quant.png（量化回测）
- docs/screenshots/08_research.png（深度研究）
