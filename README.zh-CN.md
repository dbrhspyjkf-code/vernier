<div align="center">
<img src="docs/assets/hero.png" alt="Vernier·微尔 — 量出零头看清市场" width="100%" />

# Vernier·微尔

**Vernier·微尔— Windows / Linux 原生 A 股投研终端，纯 Rust + GPUI 从零构建。**

**量出零头看清市场。**

真实 A 股行情,一个便携二进制文件。<br>
实时行情 · 专业 K 线 · 智能选股 · 41 策略回测 · 多模型 AI 研究 · 本地 MCP。

<a href="https://github.com/yaoyue123/vernier/releases/latest/download/vernier-portable-win64.zip"><img src="https://img.shields.io/badge/Download-Windows%20x64-2563eb?style=for-the-badge&logo=windows&logoColor=white" alt="下载 Vernier portable Windows x64" height="40"></a>
<a href="https://github.com/yaoyue123/vernier/releases/latest/download/vernier-portable-linux-x64.tar.gz"><img src="https://img.shields.io/badge/Download-Linux%20x64-0e9db5?style=for-the-badge&logo=linux&logoColor=white" alt="下载 Vernier portable Linux x64" height="40"></a>
<a href="https://github.com/yaoyue123/vernier"><img src="https://img.shields.io/github/stars/yaoyue123/vernier?style=for-the-badge&logo=github&label=Star" alt="GitHub stars" height="40"></a>
<a href="https://yaoyue123.github.io/vernier/"><img src="https://img.shields.io/badge/Website-Vernier-111827?style=for-the-badge&logo=githubpages&logoColor=white" alt="Vernier 官网" height="40"></a>

[官网](https://yaoyue123.github.io/vernier/) · [English](README.md) · [界面](#界面) · [核心功能](#核心功能) · [快速开始](#快速开始) · [架构](#架构) · [本地-API--MCP](#本地-api--mcp)

![Platform](https://img.shields.io/badge/platform-Windows%2010%2F11%20%7C%20Linux%20x64-0078D4)
![Rust](https://img.shields.io/badge/Rust-2024%20edition-orange)
![UI](https://img.shields.io/badge/UI-GPUI%200.3-0ea5e9)
![Components](https://img.shields.io/badge/components-GPUI%20Component%201.2-1B66E8)
![Icons](https://img.shields.io/badge/icons-Lucide-000000)
![Fonts](https://img.shields.io/badge/fonts-Manrope%20%2B%20JetBrains%20Mono-3E7BFA)
![Storage](https://img.shields.io/badge/storage-SQLite-003B57)
![License](https://img.shields.io/badge/license-MIT-green)
![Release](https://img.shields.io/github/v/release/yaoyue123/vernier?color=6c5ce7)
![Downloads](https://img.shields.io/github/downloads/yaoyue123/vernier/total?label=downloads&color=22c55e)
[![Vernier MCP server](https://glama.ai/mcp/servers/yaoyue123/vernier/badges/score.svg)](https://glama.ai/mcp/servers/yaoyue123/vernier)

<sub>5,500+ 只 A 股 · 41 个回测策略 · 65 个因子 · 19 个技术指标 · 56 个 MCP 工具</sub>

</div>

> **一句话:** 当 K 线终端、选股器、量化回测实验室和 AI 研究台共用同一个进程、同一个 SQLite 历史库和同一套本地 API,你得到的就是 Vernier·微尔。不用 Python,不用 Node,不用浏览器标签页。

## 你能得到什么

- **真实 A 股行情。** 行情、K 线、分时、五档盘口、涨停池、板块、资金流、龙虎榜、F10、公告、研报和资讯均来自东方财富、腾讯、新浪等公开数据源,实时行情三源降级,并缓存到本地 SQLite。
- **专业 K 线工作区。** 日/周/月与 5/15/30/60 分钟 K 线、MA5/10/20/60、成交量、MACD/KDJ/RSI、鼠标十字光标 OHLC、分时图、19 个技术指标和决策面板。
- **选股到回测闭环。** 12 个选股策略基于全市场快照、9 因子评分;41 个回测策略、65 个因子、因子截面检验(RankIC/ICIR/多空)和强化学习实验直接读取本地 SQLite 历史库。
- **多模型 AI 按需启用。** 支持 DeepSeek、OpenAI、通义千问、OpenRouter、硅基流动与本地 Ollama,带主备模型回退与退避重试;AI 问答、问财选股、多智能体研究、六阶段深度报告、持仓与复盘诊断;不配置 Key,规则功能照样完整可用。
- **更深的行情与数据。** 逐笔成交、09:15–09:25 集合竞价快照、北向资金、两融余额与按公告日入库的 PIT 时点财务报告(SQLite)。
- **原生自动化。** 本地只读 REST API 和 56 个 MCP 工具与桌面端共用同一套服务和工作流;预警支持冷却再触发与飞书/企业微信/钉钉/自定义 Webhook。


## 和同类工具的区别

| | Vernier | Qlib | vn.py | 同花顺 / 通达信 |
|---|---|---|---|---|
| 形态 | Windows/Linux 原生桌面应用,单文件便携二进制 | Python 量化研究框架 | Python 交易框架 | 商业桌面 / 移动终端 |
| 安装 | 下载 zip 解压即用,不用装 Python | 配 Python 环境与数据 | 配 Python 环境与交易接口 | 安装器 / 注册账号 |
| 实时行情与 K 线 | 有,内置终端 | 研究数据管线,无实时终端界面 | 依赖行情/交易网关 | 有,核心强项 |
| 选股 | 12 个内置策略、9 因子评分 | 因子/模型研究流程 | 策略模块 | 内置选股(部分付费) |
| 回测 | 41 个策略、65 个因子、本地 SQLite 历史 | 偏机器学习的回测 | 事件驱动回测 | 有限 / 付费档位 |
| AI | 可选多模型多智能体研究 | 模型研究,自行搭建 | 自行搭建 | 内置 AI 功能 |
| MCP(给 AI 编程工具) | 56 个工具的本地 MCP 服务 | 无 | 无 | 无 |
| 协议 | MIT 开源 | MIT 开源 | MIT 开源 | 闭源商业 |

想用 Python 量化栈,Qlib 和 vn.py 都很强;同花顺/通达信是成熟的商业终端。Vernier 适合不想配 Python 环境、想在一个原生应用里完成看盘、选股、回测和 AI 研究的人。

## 界面

| 个股工作区 — K 线、均线、成交量、十字光标 | 量化工坊 — 41 个回测策略、65 个因子、强化学习 |
|---|---|
| ![Vernier 个股 K 线工作区](docs/screenshots/02_stock_kline.png) | ![Vernier 量化工坊](docs/screenshots/04_quant.png) |
| **深度研究** — 证据台账、计算记录与数据缺口 | **智能选股** — 全市场过滤与因子评分 |
| ![Vernier 深度研究报告](docs/screenshots/08_research.png) | ![Vernier 智能选股](docs/screenshots/05_screen.png) |

更多界面:[AI 助手](docs/screenshots/06_ai.png) · [多智能体研究](docs/screenshots/07_agents.png) · [短线复盘](docs/screenshots/09_review.png) · [持仓](docs/screenshots/10_portfolio.png) · [资讯](docs/screenshots/13_news.png) · [设置](docs/screenshots/11_settings.png) · [浅色主题](docs/screenshots/12_dashboard_light.png)。

## 核心功能

| 模块 | 能力 |
|---|---|
| 行情总览 | 指数、全市场涨跌与成交额、自选、市场情绪、涨停梯队、涨跌幅/成交额榜、热门板块、主力资金、北向资金、两融汇总、龙虎榜、7×24 快讯 |
| 个股行情 | 分时/日/周/月/5/15/30/60 分钟 K 线、滚轮缩放、拖拽平移、双击全屏、趋势线/水平线/斐波那契/矩形/文字/橡皮画线、MA5/10/20/60、成交量、MACD/KDJ/RSI、十字光标 OHLC、五档盘口、技术指标、资金筹码、财务 F10、PIT 时点财务历史、公告研报、19 路信号、逐笔成交/09:15–09:25 集合竞价/个股两融、决策面板与 AI 点评 |
| 智能选股 | 12 个内置策略:全市场快照 → 技术面过滤 → F10 基本面核验 → 9 因子评分 → 风险控制;支持 AI 重排与自然语言选股 |
| AI 助手 | 接入实时个股/行情上下文的投研问答（多模型流式输出、可停止生成）、自然语言选股(问财)与历史对话导出 |
| 信号预警 | 价格、涨跌幅、量比、信号条件预警与触发记录,支持敏感/标准/严格三档、冷却再触发与 Webhook 推送 |
| 量化工坊 | 41 个回测策略、65 个因子、因子截面检验(RankIC/ICIR/多空/覆盖)、因子研发闭环(训练筛选→验证确认→实验落盘)、Walk-forward 分段样本外检验、真实协方差组合优化、强化学习实验,优先读取 SQLite 历史行情与 PIT 财务 |
| 多智能体研究 | 多角色并行分析、多空辩论、风控和经理决策;历史决策 5 日收益结算、规则化反思记忆与工具调用轨迹注入 |
| 深度研究 | 六阶段研究报告、证据台账、计算记录、冲突与数据缺口,自动归档为 JSON/Markdown 并写入本地 RAG 知识库 |
| 短线复盘 | 涨停/炸板/跌停/昨日涨停池、情绪周期、连板天梯、板块轮动、龙虎榜、快讯、交易日志与次日验证 |
| 持仓日志 | 交易流水回放、持仓、收益与回撤、VaR/ES、风险贡献、相关性、压力测试、AI 诊断、约束最小方差组合优化（单票上限/换手惩罚） |
| 资讯中心 | 7×24 快讯、公告、行业/宏观研报、龙虎榜；本地 RAG 知识库问答（引用片段 + 可选 LLM 总结） |
| 设置 | 默认浅色主题（可切换深色）、设置搜索、代理与刷新间隔、SQLite 历史库状态与保留期、数据源健康、多模型与本地 REST/MCP、Webhook、本地定时任务调度；含确认弹窗、预警抽屉与快捷键面板 |

## 快速开始

### 便携包

**Windows (x64)**

1. 从 **[Releases](https://github.com/yaoyue123/vernier/releases/latest)** 下载 `vernier-portable-win64.zip`。
2. 解压后直接运行 `vernier.exe`。
3. 数据保存在 exe 同目录的 `data/`(`vernier.db`、`settings.json`、`local-api.json`);设置 `VERNIER_HOME` 可更换数据目录。
4. 无需安装任何运行环境。内置 SQLite 历史库已包含全市场日 K 历史,首次启动会在后台刷新。

**Linux (x64)**

1. 从 **[Releases](https://github.com/yaoyue123/vernier/releases/latest)** 下载 `vernier-portable-linux-x64.tar.gz`。
2. 解压并运行:

   ```bash
   tar -xzf vernier-portable-linux-x64.tar.gz
   ./vernier-linux-x64/vernier
   ```

3. 需要 64 位桌面 Linux(glibc 2.30+)、X11 或 Wayland 会话,以及支持 Vulkan 的显卡驱动(支持 OpenGL 回退)。最小化 Debian/Ubuntu 系统可安装:

   ```bash
   sudo apt install libxcb1 libxcb-xkb1 libxkbcommon0 libxkbcommon-x11-0 libfontconfig1 libfreetype6 libvulkan1 mesa-vulkan-drivers
   ```

4. 压缩包内置同一份 SQLite 历史库快照(`data/vernier.db`);数据保存在二进制同目录 `data/`,或由 `VERNIER_HOME` 指定。

### AI 模型(可选)

打开 **设置 → AI 模型**,选择服务商预设或自定义 Base URL,填入 API Key(DeepSeek 也支持 `DEEPSEEK_API_KEY` 环境变量),可设置备用模型与代理。默认预设为 DeepSeek(`https://api.deepseek.com`,模型 `deepseek-flash`);也支持 OpenAI、通义千问、OpenRouter、硅基流动与本地 Ollama(无需 Key)。主模型失败会指数退避重试,再尝试备用模型。Key 仅保存在本地 `data/settings.json`,不会进入仓库。

## 架构

```
vernier/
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

- 数据库文件:`data/vernier.db`(内置 `rusqlite`,WAL 模式)。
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
    "vernier": {
      "type": "http",
      "url": "http://127.0.0.1:32170/mcp",
      "headers": { "Authorization": "Bearer <token>" }
    }
  }
}
```


### MCP 工具分类(共 56 个)

| 分类 | AI 客户端可查询内容 |
|---|---|
| 行情总览 | 指数、涨跌家数、板块、资金流、涨停池、龙虎榜 |
| 个股与 K 线 | 行情、日/周/月/5/15/30/60 分钟 K 线、分时、19 个技术指标、F10 |
| 智能选股 | 12 个选股策略、因子评分、自然语言选股 |
| 回测与因子 | 41 个回测策略、65 个因子、截面 RankIC/ICIR 检验(本地 SQLite 历史) |
| AI 研究 | 多智能体分析、深度研究报告、持仓/复盘诊断 |
| 持仓与预警 | 持仓、风险指标、组合优化、信号与价格预警、定时任务状态 |
| 时点与微观数据 | 逐笔成交、集合竞价、北向资金、两融汇总/个股、PIT 财务报告 |
| 研发与知识库 | 因子研发闭环、Walk-forward、本地 RAG 检索/带引用问答、资讯同步入库 |

支持 Claude Code、Cursor、Cline 等支持 HTTP 传输的 MCP 客户端,配置见上文。已收录于 [Glama](https://glama.ai/mcp/servers/yaoyue123/vernier)。

## 从源码构建

要求:稳定版 Rust 工具链、Windows 10/11 x64 或 Linux x64。Windows 可使用 MSVC 或 GNU 工具链;Linux 需先安装原生构建依赖:

```bash
sudo apt install build-essential pkg-config libwayland-dev libxkbcommon-dev libxkbcommon-x11-dev \
  libx11-dev libx11-xcb-dev libxcursor-dev libxrandr-dev libxi-dev libfontconfig1-dev \
  libfreetype6-dev libasound2-dev libxcb1-dev libxcb-render0-dev libxcb-shape0-dev \
  libxcb-xfixes0-dev libxcb-xkb-dev libxcb-icccm4-dev libxcb-keysyms1-dev libxcb-cursor-dev \
  libvulkan-dev libssl-dev libdbus-1-dev
```

项目使用 GPUI 0.3、GPUI Component 1.2 与内置 SQLite。

```powershell
git clone https://github.com/yaoyue123/vernier.git
cd vernier
cargo test -p vernier-core
cargo build --release -p vernier
```

可执行文件在 Windows 上位于 `target/release/vernier.exe`,Linux 上位于 `target/release/vernier`。Linux 上可用脚本生成发布目录和 `vernier-portable-linux-x64.tar.gz`:

```bash
bash scripts/build_linux.sh
```

如果仓库路径包含非 ASCII 字符,请把 `CARGO_TARGET_DIR` 指向 ASCII 路径:

```powershell
$env:CARGO_TARGET_DIR = "C:/temp/vernier-target"
cargo test -p vernier-core
cargo build --release -p vernier
```

测试夹具只在 `#[cfg(test)]` 下编译。当前测试套件共 **67 个测试**,覆盖指标、信号、策略、回测与 Walk-forward 样本外验证、强化学习、因子与截面检验、PIT 财务、智能体、研究、组合优化、本地 RAG、定时任务、存储、多数据源解析、LLM 预设、通知与 SQLite 历史操作。

界面回归可在 Windows 上重复执行:`powershell -ExecutionPolicy Bypass -File scripts/ui_audit.ps1` 会启动 `vernier`,按快捷键逐页截图全部 12 个页面,在 `%TEMP%\vernier-ui-audit` 生成拼版图和 `ui-audit.md` 密度报告后关闭应用。调试时可传 `-Exe <路径>` 或 `-LeaveOpen`。


## 常见问题

**数据从哪来?会延迟吗?**
来自东方财富、腾讯、新浪等公开 A 股接口,缓存到本地 SQLite。公开接口可能延迟、限流或暂时不可用,稍后重试或刷新即可。

**需要 AI API Key 吗?**
不需要。行情、K 线、选股(12 个策略)、回测(41 个策略、65 个因子)、因子截面检验、持仓工具都不依赖 Key;配置 DeepSeek 或兼容服务后可启用 AI 问答、问财选股和多智能体研究,本地 Ollama 无需 Key。

**Windows SmartScreen / 杀软报警怎么办?**
便携版暂未做代码签名,首次运行可能被 SmartScreen 拦截。可用 Release 里的 `vernier-SHA256SUMS.txt` 校验下载文件,或从源码自行构建。

**数据存在哪里?**
存在 exe 同目录的 `data/`(`vernier.db`、`settings.json`、`local-api.json`),或 `VERNIER_HOME` 指定目录。不会上传到任何 Vernier 云端——没有云端。

**离线能用什么?**
图表、选股、回测可读取内置/缓存的 SQLite 历史(5,500+ 只 A 股);实时行情和历史刷新需要联网。

**支持哪些平台?**
支持 Windows 10/11 x64 与 Linux x64,macOS 暂不支持。Linux 版本需要 X11 或 Wayland 桌面会话以及 Vulkan/OpenGL 驱动。

**这是投资建议吗?**
不是。Vernier 是研究与学习工具,不承诺收益,请独立核实数据。

## 数据、限制与免责声明

- 行情与参考资料来自公开的东方财富、腾讯接口,可能存在延迟、限流或临时不可用;接口异常时可稍后重试或刷新。
- 内置历史库是发布时快照;运行应用或执行历史同步即可更新。
- 配置第三方模型后,AI 输出由模型生成,可能不准确,请独立核验全部数据。
- 本项目仅用于研究和学习,不构成投资建议,也不保证收益。
- Vernier 是独立项目,与任何交易所、券商或数据供应商无关。

## 许可证

[MIT](LICENSE) © 2026 yaoyue123

<sub>如果 Vernier 对你有帮助,欢迎点一个 Star,让更多 A 股开发者看到它。</sub>
