# Taiwan Water Open Series — 11 MIT water tools, one portal

> **Maintenance status: frozen / 維護狀態：凍結。** No new features; security/dependency fixes only. For active development see [thorughbred78ai-svg.github.io](https://github.com/thorughbred78ai-svg/thorughbred78ai-svg.github.io) (project showcase). 本專案已凍結新功能，僅修安全與依賴問題；現役開發請見 [thorughbred78ai-svg.github.io](https://github.com/thorughbred78ai-svg/thorughbred78ai-svg.github.io)。


> **Pain point:** Taiwan water tools are scattered across repos. This portal catalogues the 11-tool MIT series with local health probing.

[English](#english) | [繁體中文](#zh-tw)

**One-line install:** `git clone https://github.com/thorughbred78ai-svg/taiwan-water-open-series && cd taiwan-water-open-series && cargo run --release → http://127.0.0.1:8911`

![screenshot](docs/screenshot.png)

**Ecosystem:** [Taiwan GIS AI](https://github.com/thorughbred78ai-svg/taiwan-gis-ai) · [Gov Data MCP](https://github.com/thorughbred78ai-svg/taiwan-gov-data-mcp) · [Showcase](https://thorughbred78ai-svg.github.io/)

---

<a id="zh-tw"></a>

# 台灣水資源開放系列入口頁（taiwan-water-open-series）

[繁體中文](#繁體中文) | [English](#english)

## 繁體中文

[![License: MIT OR Apache-2.0](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE) [![Release](https://img.shields.io/github/v/release/thorughbred78ai-svg/taiwan-water-open-series)](https://github.com/thorughbred78ai-svg/taiwan-water-open-series/releases) [![Rust](https://img.shields.io/badge/Rust-axum-orange?logo=rust&logoColor=white)](https://www.rust-lang.org/) [![Taiwan Water Open Series](https://img.shields.io/badge/Taiwan%20Water-Open%20Series-0e7c9c.svg)](https://github.com/thorughbred78ai-svg/taiwan-water-open-series) [![Creator: HHHuang](https://img.shields.io/badge/Creator-HHHuang-blue.svg)](https://github.com/thorughbred78ai-svg)

![Screenshot](docs/screenshot.png)

**台灣水資源開放系列**（Taiwan Water Open Series）的入口頁，彙整全部 11 個成員（既有 3 + 第一批 3 + 第二批 3 + 第三批 2）：成員卡片牆（即時資料 / 水文分析 / 水理檢核 / 影響評估 / 統計視覺化五分類）、搜尋與分類篩選、每個成員的本機 port、GitHub repo 與 release 連結、系列架構與資料流說明，以及授權與誠實邊界。創作者 HHHuang，MIT OR Apache-2.0 雙授權。

一行啟動：

```bash
cargo run --release   # http://127.0.0.1:8911
```

或下載 v1.0.0 release 的 Linux binary 直接執行（校驗 SHA256 後）：

```bash
./taiwan-water-open-series   # http://127.0.0.1:8911，閒置 600 秒自動停止（IDLE_TIMEOUT_SECS=0 可停用）
```

### 功能

- **成員卡片牆**：11 個成員的名稱、一句話、分類、批次、狀態、本機開啟連結（`127.0.0.1:<port>`）、GitHub repo 與 release 連結；需自備金鑰/token 的成員明標（CWA 授權碼、MOENV api_key、NCDR token、IoW 會員）。
- **搜尋 / 篩選**：關鍵字搜尋（名稱、repo、port）+ 五分類篩選。
- **本機健康狀態偵測**：瀏覽器直接 `fetch` 各成員本機 health 端點（`no-cors`）。跨 port 受 CORS 限制，只能判斷埠是否有回應、讀不到狀態碼與內容；偵測不到顯示「未啟動 / 未知」，不假裝在線。偵測會喚醒 socket activation 的成員（閒置 600 秒後自行停止）。若入口頁不是以 `http://127.0.0.1:8911` 開啟，混合內容限制可能使偵測一律失敗，此時狀態為未知。
- **系列架構圖 / 資料流**：資料來源層 → `taiwan-water-data` SDK 資料底座 → 水文與統計分析層 → 水理檢核層 → 影響評估層 → 本入口頁。
- **雙語介面**：繁體中文 / English 即時切換（字典式 i18n、`localStorage` 記憶、`MutationObserver` 翻譯動態節點）。
- **API**：`GET /api/members`（成員清單 JSON）、`GET /api/members.csv`、`GET /api/health`。範例見 `examples/python.py`。

### 誠實邊界

- 本系列為**輔助工具、非政府官方系統**；水理與出流檢核不取代正式模式與技師簽證，淹水潛勢為防災整備用途、非即時淹水預報，示範/範例資料均明標。
- 第三批 `taiwan-groundwater`（8908）已公開並發布 v1.0.0 release；`taiwan-flood-impact`（8907）repo 已公開、服務已上線，但 v1.0.0 release 尚待發布，卡片與下表**明標尚無 release**，release 連結指向 releases 列表，不假裝已有 v1.0.0。
- `storm-sewer-analyzer`（8899）同樣尚無 v1.0.0 release，release 連結指向 releases 列表。
- 入口頁本身不需要也不儲存任何金鑰；健康偵測只連向 `127.0.0.1` 的成員埠。

### 部署（systemd socket activation）

```bash
cargo build --release
cp systemd/taiwan-water-open-series.{socket,service} ~/.config/systemd/user/
systemctl --user daemon-reload
systemctl --user enable --now taiwan-water-open-series.socket
# 之後開 http://127.0.0.1:8911 即喚醒，閒置 600 秒自動停止
```

服務只綁 `127.0.0.1:8911`，使用 mimalloc（`--no-default-features` 可停用；unit 設 `MIMALLOC_ARENA_EAGER_COMMIT=0`、`MIMALLOC_PURGE_DELAY=0`）。

### 系列成員 / Series

| 成員 | 一句話 | Port | GitHub | Release |
|------|--------|------|--------|---------|
| 桃園災害影響評估 | 繪製範圍即算受影響地址點、人口與救災資源 | 8888 | [taoyuan-impact](https://github.com/thorughbred78ai-svg/taoyuan-impact) | [v1.0.0](https://github.com/thorughbred78ai-svg/taoyuan-impact/releases/tag/v1.0.0) |
| 雨水下水道水理分析 | 曼寧法斷面水理、水面線與最佳化建議 | 8899 | [storm-sewer-analyzer](https://github.com/thorughbred78ai-svg/storm-sewer-analyzer) | [releases（尚無 v1.0.0）](https://github.com/thorughbred78ai-svg/storm-sewer-analyzer/releases) |
| 河川智慧營運管理平台（示範） | 河川水位、閘門與巡檢示範介面 | 8900 | [river-smart-platform](https://github.com/thorughbred78ai-svg/river-smart-platform) | [v1.0.0](https://github.com/thorughbred78ai-svg/river-smart-platform/releases/tag/v1.0.0) |
| 台灣即時水情 API 整合 SDK | 多來源即時水情正規化，系列資料底座 | 8901 | [taiwan-water-data](https://github.com/thorughbred78ai-svg/taiwan-water-data) | [v1.0.0](https://github.com/thorughbred78ai-svg/taiwan-water-data/releases/tag/v1.0.0) |
| 降雨頻率 / IDF 工具 | 頻率分析、Horner IDF、設計雨量與雨型 | 8902 | [taiwan-idf](https://github.com/thorughbred78ai-svg/taiwan-idf) | [v1.0.0](https://github.com/thorughbred78ai-svg/taiwan-idf/releases/tag/v1.0.0) |
| 水質指標 RPI / CTSI | 河川污染與水庫優養指標計算分級 | 8903 | [taiwan-water-quality](https://github.com/thorughbred78ai-svg/taiwan-water-quality) | [v1.0.0](https://github.com/thorughbred78ai-svg/taiwan-water-quality/releases/tag/v1.0.0) |
| 一維水理檢核 | 斷面水理、正常/臨界水深、標準步推水面線 | 8904 | [taiwan-1d-hydraulics](https://github.com/thorughbred78ai-svg/taiwan-1d-hydraulics) | [v1.0.0](https://github.com/thorughbred78ai-svg/taiwan-1d-hydraulics/releases/tag/v1.0.0) |
| 開發出流檢核 | 尖峰流量、允許放流量、滯洪與抽水機檢核 | 8905 | [taiwan-outflow-check](https://github.com/thorughbred78ai-svg/taiwan-outflow-check) | [v1.0.0](https://github.com/thorughbred78ai-svg/taiwan-outflow-check/releases/tag/v1.0.0) |
| 水權與用水統計 | 水權彙總與各標的用水歷年趨勢 | 8906 | [taiwan-water-use](https://github.com/thorughbred78ai-svg/taiwan-water-use) | [v1.0.0](https://github.com/thorughbred78ai-svg/taiwan-water-use/releases/tag/v1.0.0) |
| 洪水影響評估引擎 | 淹水圖層轉受影響人口與資源統計 | 8907 | [taiwan-flood-impact](https://github.com/thorughbred78ai-svg/taiwan-flood-impact) | [releases（尚無 v1.0.0，待發布）](https://github.com/thorughbred78ai-svg/taiwan-flood-impact/releases) |
| 地下水與地層下陷分析 | 觀測井水位歷線與下陷公開彙總 | 8908 | [taiwan-groundwater](https://github.com/thorughbred78ai-svg/taiwan-groundwater) | [v1.0.0](https://github.com/thorughbred78ai-svg/taiwan-groundwater/releases/tag/v1.0.0) |
| **系列入口頁（本 repo）** | 彙整全部成員、分類搜尋與本機狀態偵測 | **8911** | [taiwan-water-open-series](https://github.com/thorughbred78ai-svg/taiwan-water-open-series) | [v1.0.0](https://github.com/thorughbred78ai-svg/taiwan-water-open-series/releases/tag/v1.0.0) |

授權：MIT，創作者 HHHuang。

---

### Telegram 查詢與推播範例

Telegram 查詢與推播範例：[`telegram/`](telegram/) 內含 Python 標準函式庫 bot（指令查詢＋`/subscribe` 訂閱推播去重），token 只走環境變數、chat id 白名單，詳見 [telegram/README.md](telegram/README.md)。

## English

[![License: MIT OR Apache-2.0](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE) [![Release](https://img.shields.io/github/v/release/thorughbred78ai-svg/taiwan-water-open-series)](https://github.com/thorughbred78ai-svg/taiwan-water-open-series/releases) [![Rust](https://img.shields.io/badge/Rust-axum-orange?logo=rust&logoColor=white)](https://www.rust-lang.org/) [![Taiwan Water Open Series](https://img.shields.io/badge/Taiwan%20Water-Open%20Series-0e7c9c.svg)](https://github.com/thorughbred78ai-svg/taiwan-water-open-series) [![Creator: HHHuang](https://img.shields.io/badge/Creator-HHHuang-blue.svg)](https://github.com/thorughbred78ai-svg)

![Screenshot](docs/screenshot.png)

The portal of the **Taiwan Water Open Series**, cataloguing all 11 members (3 existing + 3 in batch 1 + 3 in batch 2 + 2 in batch 3): a member card wall (realtime data / hydrology / hydraulics checks / impact assessment / statistics & visualisation), search and category filters, each member's local port, GitHub repo and release links, the series architecture and data flow, and the licence and honest limits. Creator: HHHuang. Licence: MIT.

Run it with one command:

```bash
cargo run --release   # http://127.0.0.1:8911
```

Or download the Linux binary from the v1.0.0 release, verify its SHA256, and run it:

```bash
./taiwan-water-open-series   # http://127.0.0.1:8911; exits after 600 idle seconds (IDLE_TIMEOUT_SECS=0 disables)
```

### Features

- **Member card wall**: name, one-liner, category, batch, status, local link (`127.0.0.1:<port>`), GitHub repo and release links for all 11 members; members that need your own key/token (CWA key, MOENV api_key, NCDR token, IoW membership) are labelled.
- **Search / filters**: keyword search (name, repo, port) plus the five category filters.
- **Local health probing**: the browser fetches each member's local health endpoint directly (`no-cors`). Cross-port CORS limits mean it can only tell whether the port responds; it cannot read the status code or body. No response is shown as "not running / unknown", never faked as online. Probing wakes socket-activated members (they stop again after 600 idle seconds). If the portal was not opened via `http://127.0.0.1:8911`, mixed-content rules may block every probe; the status is then unknown.
- **Architecture / data flow**: data sources, then the `taiwan-water-data` SDK foundation, then hydrology and statistics, hydraulics checks, impact assessment, and this portal.
- **Bilingual UI**: instant Traditional Chinese / English switching (dictionary i18n, `localStorage`, `MutationObserver` for dynamic nodes).
- **API**: `GET /api/members` (JSON), `GET /api/members.csv`, `GET /api/health`. See `examples/python.py`.

### Honest limits

- This series is **assistive tooling, not an official government system**; hydraulics and outflow checks do not replace formal models or licensed-engineer sign-off, flood-potential maps are for preparedness rather than realtime flood forecasting, and demo/sample data is always labelled.
- In batch 3, `taiwan-groundwater` (8908) is public with a v1.0.0 release; `taiwan-flood-impact` (8907) is public and running, but its v1.0.0 release is still pending, so its card and table row are **labelled as having no release yet** and link to the releases list rather than pretending v1.0.0 exists.
- `storm-sewer-analyzer` (8899) likewise has no v1.0.0 release yet; its release link points to the releases list.
- The portal itself needs and stores no keys; health probing only connects to member ports on `127.0.0.1`.

### Deployment (systemd socket activation)

```bash
cargo build --release
cp systemd/taiwan-water-open-series.{socket,service} ~/.config/systemd/user/
systemctl --user daemon-reload
systemctl --user enable --now taiwan-water-open-series.socket
# Then open http://127.0.0.1:8911 to wake it; it stops after 600 idle seconds.
```

The service binds `127.0.0.1:8911` only and uses mimalloc (disable with `--no-default-features`; the unit sets `MIMALLOC_ARENA_EAGER_COMMIT=0` and `MIMALLOC_PURGE_DELAY=0`).

### Series members

| Member | One-liner | Port | GitHub | Release |
|--------|-----------|------|--------|---------|
| Taoyuan Disaster Impact Assessment | Draw an area to count affected address points, population and rescue resources | 8888 | [taoyuan-impact](https://github.com/thorughbred78ai-svg/taoyuan-impact) | [v1.0.0](https://github.com/thorughbred78ai-svg/taoyuan-impact/releases/tag/v1.0.0) |
| Storm Sewer Hydraulic Analyzer | Manning section hydraulics, profiles and optimisation hints | 8899 | [storm-sewer-analyzer](https://github.com/thorughbred78ai-svg/storm-sewer-analyzer) | [Releases (no v1.0.0 yet)](https://github.com/thorughbred78ai-svg/storm-sewer-analyzer/releases) |
| River Smart Operations Platform (Demo) | Demo UI for river levels, gates and inspections | 8900 | [river-smart-platform](https://github.com/thorughbred78ai-svg/river-smart-platform) | [v1.0.0](https://github.com/thorughbred78ai-svg/river-smart-platform/releases/tag/v1.0.0) |
| Taiwan Realtime Water Data SDK | Normalised multi-source realtime water feeds; series foundation | 8901 | [taiwan-water-data](https://github.com/thorughbred78ai-svg/taiwan-water-data) | [v1.0.0](https://github.com/thorughbred78ai-svg/taiwan-water-data/releases/tag/v1.0.0) |
| Rainfall Frequency & IDF Tool | Frequency analysis, Horner IDF, design rainfall and hyetographs | 8902 | [taiwan-idf](https://github.com/thorughbred78ai-svg/taiwan-idf) | [v1.0.0](https://github.com/thorughbred78ai-svg/taiwan-idf/releases/tag/v1.0.0) |
| Water Quality RPI & CTSI Calculator | River pollution and reservoir trophic-state indices | 8903 | [taiwan-water-quality](https://github.com/thorughbred78ai-svg/taiwan-water-quality) | [v1.0.0](https://github.com/thorughbred78ai-svg/taiwan-water-quality/releases/tag/v1.0.0) |
| 1D Open-Channel Hydraulics Checker | Section hydraulics, normal/critical depth, standard-step profiles | 8904 | [taiwan-1d-hydraulics](https://github.com/thorughbred78ai-svg/taiwan-1d-hydraulics) | [v1.0.0](https://github.com/thorughbred78ai-svg/taiwan-1d-hydraulics/releases/tag/v1.0.0) |
| Development Outflow-Control Check | Peak flow, allowable discharge, detention and pump checks | 8905 | [taiwan-outflow-check](https://github.com/thorughbred78ai-svg/taiwan-outflow-check) | [v1.0.0](https://github.com/thorughbred78ai-svg/taiwan-outflow-check/releases/tag/v1.0.0) |
| Water Rights & Water Use Statistics | Water-rights aggregates and sector use trends | 8906 | [taiwan-water-use](https://github.com/thorughbred78ai-svg/taiwan-water-use) | [v1.0.0](https://github.com/thorughbred78ai-svg/taiwan-water-use/releases/tag/v1.0.0) |
| Flood Impact Assessment Engine | Flood layers to affected population and resource statistics | 8907 | [taiwan-flood-impact](https://github.com/thorughbred78ai-svg/taiwan-flood-impact) | [Releases (no v1.0.0 yet, pending)](https://github.com/thorughbred78ai-svg/taiwan-flood-impact/releases) |
| Groundwater & Land Subsidence Analysis | Well hydrographs and public subsidence aggregates | 8908 | [taiwan-groundwater](https://github.com/thorughbred78ai-svg/taiwan-groundwater) | [v1.0.0](https://github.com/thorughbred78ai-svg/taiwan-groundwater/releases/tag/v1.0.0) |
| **Series portal (this repo)** | Catalogues every member, with search and local status probing | **8911** | [taiwan-water-open-series](https://github.com/thorughbred78ai-svg/taiwan-water-open-series) | [v1.0.0](https://github.com/thorughbred78ai-svg/taiwan-water-open-series/releases/tag/v1.0.0) |

Licence: MIT. Creator: HHHuang.

### Telegram query & push example

Telegram query & push example: [`telegram/`](telegram/) contains a standard-library Python bot (command queries plus `/subscribe` subscription pushes with dedup); token via environment only, chat-ID allow-list — see [telegram/README.md](telegram/README.md).

<!-- related-projects -->
## 相關專案 / Related projects

- 台灣水資源開放系列入口 / Taiwan Water Open Series portal: https://github.com/thorughbred78ai-svg/taiwan-water-open-series
- 全部公開專案 / All public projects: https://github.com/thorughbred78ai-svg?tab=repositories
- 創作者 / Creator: HHHuang（MIT License）


## AI Agent / Skill / MCP

AI Agent 使用說明見 [SKILL.md](SKILL.md)（用途、觸發時機、端點表、curl 範例、限制與安全）；完整 API 說明見 [docs/API.md](docs/API.md)；MCP 調用方式（本 repo 未內建 MCP server，以 HTTP 呼叫或通用 wrapper 映射）見 [mcp/README.md](mcp/README.md)。服務本機位址 `http://127.0.0.1:8911`，呼叫前先 `curl http://127.0.0.1:8911/api/health`。

For AI agents: see [SKILL.md](SKILL.md), [docs/API.md](docs/API.md), and [mcp/README.md](mcp/README.md) (no built-in MCP server; call the local HTTP API at `http://127.0.0.1:8911` or map it with a generic wrapper).

## Bind address / 綁定位址

By default the server binds `127.0.0.1` on its default port. Set `PORT` to change the port, or `BIND_ADDR=host:port` to override the full bind address (e.g. `BIND_ADDR=127.0.0.1:9000`). If the address is already in use, the program prints an error and exits non-zero. Binding a non-loopback address exposes the service to your network — do so only intentionally.

預設綁定 `127.0.0.1` 與預設埠。可用 `PORT` 改埠，或以 `BIND_ADDR=host:port` 覆寫完整綁定位址（例如 `BIND_ADDR=127.0.0.1:9000`）。位址已被占用時，程式會印出錯誤並以非零狀態退出。綁定非 loopback 位址會將服務暴露於網路，請僅在有意為之時使用。

---

## Offline behaviour / 離線行為

- 繁體中文：核心計算與內嵌資料皆在本機執行，不抓取上游即時資料，斷網可正常使用；結果僅依使用者輸入與內嵌參數，仍須專業覆核。
- English: Core computation and embedded data run locally with no upstream realtime fetch, so it works offline; results depend only on user input and embedded parameters and still need professional review.

## Batch A flagship parity / 旗艦比照改版 (2026-12-31, unreleased / 未發布)

- 日夜主題：Primer 色票 + Linear 字體/圓角/陰影，右下角切換鈕（附加 CSS/JS，
  不改原版面結構與操作），localStorage `hhhuang-theme`，預設跟隨系統。
  Day/night Primer+Linear theme via additive CSS/JS; original layout/operations unchanged.
- 六語 UI（部分翻譯）：繁體中文/English/日本語/한국어/Français/Deutsch，
  僅 AI 狀態卡與主要文案；未譯內容維持繁中/英文並如實標示。README 另有
  ja/ko/fr/de 摘要存根（非全文）。Six-language UI is partial, labelled honestly.
- 本機 AI 狀態卡：`GET /api/ai/status`、`POST /api/ai/start|stop`（僅切換本服務
  AI 閘門，不啟停共用 Ollama）；負載/溫度自動降載（≥85°C 小模型、≥90°C 延後
  推論且不升級雲端）；讀不到負載/溫度 = `cannot_judge`，不代表閒置/安全。
  AI 輸出需專家最終判斷，不取代專業判斷。
- 證據/PMTiles 標示：`GET /api/evidence` 公布證據類別（observed/satellite/
  model/registry/statistics/cannot_judge）；本套非 GIS 圖台，PMTiles 不適用，明示 cannot_judge。
- 離線行為：本機服務（127.0.0.1:8911）可離線啟動；CDN/圖磚/上游即時資料
  需連網，斷網時可能空白、缺漏或過期，不得視為即時或安全結論
  （cannot_judge ≠ 安全）。未提供 service worker（除非本套另有說明）。
  Offline: local service starts offline; CDN/tiles/upstream data need connectivity.
- 截圖：docs/screenshot.png 存在，但為改版前擷取、本批未重拍，日夜主題外觀以實機為準（缺口如實）。
- 授權/作者：MIT · HHHuang。無密鑰、無個資；金鑰一律由使用者本機填入。
