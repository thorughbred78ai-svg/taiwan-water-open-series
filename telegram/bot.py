#!/usr/bin/env python3
"""Telegram query/push example for taiwan-water-open-series.

Standard library only, read-only queries against the local API. The bot
token is read from the environment and is never stored in this repository.
Only chat IDs listed in TELEGRAM_ALLOWED_CHAT_IDS may query or subscribe;
unauthorized chats can only use /id.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import os
import sys
import time
import urllib.parse
import urllib.request
from pathlib import Path
from typing import Any

API_BASE = os.environ.get("TAIWAN_WATER_SERIES_API_BASE", "http://127.0.0.1:8911").rstrip("/")
STATE_PATH = Path(os.environ.get("TELEGRAM_STATE_PATH", "telegram_subscriptions.json"))
PUSH_INTERVAL_SECS = int(os.environ.get("TELEGRAM_PUSH_INTERVAL_SECS", "1800"))
MAX_MESSAGE = 3900
PUSH_HEADING = "🔔 系列成員新增／狀態變更"

HELP = """台灣水資源開放系列 / Taiwan Water Open Series
/status - 入口健康檢查與成員數
/members [關鍵字或分類] - 成員清單
/member <repo 或關鍵字> - 成員詳情（埠、狀態、連結）
/categories - 分類計數
/subscribe [關鍵字或分類] - 訂閱成員新增／狀態變更推播
/unsubscribe、/subscriptions - 取消／查看訂閱
/id - 顯示 chat id（設定白名單用）
也可直接輸入：狀態、成員
僅查詢入口清單；各成員本機是否啟動請至入口頁偵測。"""


def allowed_chat_ids() -> set[str]:
    raw = os.environ.get("TELEGRAM_ALLOWED_CHAT_IDS", "")
    return {part.strip() for part in raw.split(",") if part.strip()}


def is_authorized(chat_id: Any) -> bool:
    return str(chat_id) in allowed_chat_ids()


def api_get(path: str, params: dict[str, Any] | None = None) -> Any:
    url = API_BASE + path
    if params:
        url += "?" + urllib.parse.urlencode(params)
    req = urllib.request.Request(url, headers={"Accept": "application/json"})
    with urllib.request.urlopen(req, timeout=30) as resp:
        body = resp.read().decode("utf-8")
    try:
        return json.loads(body)
    except json.JSONDecodeError:
        return body.strip()


def clip(text: str) -> str:
    return text if len(text) <= MAX_MESSAGE else text[: MAX_MESSAGE - 20] + "\n…（已截斷）"


def item_id(item: dict[str, Any]) -> str:
    if item.get("_push_id"):
        return str(item["_push_id"])
    if item.get("id") is not None:
        return str(item["id"])
    raw = json.dumps(item, ensure_ascii=False, sort_keys=True)
    return hashlib.sha256(raw.encode("utf-8")).hexdigest()[:16]


def load_state() -> dict[str, Any]:
    if not STATE_PATH.exists():
        return {"subscriptions": {}}
    try:
        data = json.loads(STATE_PATH.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError):
        return {"subscriptions": {}}
    if not isinstance(data.get("subscriptions"), dict):
        data["subscriptions"] = {}
    return data


def save_state(state: dict[str, Any]) -> None:
    tmp = STATE_PATH.with_suffix(STATE_PATH.suffix + ".tmp")
    tmp.write_text(json.dumps(state, ensure_ascii=False, indent=2), encoding="utf-8")
    tmp.replace(STATE_PATH)


def subscribe(chat_id: Any, keyword: str, state: dict[str, Any]) -> str:
    items = matching_items(keyword)
    state["subscriptions"][str(chat_id)] = {
        "keyword": keyword,
        "seen_ids": [item_id(item) for item in items],
    }
    save_state(state)
    scope = keyword or "全部"
    return f"已訂閱「{scope}」推播（目前 {len(items)} 筆作為基準，不補推舊資料）。"


def new_push_messages(state: dict[str, Any]) -> list[tuple[str, str]]:
    """Return (chat_id, text) for newly seen items; updates state (dedup)."""
    messages: list[tuple[str, str]] = []
    changed = False
    for chat_id, sub in list(state.get("subscriptions", {}).items()):
        keyword = str(sub.get("keyword") or "")
        items = matching_items(keyword)
        seen = set(sub.get("seen_ids") or [])
        fresh = [item for item in items if item_id(item) not in seen]
        if fresh:
            messages.append((chat_id, format_push(fresh, keyword)))
        sub["seen_ids"] = [item_id(item) for item in items]
        changed = True
    if changed:
        save_state(state)
    return messages


def handle_text(chat_id: Any, text: str, state: dict[str, Any]) -> str:
    text = (text or "").strip()
    if text in {"/id", "id"}:
        return f"chat id: {chat_id}\n請將此值加入 TELEGRAM_ALLOWED_CHAT_IDS 後重新啟動。"
    if not is_authorized(chat_id):
        return "未授權的 chat。請先傳 /id，並由管理者加入白名單。"
    if text in ALIASES:
        text = ALIASES[text]
    parts = text.split(maxsplit=1)
    command = parts[0].split("@", 1)[0].lower() if parts else ""
    arg = parts[1].strip() if len(parts) > 1 else ""
    try:
        if command in {"/start", "/help"}:
            return HELP
        if command == "/subscribe":
            return subscribe(chat_id, arg, state)
        if command == "/unsubscribe":
            existed = state["subscriptions"].pop(str(chat_id), None) is not None
            save_state(state)
            return "已取消訂閱。" if existed else "目前沒有訂閱。"
        if command == "/subscriptions":
            sub = state["subscriptions"].get(str(chat_id))
            return f"目前訂閱：{sub.get('keyword') or '全部'}" if sub else "目前沒有訂閱。"
        result = handle_command(command, arg)
        if result is not None:
            return result
    except Exception as exc:  # keep bot alive; never echo token-bearing URLs
        return f"查詢失敗：{type(exc).__name__}。請確認本機平台已啟動（{API_BASE}）。"
    return HELP


class Telegram:
    def __init__(self, token: str):
        self.base = f"https://api.telegram.org/bot{token}"

    def call(self, method: str, payload: dict[str, Any]) -> dict[str, Any]:
        req = urllib.request.Request(
            f"{self.base}/{method}",
            data=json.dumps(payload).encode("utf-8"),
            headers={"Content-Type": "application/json"},
        )
        with urllib.request.urlopen(req, timeout=40) as resp:
            return json.loads(resp.read().decode("utf-8"))

    def send(self, chat_id: Any, text: str) -> None:
        self.call("sendMessage", {"chat_id": chat_id, "text": clip(text),
                                  "disable_web_page_preview": True})


def run_bot() -> int:
    token = os.environ.get("TELEGRAM_BOT_TOKEN", "")
    if not token:
        print("TELEGRAM_BOT_TOKEN is required", file=sys.stderr)
        return 2
    if not allowed_chat_ids():
        print("TELEGRAM_ALLOWED_CHAT_IDS is empty; only /id will answer", file=sys.stderr)
    tg = Telegram(token)
    state = load_state()
    offset = 0
    next_push = time.monotonic() + PUSH_INTERVAL_SECS
    while True:
        try:
            data = tg.call("getUpdates", {"offset": offset, "timeout": 5})
            for update in data.get("result", []):
                offset = max(offset, int(update.get("update_id", 0)) + 1)
                message = update.get("message") or {}
                chat_id = (message.get("chat") or {}).get("id")
                if chat_id is not None and message.get("text"):
                    tg.send(chat_id, handle_text(chat_id, message["text"], state))
            if time.monotonic() >= next_push:
                for chat_id, text in new_push_messages(state):
                    if is_authorized(chat_id):
                        tg.send(chat_id, text)
                next_push = time.monotonic() + PUSH_INTERVAL_SECS
        except KeyboardInterrupt:
            return 0
        except Exception as exc:
            print(f"polling error: {type(exc).__name__}", file=sys.stderr)
            time.sleep(5)

ALIASES = {"狀態": "/status", "成員": "/members"}


def members() -> list[dict[str, Any]]:
    data = api_get("/api/members")
    items = data.get("members", []) if isinstance(data, dict) else []
    return items if isinstance(items, list) else []


def matches(member: dict[str, Any], keyword: str) -> bool:
    if not keyword:
        return True
    haystack = " ".join(str(member.get(k, "")) for k in
                        ("repo", "name_zh", "name_en", "category", "status"))
    return keyword.lower() in haystack.lower()


def format_member(member: dict[str, Any]) -> str:
    return (f"• {member.get('name_zh', '')}（{member.get('repo', '')}）"
            f"｜:{member.get('port', '?')}｜{member.get('category', '')}｜{member.get('status', '')}")


def format_members(items: list[dict[str, Any]], heading: str = "🌊 系列成員") -> str:
    if not items:
        return f"{heading}\n查無符合成員。"
    body = "\n".join(format_member(m) for m in items[:20])
    return clip(f"{heading}（共 {len(items)} 個）\n{body}")


def format_member_detail(member: dict[str, Any]) -> str:
    lines = [f"🌊 {member.get('name_zh', '')} / {member.get('name_en', '')}",
             f"repo：{member.get('repo', '')}｜埠：{member.get('port', '?')}｜"
             f"分類：{member.get('category', '')}｜狀態：{member.get('status', '')}"]
    if member.get("desc_zh"):
        lines.append(str(member["desc_zh"]))
    if member.get("repo_url"):
        lines.append(f"GitHub：{member['repo_url']}")
    if member.get("local_url"):
        lines.append(f"本機：{member['local_url']}")
    return clip("\n".join(lines))


def format_categories(items: list[dict[str, Any]]) -> str:
    counts: dict[str, int] = {}
    for m in items:
        counts[str(m.get("category", "?"))] = counts.get(str(m.get("category", "?")), 0) + 1
    lines = ["🗂 分類計數"] + [f"{k}：{v}" for k, v in sorted(counts.items())]
    return "\n".join(lines)


def matching_items(keyword: str = "") -> list[dict[str, Any]]:
    out = []
    for m in members():
        if not matches(m, keyword):
            continue
        entry = dict(m)
        entry["_push_id"] = f"{m.get('repo')}:{m.get('status')}"
        out.append(entry)
    return out


def format_push(items: list[dict[str, Any]], keyword: str) -> str:
    return format_members(items, f"{PUSH_HEADING}（{keyword or '全部'}）")


def handle_command(command: str, arg: str) -> str | None:
    if command == "/status":
        health = api_get("/api/health")
        items = members()
        ok = isinstance(health, dict) and (health.get("ok") or health.get("status") == "ok")
        return f"{'✅' if ok else '⚠️'} taiwan-water-open-series\n成員數：{len(items)}"
    if command == "/members":
        return format_members([m for m in members() if matches(m, arg)])
    if command == "/member":
        if not arg:
            return "用法：/member taiwan-idf"
        found = [m for m in members() if matches(m, arg)]
        return format_member_detail(found[0]) if found else "查無符合成員。"
    if command == "/categories":
        return format_categories(members())
    return None


def self_test() -> int:
    os.environ["TELEGRAM_ALLOWED_CHAT_IDS"] = "123"
    state: dict[str, Any] = {"subscriptions": {}}
    assert "未授權" in handle_text(999, "/members", state)
    assert "123" in handle_text(123, "/id", state)
    sample = [{"repo": "taiwan-idf", "name_zh": "降雨頻率", "port": 8902,
               "category": "hydrology", "status": "released"}]
    assert "taiwan-idf" in format_members(sample)
    assert "hydrology：1" in format_categories(sample)
    print("self-test ok")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--self-test", action="store_true", help="offline logic test")
    parser.add_argument("--dry-run", action="store_true",
                        help="query local API and print, no Telegram")
    args = parser.parse_args()
    if args.self_test:
        return self_test()
    if args.dry_run:
        print(handle_command("/status", "") or HELP)
        return 0
    return run_bot()


if __name__ == "__main__":
    raise SystemExit(main())
