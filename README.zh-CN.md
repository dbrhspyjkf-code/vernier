<div align="center">
<img src="docs/assets/hero.png" alt="atw — A 股研究,天生原生" width="100%" />

# atw

**Windows 原生 A 股投研终端,纯 Rust + GPUI 从零构建。**

真实数据,不做演示回退。一个便携 exe。<br>
实时行情 · 专业 K 线 · 智能选股 · 41 策略回测 · DeepSeek 多智能体 · 本地 MCP。

<a href="https://github.com/yaoyue123/atw/releases/latest"><img src="https://img.shields.io/badge/Download-atw--portable--win64-2563eb?style=for-the-badge&logo=windows&logoColor=white" alt="下载 atw portable win64" height="40"></a>
<a href="https://github.com/yaoyue123/atw"><img src="https://img.shields.io/github/stars/yaoyue123/atw?style=for-the-badge&logo=github&label=Star" alt="GitHub stars" height="40"></a>
<a href="https://yaoyue123.github.io/atw/"><img src="https://img.shields.io/badge/Website-atw-111827?style=for-the-badge&logo=githubpages&logoColor=white" alt="atw 官网" height="40"></a>

[官网](https://yaoyue123.github.io/atw/) · [English](README.md) · [界面](#界面) · [核心功能](#核心功能) · [快速开始](#快速开始) · [架构](#架构) · [本地-API--MCP](#本地-api--mcp)

![Platform](https://img.shields.io/badge/platform-Windows%2010%2F11-0078D4)
![Rust](https://img.shields.io/badge/Rust-2024%20edition-orange)
![UI](https://img.shields.io/badge/UI-GPUI-0ea5e9)
![Storage](https://img.shields.io/badge/storage-SQLite-003B57)
![License](https://img.shields.io/badge/license-MIT-green)
![Release](https://img.shields.io/github/v/release/yaoyue123/atw?color=6c5ce7)
![Downloads](https://img.shields.io/github/downloads/yaoyue123/atw/total?label=downloads&color=22c55e)

<sub>5,500+ 只 A 股 · 41 个回测策略 · 65 个因子 · 19 个技术指标 · 43 个 MCP 工具</sub>

</div>

> **一句话:** 当 K 线终端、选股器、量化回测实验室和 AI 研究台共用同一个进程、同一个 SQLite 历史库和同一套本地 API,你得到的就是 atw。不用 Python,不用 Node,不用浏览器标签页。

## 你能得到什么

- **真实数据,不做演示回退。** 行情、K 线、分时、五档盘口、涨停池、板块、资金流、龙虎榜、F10、公告、研报和资讯均来自公开 A 股数据源;源站异常会明确提示,绝不用合成数字替代。
- **专业 K 线工作区。** 日/周/月 K 线、MA5/10/20/60、成交量、MACD/KDJ/RSI、鼠标十字光标 OHLC、分时图、19 个技术指标和决策面板。
- **选股到回测闭环。** 12 个选股策略基于全市场快照、9 因子评分;41 个回测策略、65 个因子和强化学习实验直接读取本地 SQLite 历史库。
- **DeepSeek 按需启用。** AI 问答、问财选股、多智能体研究、六阶段深度报告、持仓与复盘诊断;不配置 Key,规则功能照样完整可用。
- **原生自动化。** 本地只读 REST API 和 43 个 MCP 工具与桌面端共用同一套服务和工作流。

## 界面

| 个股工作区 — K 线、均线、成交量、十字光标 | 量化工坊 — 41 个回测策略、65 个因子、强化学习 |
|---|---|
| ![atw 个股 K 线工作区](docs/screenshots/02_stock_kline.png) | ![atw 量化工坊](docs/screenshots/04_quant.png) |
| **深度研究** — 证据台账、计算记录与数据缺口 | **智能选股** — 全市场过滤与因子评分 |
| ![atw 深度研究报告](docs/screenshots/08_research.png) | ![atw 智能选股](docs/screenshots/05_screen.png) |

更多界面:[技术指标](docs/screenshots/03_technical_indicators.png) · [AI 助手](docs/screenshots/06_ai.png) · [多智能体研究](docs/screenshots/07_agents.png) · [短线复盘](docs/screenshots/09_review.png) · [持仓](docs/screenshots/10_portfolio.png) · [资讯](docs/screenshots/13_news.png) · [设置](docs/screenshots/11_settings.png) · [浅色主题](docs/screenshots/12_dashboard_light.png)。

## 核心功能

| 模块 | 能力 |
|---|---|
| 行情总览 | 指数、全市场涨跌与成交额、自选、市场情绪、涨停梯队、涨跌幅/成交额榜、热门板块、主力资金、龙虎榜、7×24 快讯 |
| 个股行情 | 日/周/月 K 线(30/60/120/250/500 根)、MA5/10/20/60、成交量、MACD/KDJ/RSI、鼠标十字光标 OHLC、分时、五档盘口、技术指标、资金筹码、财务 F10、公告研报、19 路信号、决策面板与 AI 点评 |
| 智能选股 | 12 个内置策略:全市场快照 → 技术面过滤 → F10 基本面核验 → 9 因子评分 → 风险控制;支持 AI 重排与自然语言选股 |
| AI 助手 | 接入实时个股/行情上下文的投研问答,以及自然语言选股(问财) |
| 信号预警 | 价格、涨跌幅、量比、信号条件预警与触发记录,支持敏感/标准/严格三档 |
| 量化工坊 | 41 个回测策略、65 个因子、强化学习实验,优先读取 SQLite 历史行情与缓存财务数据 |
| 多智能体研究 | 多角色并行分析、多空辩论、风控和经理决策;历史决策按 5 日收益结算 |
| 深度研究 | 六阶段研究报告、证据台账、计算记录、冲突与数据缺口,自动归档为 JSON/Markdown |
| 短线复盘 | 涨停/炸板/跌停/昨日涨停池、情绪周期、连板天梯、板块轮动、龙虎榜、快讯、交易日志与次日验证 |
| 持仓日志 | 交易流水回放、持仓、收益与回撤、VaR/ES、风险贡献、相关性、压力测试、AI 诊断 |
| 资讯中心 | 7×24 快讯、公告、行业/宏观研报、龙虎榜 |
| 设置 | 深浅主题、代理与刷新间隔、SQLite 历史库状态与保留期、数据源健康、DeepSeek 与本地 REST/MCP |

## 快速开始

### 便携包(Windows)

1. 从 **[Releases](https://github.com/yaoyue123/atw/releases/latest)** 下载 `atw-portable-win64.zip`。
2. 解压后直接运行 `atw.exe`。
3. 数据保存在 exe 同目录的 `data/`(`atw.db`、`settings.json`、`local-api.json`);设置 `ATW_HOME` 可更换数据目录。
4. 无需安装任何运行环境。内置 SQLite 历史库已包含全市场日 K 历史,首次启动会在后台刷新。

### DeepSeek(可选)

打开 **设置 → DeepSeek**,填入 API Key(或设置 `DEEPSEEK_API_KEY` 环境变量),点击测试连接。默认端点为 `https://api.deepseek.com`,默认模型 `deepseek-flash`。Key 仅保存在本地 `data/settings.json`,不会进入仓库。

## 架构

```
atw/
├── crates/core/          与 UI 无关的核心库:数据源、SQLite、指标、引擎、AI、工作流、REST/MCP
│   └── src/
│       ├── providers/    行情 / K 线 / 全市场 / 资讯 / 基本面能力链
│       ├── db.rs         SQLite 表结构、WAL、事务与历史同步
│       ├── screener.rs   选股策略过滤与评分
│       ├── backtest.rs   回测引擎与 41 策略目录
│       ├── factor_lab.rs 因子计算
│       ├── rl.rs         强化学习实验
│       ├── ai.rs         DeepSeek 客户端与提示词
│       ├── research.rs   多智能体与深度研究
│       ├── portfolio.rs  持仓风险分析
│       ├── review.rs     短线复盘
│       ├── api.rs        本地 REST + MCP 服务
│       └── workflows.rs  桌面端与 API 共用的编排层
├── crates/app/           GPUI 桌面应用(12 个页面、主题、图表、控件)
├── docs/                 GitHub Pages 官网、截图、设计说明与宣发素材
└── 使用说明.txt           便携版使用说明
```

核心库不依赖 UI。页面只负责渲染状态与派发动作;桌面端、REST 接口和 MCP 工具共用同一套 `workflows`。行情数据经过带重试/熔断的能力链,写入内存 TTL 缓存与 SQLite 历史库。详细设计见 [设计说明](docs/DESIGN.zh-CN.md)。

### SQLite 历史库

- 数据库文件:`data/atw.db`(内置 `rusqlite`,WAL 模式)。
- `bars(symbol, period, trade_date)` 保存日/周/月 K 的开盘、最高、最低、收盘、成交量、成交额、换手、涨跌幅、振幅与量比。
- 默认保留 365 个自然日的日 K(可配置 30–3650 天);周/月 K 按需拉取完整可得历史。
- 全市场同步覆盖约 5,500 只 A 股。回测、强化学习、因子、图表与选股共享同一份历史库,研究可复现,无需重复下载。
- F10 与全市场快照缓存同样存入 SQLite;小型配置保留可读 JSON。

## 本地 API & MCP

应用默认在 `http://127.0.0.1:32170` 启动本地 API(端口可配置,被占用时会自动顺延)。接口只读,与桌面端共享同一套数据与工作流。除 `/health` 外均需要:

```http
Authorization: Bearer <token>
```

Token 生成在 `data/local-api.json`,可在 **设置 → 本地 API / MCP** 查看。MCP 客户端通过 HTTP 连接 `http://127.0.0.1:<port>/mcp`。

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

要求:稳定版 Rust 工具链、Windows 10/11 x64。MSVC 或 GNU 工具链均可;项目使用 GPUI 0.2.2 与内置 SQLite。

```powershell
git clone https://github.com/yaoyue123/atw.git
cd atw
cargo test -p atw-core
cargo build --release -p atw
```

可执行文件位于 `target/release/atw.exe`。如果仓库路径包含非 ASCII 字符,请把 `CARGO_TARGET_DIR` 指向 ASCII 路径:

```powershell
$env:CARGO_TARGET_DIR = "C:/temp/atw-target"
cargo test -p atw-core
cargo build --release -p atw
```

测试夹具只在 `#[cfg(test)]` 下编译;发布版不含任何演示行情。当前测试套件共 **45 个测试**,覆盖指标、信号、策略、回测、强化学习、因子、智能体、研究、组合、存储、数据源解析与 SQLite 历史操作。

## 数据、限制与免责声明

- 行情与参考资料来自公开的东方财富、腾讯接口,可能存在延迟、限流或临时不可用;atw 会明确报告数据源错误,不会用合成值替代。
- 内置历史库是发布时快照;运行应用或执行历史同步即可更新。
- 配置第三方模型后,AI 输出由模型生成,可能不准确,请独立核验全部数据。
- 本项目仅用于研究和学习,不构成投资建议,也不保证收益。
- atw 是独立项目,与任何交易所、券商或数据供应商无关。

## 许可证

[MIT](LICENSE) © 2026 yaoyue123

<sub>如果 atw 对你有帮助,欢迎点一个 Star,让更多 A 股开发者看到它。</sub>
