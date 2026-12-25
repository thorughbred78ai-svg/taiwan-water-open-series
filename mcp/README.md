# MCP 調用說明 / MCP Invocation — taiwan-water-open-series

台灣水資源開放系列入口頁 / Taiwan Water Open Series Portal · Creator: HHHuang · MIT

## 現況（誠實標示）/ Current state

**本 repo 未內建 MCP server**，也未發布 MCP 套件。服務本體是本機 HTTP（Rust axum，`http://127.0.0.1:8911`）；AI Agent 目前應直接以 HTTP/curl 呼叫（見 [../SKILL.md](../SKILL.md) 與 [../docs/API.md](../docs/API.md)）。若你的 MCP host 需要 tool 介面，可用任一通用 HTTP-to-MCP wrapper 把下表端點逐一映射為 tool；映射是呼叫端設定，不是本 repo 提供的程式。

**This repo does not ship an MCP server.** Call the local HTTP API directly, or map the endpoints below to tools with a generic HTTP-to-MCP wrapper on the caller side.

## 建議 tool 映射 / Suggested tool mapping

| Tool 名稱（建議） | 對應 HTTP | 用途 |
|---|---|---|
| `taiwan_water_open_series_get_api_health` | GET `/api/health` | 健康檢查 |
| `taiwan_water_open_series_get_health` | GET `/health` | 健康檢查（別名） |
| `taiwan_water_open_series_get_api_members` | GET `/api/members` | 成員清單JSON |
| `taiwan_water_open_series_get_api_members_csv` | GET `/api/members.csv` | 成員清單CSV下載 |

## Wrapper 設定要點 / Wrapper configuration notes

- Base URL 固定 `http://127.0.0.1:8911`；先以 `GET /api/health` 健康檢查，服務未啟動時回報錯誤，不要回傳假造資料。
- Tool 的 input schema 直接採 [../docs/API.md](../docs/API.md) 表格的「輸入」欄；輸出原樣回傳 JSON/CSV/GeoJSON，錯誤時回傳 HTTP 狀態碼與錯誤訊息。
- 寫入型端點（POST/PUT）若有覆寫或持久化效果，wrapper 應標示為需確認操作，不要自動重試。
- 金鑰類參數（如有）只能由使用者當次提供或經環境變數注入 wrapper，**不得**寫入 wrapper 設定檔後 commit、不得寫入本 repo 任何檔案；文件與範例一律佔位符。
- 服務僅綁 127.0.0.1；wrapper 與服務應在同一台機器，不要為了遠端 MCP 把服務改綁公網位址。

## 直接呼叫範例 / Direct call examples

```bash
curl http://127.0.0.1:8911/api/health
curl http://127.0.0.1:8911/api/members
curl http://127.0.0.1:8911/api/members.csv
```

## 限制 / Limitations

- 入口不代理成員API；健康偵測由瀏覽器no-cors fetch本機port，只能判斷有無回應、讀不到狀態碼，偵測不到=未啟動/未知，不代表故障。
- 部分成員尚無v1.0.0 release，status/release_url據實標示，勿宣稱已有。
- 系列為輔助工具非政府官方系統。
