<div align="center">
<img src="docs/assets/hero.png" alt="atw — A股投研,原生桌面体验" width="100%" />

# atw

**Astock Trading Workbench — A 股研究,天生原生。**

实时 A 股数据 · SQLite 历史库 · 专业 K 线工作区 · 智能选股 · 量化回测 · 多智能体研究 · 持仓风险 — 一个 Windows 原生二进制应用。

<a href="https://github.com/yaoyue123/atw/releases/latest"><img src="https://img.shields.io/badge/Download-atw--portable--win64-2563eb?style=for-the-badge&logo=windows&logoColor=white" alt="下载 atw portable win64" height="40"></a>
<a href="https://github.com/yaoyue123/atw"><img src="https://img.shields.io/github/stars/yaoyue123/atw?style=for-the-badge&logo=github&label=Star" alt="GitHub stars" height="40"></a>

[官网](https://yaoyue123.github.io/atw/) · [English](README.md) · [核心功能](#核心功能) · [界面](#界面) · [快速开始](#快速开始) · [架构](#架构) · [本地-API--MCP](#本地-api--mcp) · [从源码构建](#从源码构建)

![Platform](https://img.shields.io/badge/platform-Windows%2010%2F11-0078D4)
![Rust](https://img.shields.io/badge/Rust-2024%20edition-orange)
![UI](https://img.shields.io/badge/UI-GPUI-0ea5e9)
![Storage](https://img.shields.io/badge/storage-SQLite-003B57)
![License](https://img.shields.io/badge/license-MIT-green)
![Release](https://img.shields.io/github/v/release/yaoyue123/atw?color=6c5ce7)

</div>

## 概述

**atw（Astock Trading Workbench）** 是面向中国 A 股市场的原生桌面投研终端，把行情、K 线、选股、因子、回测、AI 分析、复盘和持仓风险整合在一个进程中，无需 Python、Node.js 或外部数据库服务。

- **全部真实数据**：行情、K 线、分时、五档盘口、涨停池、板块、资金流、龙虎榜、F10 财务、公告、研报和资讯均来自公开 A 股数据接口；不做演示数据回退，源站异常会明确显示。
- **内置 SQLite 历史库**：全市场日 K、周/月 K 和快照缓存持久化到 `data/atw.db`，图表、选股、因子、回测与强化学习共享同一份历史数据。
- **原生性能**：GPUI 负责 GPU 渲染的图表和高密度行情表格；Rust 统一处理网络、解析、指标和存储。
- **可选 DeepSeek AI**：在设置中填写自己的 API Key 后可启用多智能体分析、深度研究、AI 问答、自然语言选股和持仓/复盘诊断；不配置时规则功能完整可用。
- **面向自动化**：本地只读 REST API 与 43 个 MCP 工具，与桌面界面共用同一套服务和工作流。

## 核心功能

| 模块 | 能力 |
|---|---|
| 行情总览 | 指数、全市场涨跌与成交额、自选、市场情绪、涨停梯队、涨跌幅/成交额榜、热门板块、主力资金、龙虎榜、7×24 快讯 |
| 个股行情 | 日/周/月 K 线（30/60/120/250/500 根）、MA5/10/20/60、成交量、MACD/KDJ/RSI、鼠标十字光标 OHLC、分时、五档盘口、技术指标、资金筹码、财务 F10、公告研报、19 路信号、决策面板与 AI 点评 |
| 智能选股 | 12 个内置策略：全市场快照 → 技术面过滤 → F10 基本面核验 → 9 因子评分 → 风险控制；支持 AI 重排与自然语言选股 |
| AI 助手 | 接入实时个股/行情上下文的投研问答，以及自然语言选股（问财） |
| 信号预警 | 价格、涨跌幅、量比、信号条件预警与触发记录，支持敏感/标准/严格三档 |
| 量化工坊 | 41 个回测策略、65 个因子、强化学习实验，优先读取 SQLite 历史行情与缓存财务数据 |
| 多智能体研究 | 多角色并行分析、多空辩论、风控和经理决策；历史决策按 5 日收益结算 |
| 深度研究 | 六阶段研究报告、证据台账、计算记录、冲突与数据缺口，自动归档为 JSON/Markdown |
| 短线复盘 | 涨停/炸板/跌停/昨日涨停池、情绪周期、连板天梯、板块轮动、龙虎榜、快讯、交易日志与次日验证 |
| 持仓日志 | 交易流水回放、持仓、收益与回撤、VaR/ES、风险贡献、相关性、压力测试、AI 诊断 |
| 资讯中心 | 7×24 快讯、公告、行业/宏观研报、龙虎榜 |
| 系统设置 | 深浅主题、代理与刷新、SQLite 历史行情数据库状态/保留天数/同步、数据源健康、DeepSeek、本地 REST/MCP |

## 界面

![atw 深色行情总览](docs/screenshots/01_dashboard_dark.png)

| 个股 K 线与分时 | 技术指标 |
|---|---|
| ![atw 个股 K 线](docs/screenshots/02_stock_kline.png) | ![atw 技术指标](docs/screenshots/03_technical_indicators.png) |

| 量化工坊与回测 | 深度研究 |
|---|---|
| ![atw 量化回测](docs/screenshots/04_quant.png) | ![atw 深度研究报告](docs/screenshots/08_research.png) |

更多界面：[浅色主题](docs/screenshots/12_dashboard_light.png)、[智能选股](docs/screenshots/05_screen.png)、[AI 助手](docs/screenshots/06_ai.png)、[多智能体](docs/screenshots/07_agents.png)、[短线复盘](docs/screenshots/09_review.png)、[持仓日志](docs/screenshots/10_portfolio.png)、[系统设置](docs/screenshots/11_settings.png)、[资讯中心](docs/screenshots/13_news.png)。

## 快速开始

### Windows 便携版

1. 从 **Releases** 下载 `atw-portable-win64.zip`。
2. 解压后运行 `atw.exe`。
3. 数据保存在程序同目录的 `data/`（`atw.db`、`settings.json`、`local-api.json`），也可用 `ATW_HOME` 指定其他目录。
4. 不需要安装任何运行时；发布包内置 SQLite 历史行情库，首次启动会在后台自动刷新。

### DeepSeek（可选）

打开 **系统设置 → DeepSeek**，填写 API Key（或设置环境变量 `DEEPSEEK_API_KEY`）并测试连接。默认 Base URL 为 `https://api.deepseek.com`，默认模型为 `deepseek-flash`。Key 只保存在本机 `data/settings.json`，不会进入仓库。

## 架构

```
atw/
├── crates/core/          核心库：数据源、SQLite、指标、策略、AI、工作流、REST/MCP
│   └── src/
│       ├── providers/    行情、K 线、市场、资讯、财务能力链
│       ├── db.rs         SQLite 表结构、WAL、事务、历史行情同步
│       ├── screener.rs   选股策略与评分
│       ├── backtest.rs   回测引擎与 41 策略目录
│       ├── factor_lab.rs 因子计算
│       ├── rl.rs         强化学习实验
│       ├── ai.rs         DeepSeek 客户端与提示词
│       ├── research.rs   多智能体与深度研究
│       ├── portfolio.rs  持仓与风险分析
│       ├── review.rs     短线复盘
│       ├── api.rs        本地 REST 与 MCP 服务
│       └── workflows.rs  界面与 API 共用的编排层
├── crates/app/           GPUI 桌面应用（12 个页面、主题、图表、控件）
├── docs/                 设计说明与截图
└── 使用说明.txt           便携版使用说明
```

核心库不依赖界面。页面只负责渲染和交互，`workflows` 同时服务桌面界面、本地 REST 和 MCP 工具；能力链统一处理重试、熔断与降级，结果先进入内存 TTL 缓存，再持久化到 SQLite 历史库。详细设计见 [设计说明](docs/DESIGN.zh-CN.md)。

### SQLite 历史行情库

- 数据库文件：`data/atw.db`（内置 `rusqlite`，WAL 模式）。
- `bars(symbol, period, trade_date)` 存储日/周/月 K 线的开高低收、成交量、成交额、换手率、涨跌幅、振幅和量比。
- 日 K 默认保留最近 365 个自然日（可在 30–3650 天之间调整）；周/月 K 按需补齐可得历史。
- 全市场同步覆盖约 5500 只 A 股；图表、选股、因子、回测与 RL 共享同一份历史数据库。
- F10 与全市场快照等缓存也存入 SQLite；小体量配置仍保持可读的 JSON 文件。

## 本地 API / MCP

应用默认在 `http://127.0.0.1:32170` 启动本地只读 API（端口可配置，占用时自动顺延），与界面共用同一套数据和编排。除 `/health` 外均需携带：

```http
Authorization: Bearer <token>
```

Token 保存在 `data/local-api.json`，也可在 **系统设置 → 本地 API / MCP** 查看。MCP 客户端通过 HTTP 连接 `http://127.0.0.1:<port>/mcp`：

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

## 从源码构建

需要 Rust stable 工具链与 Windows 10/11 x64。项目使用 GPUI 0.2.2 与 bundled SQLite，MSVC 或 GNU Windows 工具链均可。

```powershell
git clone https://github.com/yaoyue123/atw.git
cd atw
cargo test -p atw-core
cargo build --release -p atw
```

可执行文件位于 `target/release/atw.exe`。如果仓库路径包含非 ASCII 字符，请将 `CARGO_TARGET_DIR` 指向 ASCII 路径：

```powershell
$env:CARGO_TARGET_DIR = "C:/temp/atw-target"
cargo test -p atw-core
cargo build --release -p atw
```

测试夹具只存在于 `#[cfg(test)]`，发布二进制不包含演示行情。当前共 **45 项测试**，覆盖指标、信号、策略、回测、RL、因子、智能体、研究、组合、存储、接口解析和 SQLite 历史数据库操作。

## 数据、限制与免责声明

- 行情与参考数据来自公开的东方财富、腾讯接口，可能存在延迟、限流或临时不可用；atw 会明确报告数据源错误，不生成替代数字。
- 发布包内置的 K 线历史是快照，可运行应用或在设置页手动同步刷新。
- 配置后 AI 输出由第三方模型生成，可能不准确，请独立核验。
- 本项目仅用于研究与学习，不构成投资建议，不承诺收益。
- atw 是独立开源项目，与任何交易所、券商或数据供应商无隶属关系。

## 许可证

[MIT](LICENSE) © 2026 yaoyue123
