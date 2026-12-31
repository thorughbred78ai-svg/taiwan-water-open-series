// 台灣水資源開放系列入口頁 / Taiwan Water Open Series Portal
// Creator: HHHuang. License: MIT.
//
// 本服務是系列的目錄入口：彙整 11 個成員（既有 3 + 第一批 3 + 第二批 3 +
// 第三批 2）的名稱、一句話、分類、本機 port、GitHub repo 與 release 連結，
// 並在前端以 fetch（no-cors）偵測各成員本機 health 端點是否可達。
//
// 誠實邊界：
//   - 第三批 taiwan-groundwater 已發布 v1.0.0 release；taiwan-flood-impact
//     repo 已公開但尚無 v1.0.0 release（待發布），卡片明標並連到 releases
//     列表，不假裝已有 release。
//   - storm-sewer-analyzer 同樣尚無 v1.0.0 release，卡片明標並連到 releases 列表。
//   - 健康偵測跨 port 受 CORS 限制，只能判斷「埠是否有回應」，讀不到狀態碼
//     與內容；偵測不到顯示未啟動/未知，不假裝在線。偵測會喚醒 socket
//     activation 的成員服務。
//   - 需 token/key 的成員在卡片上明標；本入口頁本身不持有任何金鑰。

#[cfg(feature = "mimalloc")]
service_core::define_global_allocator!();

use axum::{
    http::{header, StatusCode},
    response::{Html, IntoResponse, Json, Response},
    routing::get,
    Router,
};
use serde::Serialize;
use serde_json::{json, Value};
use std::net::SocketAddr;
use std::time::Duration;

const INDEX: &str = include_str!("index.html");
const GITHUB_OWNER: &str = "thorughbred78ai-svg";
pub const PORT: u16 = 8911;

#[derive(Serialize, Clone)]
pub struct Member {
    pub repo: &'static str,
    pub name_zh: &'static str,
    pub name_en: &'static str,
    pub desc_zh: &'static str,
    pub desc_en: &'static str,
    pub port: u16,
    /// realtime | hydrology | hydraulics | impact | stats
    pub category: &'static str,
    /// existing | batch1 | batch2 | batch3
    pub batch: &'static str,
    /// released | no-release | building
    pub status: &'static str,
    pub health_path: &'static str,
    pub token_zh: Option<&'static str>,
    pub token_en: Option<&'static str>,
}

impl Member {
    pub fn repo_url(&self) -> String {
        format!("https://github.com/{GITHUB_OWNER}/{}", self.repo)
    }
    pub fn release_url(&self) -> String {
        match self.status {
            "released" => format!("{}/releases/tag/v1.0.0", self.repo_url()),
            _ => format!("{}/releases", self.repo_url()),
        }
    }
    pub fn local_url(&self) -> String {
        format!("http://127.0.0.1:{}", self.port)
    }
    fn to_json(&self) -> Value {
        json!({
            "repo": self.repo,
            "name_zh": self.name_zh,
            "name_en": self.name_en,
            "desc_zh": self.desc_zh,
            "desc_en": self.desc_en,
            "port": self.port,
            "category": self.category,
            "batch": self.batch,
            "status": self.status,
            "health_path": self.health_path,
            "token_zh": self.token_zh,
            "token_en": self.token_en,
            "repo_url": self.repo_url(),
            "release_url": self.release_url(),
            "local_url": self.local_url(),
        })
    }
}

pub const MEMBERS: &[Member] = &[
    Member {
        repo: "taoyuan-impact",
        name_zh: "桃園災害影響評估",
        name_en: "Taoyuan Disaster Impact Assessment",
        desc_zh: "繪製範圍即算受影響地址點、人口、避難收容所與救災資源，疊加即時雨量、警報與淹水潛勢圖。",
        desc_en: "Draw an area to count affected address points, population, shelters and rescue resources, with live rain, alerts and flood-potential maps.",
        port: 8888,
        category: "impact",
        batch: "existing",
        status: "released",
        health_path: "/health",
        token_zh: Some("部分圖層需自備 CWA 授權碼；NCDR 平原區淹水預警與 IoW 淹水感知器需另申請 token/會員，未串接前不顯示假資料。"),
        token_en: Some("Some layers need your own CWA key; the NCDR plain-area flood warning and IoW flood sensors need a separate token/membership and are not faked before integration."),
    },
    Member {
        repo: "storm-sewer-analyzer",
        name_zh: "雨水下水道水理分析",
        name_en: "Storm Sewer Hydraulic Analyzer",
        desc_zh: "依《雨水下水道設計指南》以曼寧法計算斷面水理、水面線、警示與最佳化建議。",
        desc_en: "Manning-based section hydraulics, water-surface profiles, warnings and optimisation hints following Taiwan storm-sewer design guidance.",
        port: 8899,
        category: "hydraulics",
        batch: "existing",
        status: "no-release",
        health_path: "/api/health",
        token_zh: None,
        token_en: None,
    },
    Member {
        repo: "river-smart-platform",
        name_zh: "河川智慧營運管理平台（示範）",
        name_en: "River Smart Operations Platform (Demo)",
        desc_zh: "河川水位、閘門與巡檢的智慧營運示範介面；示範資料明標，非即時官方資料。",
        desc_en: "Demo operations interface for river levels, gates and inspections; demo data is labelled and is not live official data.",
        port: 8900,
        category: "realtime",
        batch: "existing",
        status: "released",
        health_path: "/api/health",
        token_zh: None,
        token_en: None,
    },
    Member {
        repo: "taiwan-water-data",
        name_zh: "台灣即時水情 API 整合 SDK",
        name_en: "Taiwan Realtime Water Data SDK",
        desc_zh: "統一正規化 WRA、FHY、IoW、NCDR 等即時水情來源，為全系列的資料底座。",
        desc_en: "Normalises WRA, FHY, IoW and NCDR realtime water feeds into one schema; the data foundation of the whole series.",
        port: 8901,
        category: "realtime",
        batch: "batch1",
        status: "released",
        health_path: "/api/health",
        token_zh: Some("免金鑰來源可直接使用；CWA / MOENV / NCDR 進階來源需自備授權碼、api_key 或 token。"),
        token_en: Some("Key-free sources work out of the box; advanced CWA / MOENV / NCDR sources need your own key or token."),
    },
    Member {
        repo: "taiwan-idf",
        name_zh: "降雨頻率 / IDF 工具",
        name_en: "Rainfall Frequency & IDF Tool",
        desc_zh: "Gumbel、LP3、GEV 頻率分析、Horner IDF 擬合、設計雨量表與交替區塊雨型。",
        desc_en: "Gumbel, LP3 and GEV frequency analysis, Horner IDF fitting, design-rainfall tables and alternating-block hyetographs.",
        port: 8902,
        category: "hydrology",
        batch: "batch1",
        status: "released",
        health_path: "/api/health",
        token_zh: None,
        token_en: None,
    },
    Member {
        repo: "taiwan-water-quality",
        name_zh: "水質指標 RPI / CTSI",
        name_en: "Water Quality RPI & CTSI Calculator",
        desc_zh: "河川污染指標 RPI 與水庫優養指標 CTSI 計算、分級，公式透明呈現。",
        desc_en: "River Pollution Index (RPI) and Carlson Trophic State Index (CTSI) calculation and grading with transparent formulas.",
        port: 8903,
        category: "stats",
        batch: "batch1",
        status: "released",
        health_path: "/health",
        token_zh: Some("手動輸入免金鑰；MOENV 測站資料需自備 api_key。"),
        token_en: Some("Manual entry needs no key; MOENV station data needs your own api_key."),
    },
    Member {
        repo: "taiwan-1d-hydraulics",
        name_zh: "一維水理檢核",
        name_en: "1D Open-Channel Hydraulics Checker",
        desc_zh: "梯形、複式與不規則斷面，曼寧正常與臨界水深，標準步推法水面線。",
        desc_en: "Trapezoidal, compound and irregular sections; Manning normal and critical depth; standard-step water-surface profiles.",
        port: 8904,
        category: "hydraulics",
        batch: "batch2",
        status: "released",
        health_path: "/api/health",
        token_zh: None,
        token_en: None,
    },
    Member {
        repo: "taiwan-outflow-check",
        name_zh: "開發出流檢核",
        name_en: "Development Outflow-Control Check",
        desc_zh: "合理化公式開發前後尖峰流量、允許放流量、滯洪量體、level-pool 演算與抽水機檢核。",
        desc_en: "Rational-method pre/post-development peak flow, allowable discharge, detention volume, level-pool routing and pump checks.",
        port: 8905,
        category: "hydraulics",
        batch: "batch2",
        status: "released",
        health_path: "/api/health",
        token_zh: None,
        token_en: None,
    },
    Member {
        repo: "taiwan-water-use",
        name_zh: "水權與用水統計",
        name_en: "Water Rights & Water Use Statistics",
        desc_zh: "中央主管機關水權彙總（縣市、流域、標的）與農業、工業、生活用水歷年趨勢；只呈現彙總，不呈現個資。",
        desc_en: "Central-authority water-rights aggregates by county, basin and purpose, plus sector water-use trends; aggregates only, no personal data.",
        port: 8906,
        category: "stats",
        batch: "batch2",
        status: "released",
        health_path: "/api/health",
        token_zh: None,
        token_en: None,
    },
    Member {
        repo: "taiwan-flood-impact",
        name_zh: "洪水影響評估引擎",
        name_en: "Flood Impact Assessment Engine",
        desc_zh: "給定淹水範圍或深度圖層，統計受影響地址點、人口與救災資源；縣市可切換。",
        desc_en: "Given a flood extent or depth layer, counts affected address points, population and rescue resources; county-switchable.",
        port: 8907,
        category: "impact",
        batch: "batch3",
        status: "no-release",
        health_path: "/api/health",
        token_zh: Some("即時情境可能需 NCDR token 與 CWA 授權碼，未串接前明標、不顯示假資料。"),
        token_en: Some("Live scenarios may need an NCDR token and a CWA key; labelled until integrated, never faked."),
    },
    Member {
        repo: "taiwan-groundwater",
        name_zh: "地下水與地層下陷分析",
        name_en: "Groundwater & Land Subsidence Analysis",
        desc_zh: "觀測井目錄、水位歷線與統計、地層下陷公開彙總。",
        desc_en: "Observation-well catalogue, water-level hydrographs and statistics, and public land-subsidence aggregates.",
        port: 8908,
        category: "hydrology",
        batch: "batch3",
        status: "released",
        health_path: "/api/health",
        token_zh: Some("公開彙總免金鑰；IoW 即時地下水位端點待驗證。"),
        token_en: Some("Public aggregates need no key; IoW realtime groundwater endpoints are still being verified."),
    },
];

pub const CATEGORIES: [&str; 5] = ["realtime", "hydrology", "hydraulics", "impact", "stats"];

fn members_json() -> Value {
    json!({
        "series": "Taiwan Water Open Series",
        "series_zh": "台灣水資源開放系列",
        "creator": "HHHuang",
        "license": "MIT",
        "portal_port": PORT,
        "count": MEMBERS.len(),
        "categories": CATEGORIES,
        "members": MEMBERS.iter().map(|m| m.to_json()).collect::<Vec<_>>(),
    })
}

fn members_csv() -> String {
    let mut out = String::from(
        "repo,name_zh,name_en,port,category,batch,status,local_url,repo_url,release_url\n",
    );
    for m in MEMBERS {
        let esc = |s: &str| format!("\"{}\"", s.replace('"', "\"\""));
        out.push_str(&format!(
            "{},{},{},{},{},{},{},{},{},{}\n",
            m.repo,
            esc(m.name_zh),
            esc(m.name_en),
            m.port,
            m.category,
            m.batch,
            m.status,
            m.local_url(),
            m.repo_url(),
            m.release_url()
        ));
    }
    out
}

async fn health() -> Json<Value> {
    Json(json!({
        "status": "ok",
        "service": "taiwan-water-open-series",
        "port": PORT,
        "members": MEMBERS.len(),
    }))
}

async fn members() -> Json<Value> {
    Json(members_json())
}

async fn members_csv_handler() -> Response {
    (
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, "text/csv; charset=utf-8"),
            (
                header::CONTENT_DISPOSITION,
                "attachment; filename=\"taiwan-water-open-series-members.csv\"",
            ),
        ],
        members_csv(),
    )
        .into_response()
}

// ---------- idle exit + socket activation (series convention) ----------



// ---- Batch A flagship parity: local AI gate + evidence labelling ----
// Start/stop toggles only this service's AI gate (shared Ollama untouched).
// Load/temperature: >=90C defers, >=85C downshifts (see ai_status.rs);
// unreadable load/temperature is cannot_judge, never "idle/safe".
mod ai_status;
static AI_GATE: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(true);
async fn ai_status_h() -> axum::Json<serde_json::Value> {
    axum::Json(ai_status::status_json(
        AI_GATE.load(std::sync::atomic::Ordering::Relaxed)))
}
async fn ai_start_h() -> axum::Json<serde_json::Value> {
    AI_GATE.store(true, std::sync::atomic::Ordering::Relaxed);
    ai_status_h().await
}
async fn ai_stop_h() -> axum::Json<serde_json::Value> {
    AI_GATE.store(false, std::sync::atomic::Ordering::Relaxed);
    ai_status_h().await
}
async fn evidence_h() -> axum::Json<serde_json::Value> {
    axum::Json(serde_json::json!({
        "schema": "tw-evidence-label/1",
        "evidence_classes": ["observed","satellite","model","registry",
                             "statistics","cannot_judge"],
        "pmtiles": "cannot_judge",
        "pmtiles_note_zh": "本套尚未整合 PMTiles 單檔圖磚，明示 cannot_judge，不假造；既有圖層/格式維持原狀",
        "pmtiles_note_en": "PMTiles single-file tiles are not integrated in this package yet: declared cannot_judge, never fabricated; existing layers/formats unchanged",
        "cannot_judge_note": "cannot_judge 不代表安全/良好；缺資料不臆測",
        "creator": "HHHuang", "license": "MIT"
    }))
}

#[tokio::main]
async fn main() {
    let app = Router::new().route("/api/ai/status", axum::routing::get(ai_status_h)).route("/api/ai/start", axum::routing::post(ai_start_h)).route("/api/ai/stop", axum::routing::post(ai_stop_h)).route("/api/evidence", axum::routing::get(evidence_h))
        .route("/", get(|| async { Html(INDEX) }))
        .route("/api/health", get(health))
        .route("/health", get(health))
        .route("/api/members", get(members))
        .route("/api/members.csv", get(members_csv_handler))
        ;
    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(PORT);
    let addr = service_core::resolve_bind(std::env::var("BIND_ADDR").ok().as_deref(), None, port);
    println!("taiwan-water-open-series listening on http://{addr}");
    let listener = match service_core::runtime::make_listener(&addr).await {
        Ok(v) => v,
        Err(e) => { eprintln!("error: cannot bind {addr}: {e} (address already in use or invalid; set PORT or BIND_ADDR to a free address)"); std::process::exit(1); }
    };
    let activity = std::sync::Arc::new(service_core::Activity::new());
    let idle_secs = service_core::idle_secs_from_env();
    let app = service_core::runtime::with_activity_tracking(app, activity.clone());
    if let Err(e) = axum::serve(listener, app)
        .with_graceful_shutdown(service_core::runtime::shutdown_signal(activity, idle_secs))
        .await { eprintln!("error: server failed: {e }"); std::process::exit(1); }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn eleven_members_unique_ports_and_repos() {
        assert_eq!(MEMBERS.len(), 11);
        let ports: HashSet<u16> = MEMBERS.iter().map(|m| m.port).collect();
        let repos: HashSet<&str> = MEMBERS.iter().map(|m| m.repo).collect();
        assert_eq!(ports.len(), 11);
        assert_eq!(repos.len(), 11);
        assert!(!ports.contains(&PORT), "portal port must not collide");
        // 8909/8910 belong to other tools; members must not claim them.
        assert!(!ports.contains(&8909) && !ports.contains(&8910));
    }

    #[test]
    fn categories_and_batches_are_known() {
        for m in MEMBERS {
            assert!(CATEGORIES.contains(&m.category), "{}", m.repo);
            assert!(
                ["existing", "batch1", "batch2", "batch3"].contains(&m.batch),
                "{}",
                m.repo
            );
            assert!(
                ["released", "no-release", "building"].contains(&m.status),
                "{}",
                m.repo
            );
            assert!(m.health_path.starts_with('/'));
            assert!(!m.name_zh.is_empty() && !m.name_en.is_empty());
            assert!(!m.desc_zh.is_empty() && !m.desc_en.is_empty());
            // token note must exist in both languages or neither
            assert_eq!(m.token_zh.is_some(), m.token_en.is_some(), "{}", m.repo);
        }
        for c in CATEGORIES {
            assert!(MEMBERS.iter().any(|m| m.category == c), "empty {c}");
        }
    }

    #[test]
    fn status_counts_match_reality_at_build_time() {
        let count = |s: &str| MEMBERS.iter().filter(|m| m.status == s).count();
        assert_eq!(count("released"), 9);
        assert_eq!(count("no-release"), 2);
        assert_eq!(count("building"), 0);
        let building: Vec<&str> = MEMBERS
            .iter()
            .filter(|m| m.status == "building")
            .map(|m| m.repo)
            .collect();
        assert!(building.is_empty());
        let no_release: Vec<&str> = MEMBERS
            .iter()
            .filter(|m| m.status == "no-release")
            .map(|m| m.repo)
            .collect();
        assert_eq!(no_release, ["storm-sewer-analyzer", "taiwan-flood-impact"]);
    }

    #[test]
    fn urls_are_well_formed() {
        for m in MEMBERS {
            assert_eq!(
                m.repo_url(),
                format!("https://github.com/thorughbred78ai-svg/{}", m.repo)
            );
            assert_eq!(m.local_url(), format!("http://127.0.0.1:{}", m.port));
            if m.status == "no-release" {
                assert!(m.release_url().ends_with("/releases"));
            } else {
                assert!(m.release_url().ends_with("/releases/tag/v1.0.0"));
            }
        }
    }

    #[test]
    fn members_json_and_csv_cover_every_member() {
        let v = members_json();
        assert_eq!(v["count"], json!(11));
        assert_eq!(v["members"].as_array().unwrap().len(), 11);
        let csv = members_csv();
        assert_eq!(csv.lines().count(), 12);
        for m in MEMBERS {
            assert!(csv.contains(m.repo), "{}", m.repo);
        }
    }
}
