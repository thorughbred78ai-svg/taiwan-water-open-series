# API 說明 / API Reference — taiwan-water-open-series

台灣水資源開放系列入口頁 / Taiwan Water Open Series Portal · Creator: HHHuang · MIT

Base URL: `http://127.0.0.1:8911`（僅綁 127.0.0.1、無登入、無需 Authorization header；個別端點的金鑰需求見下表與限制）

彙整11個成員（即時資料/水文分析/水理檢核/影響評估/統計視覺化五分類）：卡片牆、搜尋篩選、本機port與連結、需金鑰標示、瀏覽器端本機健康偵測。Catalogue only; it does not proxy member APIs.

## 啟動 / Run

```bash
cargo run --release   # http://127.0.0.1:8911
curl http://127.0.0.1:8911/api/health
```

環境變數 / Environment: `PORT`（預設8911）、`IDLE_TIMEOUT_SECS`（預設600，0停用）。入口本身不需也不儲存任何金鑰。

## 端點 / Endpoints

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

## 輸入輸出 / Input & output

無查詢參數；篩選在前端或由Agent對members[]自行過濾（category: realtime|hydrology|hydraulics|impact|stats）。要呼叫成員功能，依member.port+health_path直連該成員服務（各成員自己的SKILL.md/docs/API.md）。

## 錯誤處理 / Errors

參數不合法時回 4xx 與 JSON 錯誤訊息（部分端點為中英雙語）；上游資料抓取失敗時，具快取的端點回舊快取並標示 `stale`，無快取時回 502 類錯誤。Agent 應把錯誤原文與狀態碼回報使用者，不要以猜測值替代。On error, report the status code and message verbatim; do not substitute guessed values.

## 限制與安全 / Limitations & safety

- 入口不代理成員API；健康偵測由瀏覽器no-cors fetch本機port，只能判斷有無回應、讀不到狀態碼，偵測不到=未啟動/未知，不代表故障。
- 部分成員尚無v1.0.0 release，status/release_url據實標示，勿宣稱已有。
- 系列為輔助工具非政府官方系統。

- 僅綁127.0.0.1、免金鑰；健康偵測只連127.0.0.1成員埠（會喚醒socket activation成員，閒置600秒後自行停止）。
- 金鑰/token 不得寫入 repo 或文件；範例一律佔位符。Never write keys/tokens into the repo or docs.
