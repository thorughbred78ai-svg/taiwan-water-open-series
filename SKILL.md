---
name: taiwan-water-open-series
description: "Catalogue portal for the Taiwan Water Open Series: 11 MIT water tools with categories, local ports, GitHub/release links, token requirements, and browser-side local health probing. 使用者問台灣水資源開放系列有哪些工具、某成員的port/repo/release/是否需金鑰，或要系列成員清單JSON/CSV時。Use to discover series members, their ports/repos/releases, or export the catalogue."
---

# 台灣水資源開放系列入口頁（taiwan-water-open-series）

**Taiwan Water Open Series Portal** · Creator: HHHuang · License: MIT · Repo: https://github.com/thorughbred78ai-svg/taiwan-water-open-series

## 用途與觸發時機 / Purpose & when to use

彙整11個成員（即時資料/水文分析/水理檢核/影響評估/統計視覺化五分類）：卡片牆、搜尋篩選、本機port與連結、需金鑰標示、瀏覽器端本機健康偵測。Catalogue only; it does not proxy member APIs.

觸發：使用者問台灣水資源開放系列有哪些工具、某成員的port/repo/release/是否需金鑰，或要系列成員清單JSON/CSV時。Use to discover series members, their ports/repos/releases, or export the catalogue.

## 安裝與啟動 / Install & run

```bash
git clone https://github.com/thorughbred78ai-svg/taiwan-water-open-series.git
cd taiwan-water-open-series
cargo run --release   # http://127.0.0.1:8911
# 或下載 GitHub Releases 的 Linux x86_64 binary 直接執行（若該 repo 有 release）
curl http://127.0.0.1:8911/api/health   # 先確認服務已啟動
```

環境變數 / Environment: `PORT`（預設8911）、`IDLE_TIMEOUT_SECS`（預設600，0停用）。入口本身不需也不儲存任何金鑰。

服務僅綁 `127.0.0.1:8911`、無登入。Agent 呼叫前先打健康檢查；連不上時先啟動服務（或確認 socket activation），不要假造結果。The service binds localhost only; health-check before calling and never fabricate results if it is down.

## API 端點 / API endpoints

完整說明見 [docs/API.md](docs/API.md)；MCP 包裝方式見 [mcp/README.md](mcp/README.md)（本 repo 未內建 MCP server，以 HTTP 呼叫為準）。

| 方法 Method | 路徑 Path | 說明 Description | 輸入 Input | 輸出 Output |
|---|---|---|---|---|
| GET | `/` | 入口頁 Portal UI | - | HTML |
| GET | `/api/health` | 健康檢查 | - | JSON status/service/port/members |
| GET | `/health` | 健康檢查（別名） | - | 同/api/health |
| GET | `/api/members` | 成員清單JSON | - | JSON {series,series_zh,creator,license,portal_port,count,categories,members[]}；member含repo/name_zh/name_en/desc_zh/desc_en/port/category/batch/status/health_path/token_zh/token_en/repo_url/release_url/local_url |
| GET | `/api/members.csv` | 成員清單CSV下載 | - | text/csv：repo,name_zh,name_en,port,category,batch,status,local_url,repo_url,release_url |

## curl 範例 / Examples

```bash
curl http://127.0.0.1:8911/api/health
curl http://127.0.0.1:8911/api/members
curl http://127.0.0.1:8911/api/members.csv
```

## 輸入輸出 / Input & output notes

無查詢參數；篩選在前端或由Agent對members[]自行過濾（category: realtime|hydrology|hydraulics|impact|stats）。要呼叫成員功能，依member.port+health_path直連該成員服務（各成員自己的SKILL.md/docs/API.md）。

## 限制 / Limitations

- 入口不代理成員API；健康偵測由瀏覽器no-cors fetch本機port，只能判斷有無回應、讀不到狀態碼，偵測不到=未啟動/未知，不代表故障。
- 部分成員尚無v1.0.0 release，status/release_url據實標示，勿宣稱已有。
- 系列為輔助工具非政府官方系統。

## 安全 / Safety

僅綁127.0.0.1、免金鑰；健康偵測只連127.0.0.1成員埠（會喚醒socket activation成員，閒置600秒後自行停止）。

- 不要把任何金鑰/token 寫入本檔、README、程式碼或 commit；需要金鑰時用環境變數或單次請求帶入，範例一律佔位符。Never commit keys/tokens; use environment variables or per-request fields with placeholders in docs.
- 本工具為輔助參考，AI 產出須經使用者專業判斷，不得作為行政處分/正式判定之唯一依據。AI output requires professional human judgment and must not be the sole basis for official decisions.

## 雙語摘要 / Bilingual summary

- 繁體中文：台灣水資源開放系列入口頁，本機 Rust axum 服務（`http://127.0.0.1:8911`），端點與限制如上表；先健康檢查、再呼叫、結果附限制說明。
- English: Taiwan Water Open Series Portal, a local Rust axum service at `http://127.0.0.1:8911`. Health-check first, call the endpoints above, and report results together with the stated limitations.
