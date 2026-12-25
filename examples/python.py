"""List Taiwan Water Open Series members from the portal (stdlib only).

Start the portal first: cargo run --release  (http://127.0.0.1:8911)
"""
import json
import urllib.request

BASE = "http://127.0.0.1:8911"


def get(path):
    with urllib.request.urlopen(BASE + path, timeout=30) as r:
        return json.load(r)


data = get("/api/members")
print(data["series_zh"], "/", data["series"], "-", data["count"], "members")
for m in data["members"]:
    print(f"{m['port']}  {m['repo']:<26} {m['category']:<11} {m['status']:<10} {m['repo_url']}")
