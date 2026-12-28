<div align="center">
<img src="docs/assets/hero.png" alt="atw — A-share research, natively" width="100%" />

# atw

**Astock Trading Workbench — A-share research, natively.**

Real-time A-share data · SQLite history · professional K-line workspace · screening · backtesting · multi-agent research · portfolio risk — one native binary for Windows.

<a href="https://github.com/yaoyue123/atw/releases/latest"><img src="https://img.shields.io/badge/Download-atw--portable--win64-2563eb?style=for-the-badge&logo=windows&logoColor=white" alt="Download atw portable win64" height="40"></a>
<a href="https://github.com/yaoyue123/atw"><img src="https://img.shields.io/github/stars/yaoyue123/atw?style=for-the-badge&logo=github&label=Star" alt="GitHub stars" height="40"></a>

[Website](https://yaoyue123.github.io/atw/) · [中文文档](README.zh-CN.md) · [Features](#features) · [Screenshots](#screenshots) · [Quick Start](#quick-start) · [Architecture](#architecture) · [API & MCP](#local-api--mcp) · [Build from Source](#build-from-source)

![Platform](https://img.shields.io/badge/platform-Windows%2010%2F11-0078D4)
![Rust](https://img.shields.io/badge/Rust-2024%20edition-orange)
![UI](https://img.shields.io/badge/UI-GPUI-0ea5e9)
![Storage](https://img.shields.io/badge/storage-SQLite-003B57)
![License](https://img.shields.io/badge/license-MIT-green)
![Release](https://img.shields.io/github/v/release/yaoyue123/atw?color=6c5ce7)

</div>

## Overview

**atw (Astock Trading Workbench)** is a single-binary desktop terminal for China A-share market research. It combines live market data, a professional K-line workspace, screening, factor research, backtesting, AI agents and portfolio analytics in one native application — with no Python, Node.js or external database service required.

- **Real data only** — market quotes, K-lines, intraday data, order book, limit-up pools, sectors, capital flow, Dragon-Tiger list, F10 fundamentals, announcements, reports and news come from public A-share data interfaces. There are no synthetic fallbacks; source errors are surfaced explicitly.
- **Local history database** — full-market daily K-lines and intraday snapshots are cached in a bundled SQLite database (`data/atw.db`), shared by charts, screeners, factors, backtests and RL experiments.
- **Native desktop speed** — GPUI renders charts and dense financial tables on the GPU; Rust owns networking, parsing, indicators and storage in one process.
- **Optional DeepSeek AI** — bring your own API key to enable multi-agent analysis, deep research reports, natural-language stock screening, AI chat and portfolio reviews. All rule-based features work without a key.
- **Automation-ready** — a local read-only REST API and a 43-tool MCP server expose the same data and workflows as the desktop UI.

## Features

| Module | Capabilities |
|---|---|
| Market Overview | Major indices, market breadth and turnover, watchlist, sentiment, limit-up ladder, top gainers/losers, most active stocks, hot sectors, main capital flow, Dragon-Tiger list, 7×24 news |
| Stock Workspace | Daily/weekly/monthly K-lines (30/60/120/250/500 bars), MA5/10/20/60, volume, MACD/KDJ/RSI, crosshair OHLC tooltip, intraday chart, 5-level order book, 19 technical indicators, capital & chips, F10 financials, announcements and broker reports, 19 signal routes, decision dashboard |
| Smart Screener | 12 built-in strategies, full-market snapshot, technical filters, F10 verification, 9-factor scoring, risk controls, AI re-ranking and natural-language screening |
| AI Assistant | Research Q&A grounded in live stock/market context, plus natural-language stock screening (问财) |
| Signal & Alerts | Price, change %, volume ratio and signal alerts with trigger history and configurable sensitivity |
| Quant Lab | 41 backtest strategies, 65 factors and reinforcement-learning experiments, using the SQLite history database and cached fundamentals |
| Multi-Agent Research | Parallel analysts, bull/bear debate, risk control and manager decision; historical calls scored against 5-day returns |
| Deep Research | Six-stage research reports with evidence ledger, calculations, conflicts and data gaps; archived as JSON/Markdown |
| Short-Term Review | Limit-up, failed-board, limit-down and previous-day limit-up pools, sentiment cycle, consecutive-board ladder, sector rotation, Dragon-Tiger list, news, journal and next-day verification |
| Portfolio & Journal | Trade replay, holdings, returns, drawdown, VaR/ES, risk contribution, correlations, stress tests, AI diagnosis |
| News Center | 7×24 flash news, announcements, industry/macro research and Dragon-Tiger list |
| Settings | Dark/light theme, proxy and refresh interval, SQLite history database status and retention, provider health, DeepSeek and local REST/MCP |

## Screenshots

![atw dark dashboard — A-share market overview](docs/screenshots/01_dashboard_dark.png)

| Stock K-line & intraday | Technical indicators |
|---|---|
| ![atw stock K-line charts](docs/screenshots/02_stock_kline.png) | ![atw technical indicators](docs/screenshots/03_technical_indicators.png) |

| Quant lab & backtesting | Deep research |
|---|---|
| ![atw backtesting and factor lab](docs/screenshots/04_quant.png) | ![atw deep research report](docs/screenshots/08_research.png) |

More screenshots: [light theme](docs/screenshots/12_dashboard_light.png), [screener](docs/screenshots/05_screen.png), [AI assistant](docs/screenshots/06_ai.png), [multi-agent research](docs/screenshots/07_agents.png), [review](docs/screenshots/09_review.png), [portfolio](docs/screenshots/10_portfolio.png), [settings](docs/screenshots/11_settings.png), [news](docs/screenshots/13_news.png).

## Quick Start

### Portable package (Windows)

1. Download `atw-portable-win64.zip` from **Releases**.
2. Extract it and run `atw.exe`.
3. Data is stored next to the executable in `data/` (`atw.db`, `settings.json`, `local-api.json`). Set `ATW_HOME` to use another data directory.
4. No runtime installation is required. The bundled SQLite database already contains full-market daily K-line history; on first launch atw refreshes it in the background.

### DeepSeek (optional)

Open **Settings → DeepSeek**, enter your API key (or set the `DEEPSEEK_API_KEY` environment variable), and test the connection. The default endpoint is `https://api.deepseek.com` and the default model is `deepseek-flash`. The key is stored locally in `data/settings.json` and is never committed to the repository.

## Architecture

```
atw/
├── crates/core/          library: providers, SQLite, indicators, engines, AI, workflows, REST/MCP
│   └── src/
│       ├── providers/    capability chains: quotes, K-lines, market, news, fundamentals
│       ├── db.rs         SQLite schema, WAL, transactions, history sync
│       ├── screener.rs   strategy filters and scoring
│       ├── backtest.rs   backtest engine and 41-strategy catalog
│       ├── factor_lab.rs factor calculations
│       ├── rl.rs         reinforcement-learning experiments
│       ├── ai.rs         DeepSeek client and prompts
│       ├── research.rs   multi-agent and deep research
│       ├── portfolio.rs  portfolio risk analytics
│       ├── review.rs     short-term review
│       ├── api.rs        local REST + MCP server
│       └── workflows.rs  shared orchestration for UI and API
├── crates/app/           GPUI desktop application (12 pages, theme, chart, widgets)
├── docs/                 screenshots and design notes
└── 使用说明.txt           portable usage guide (Chinese)
```

The core crate is UI-independent. Pages only render state and dispatch actions; the same `workflows` layer powers the desktop UI, REST endpoints and MCP tools. Market data flows through capability chains with retry/circuit-breaker behavior, then into an in-memory TTL cache and the SQLite history store. See [Chinese design notes](docs/DESIGN.zh-CN.md) for the detailed data-source and engine design.

### SQLite history store

- Database file: `data/atw.db` (bundled `rusqlite`, WAL mode).
- `bars(symbol, period, trade_date)` stores open/high/low/close/volume/amount/turnover/change %, amplitude and volume ratio for daily, weekly and monthly bars.
- Default retention: 365 calendar days for daily bars (configurable 30–3650 days); full available history is fetched on demand for weekly/monthly views.
- Full-market sync covers ~5,500 A-share symbols. Backtests, RL, factors, charts and screeners read the same history database, so research is reproducible without re-downloading data.
- Caches for F10 and full-market snapshots live in SQLite as well; small configuration files remain readable JSON.

## Local API & MCP

The desktop app starts a local API at `http://127.0.0.1:32170` by default (port is configurable; it advances if occupied). It is read-only and shares the same data and workflows as the UI. Every endpoint except `/health` requires:

```http
Authorization: Bearer <token>
```

The token is generated in `data/local-api.json` and shown in **Settings → Local API / MCP**. MCP clients connect to `http://127.0.0.1:<port>/mcp` over HTTP.

```json
{
  "mcpServers": {
    "atw": {
      "type": "http",
      "url": "http://127.0.0.1:32170/mcp",
      "headers": { "Authorization": "Bearer <token>" }
    }
  }
}
```

## Build from Source

Requirements: Rust stable toolchain, Windows 10/11 x64. The MSVC or GNU Windows Rust toolchain can be used; the project uses GPUI 0.2.2 and bundled SQLite.

```powershell
git clone https://github.com/yaoyue123/atw.git
cd atw
cargo test -p atw-core
cargo build --release -p atw
```

The executable is written to `target/release/atw.exe`. If the repository path contains non-ASCII characters, point `CARGO_TARGET_DIR` to an ASCII path:

```powershell
$env:CARGO_TARGET_DIR = "C:/temp/atw-target"
cargo test -p atw-core
cargo build --release -p atw
```

Test fixtures are compiled only under `#[cfg(test)]`; the release binary contains no demo market data. Current test suite: **45 tests** covering indicators, signals, strategies, backtesting, RL, factors, agents, research, portfolio, storage, provider parsers and SQLite history operations.

## Data, Limitations & Disclaimer

- Market and reference data come from public Eastmoney and Tencent interfaces. They may be delayed, rate-limited or temporarily unavailable; atw reports provider errors instead of substituting synthetic values.
- K-line history in the bundled database is a snapshot; run the app or use the history sync action to refresh it.
- AI outputs are generated by third-party models when configured and may be inaccurate. Verify all data independently.
- This project is for research and learning only. It is **not investment advice** and does not guarantee returns.
- atw is an independent project and is not affiliated with any exchange, broker or data vendor.

## License

[MIT](LICENSE) © 2026 yaoyue123
