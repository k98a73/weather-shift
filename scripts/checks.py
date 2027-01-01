"""Local and CI checks for review evidence and known layer boundaries."""

import json
import os
from pathlib import Path
import re
import sys


def evidence(body):
    visible = re.sub(r"<!--.*?(?:-->|\Z)", "", body or "", flags=re.S)
    section = re.search(r"^## 受け入れ条件と検証結果[ \t]*\n(.*?)(?=^## |\Z)", visible, re.M | re.S)
    if not section:
        return False
    rows = [line.strip().strip("|").split("|") for line in section[1].splitlines()
            if line.strip().startswith("|")]
    if len(rows) < 3 or [s.strip() for s in rows[0]] != ["受け入れ条件", "検証方法", "結果"]:
        return False
    if len(rows[1]) != 3 or not all(re.fullmatch(r":?-{3,}:?", cell.strip()) for cell in rows[1]):
        return False
    for row in rows[2:]:
        if len(row) != 3 or any(cell.strip().lower() in ("", "-", "todo", "tbd", "未実施") for cell in row):
            return False
        if not row[2].strip().startswith("合格 "):
            return False
    return True


def violation(path, code):
    if path == "src/main.rs" and re.search(r"\b(?:sqlx|reqwest|domain|infrastructure)\s*::", code):
        return True
    if path == "src/domain.rs" or path.startswith("src/domain/"):
        return bool(re.search(r"\b(?:axum|sqlx|reqwest|application|infrastructure|presentation|jobs)\s*::", code))
    if path == "src/presentation.rs" or path.startswith("src/presentation/"):
        return bool(re.search(r"\b(?:sqlx|reqwest|infrastructure)\s*::", code))
    return False


if __name__ == "__main__":
    for path in Path("src").rglob("*.rs"):
        if violation(str(path), path.read_text()):
            sys.exit(f"Check layer dependencies in {path}")
    if os.environ.get("GITHUB_EVENT_NAME") == "pull_request":
        pr = json.loads(Path(os.environ["GITHUB_EVENT_PATH"]).read_text())["pull_request"]
        if not evidence(pr["body"]):
            sys.exit("PR の受け入れ条件ごとに検証方法と「合格 」で始まる具体的な結果を記入してください。")
