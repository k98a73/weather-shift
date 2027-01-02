"""Classify GitHub PR files without checking out or running the proposed changes."""

import json
import os
import re
import sys

PROTECTED = re.compile(
    r"(^|/)(AGENTS\.md|CLAUDE\.md|\.agents|\.claude|\.codex|\.github|\.githooks|"
    r"\.cargo|\.mcp\.json|\.betterleaksignore|skills-lock\.json|scripts|verification|"
    r"deny\.toml|\.?clippy\.toml|rust-toolchain[^/]*|build\.rs|migrations?|database(\.rs)?|"
    r"infra|terraform|iam|Dockerfile[^/]*|compose[^/]*|openapi[^/]*)(/|$)"
    r"|^docs/(agents|adr|api|infrastructure|quality|product|architecture|design|domain)/"
    r"|^(GLOSSARY|docs/roadmap|docs/release-checklist)\.md$|\.(sql|tf|tfvars|tf\.json)$", re.I
)
SUPPRESSION = re.compile(r"#\s*!?\s*\[\s*(?:r#)?(allow|expect|ignore|cfg_attr|path)\b")
# #[cfg(test)] はテストを置くたびに増えるため除く。
CFG = re.compile(r"#\s*!?\s*\[\s*(?:r#)?cfg\b(?!\s*\(\s*test\s*\)\s*\])")
# 属性の記号の間のコメント。中身を解釈せず、コメントがあるだけで確認に回す。
COMMENTED_ATTRIBUTE = re.compile(r"#\s*(?:!\s*)?(?:\[\s*)?/[/*]")
# 行を足すだけでテストを実行させなくする書き方。
DISABLING = re.compile(r"/\*|\breturn(?:[ \t]+Ok\(\(\)\)|[ \t]*[;},])|^[ \t]*return[ \t]*$", re.M)
# テストの実行対象を変える Cargo の設定。
TARGETS = re.compile(
    r"""\b(autotests|autobins|autolib|harness|required-features)\b"""
    r"""|(?<![\w-])["']?(?:doc)?test["']?\s*="""
    # テスト対象の定義と、その参照先の差し替え。
    r"""|\[\[\s*["']?test["']?\s*\]\]|^\s*["']?path["']?\s*=""", re.M
)
SCAN_ALLOW = re.compile(r"(betterleaks|gitleaks):allow")


def reason(change):
    name = change["filename"]
    if any(PROTECTED.search(path) for path in (name, change.get("previous_filename", ""))):
        return "protected path"
    previous = change.get("previous_filename", "")
    if previous.startswith("tests/") or (previous.endswith(".rs") and not name.endswith(".rs")):
        return "possible test removal"
    patch = change.get("patch")
    if patch is None:
        return "missing diff"
    added = "\n".join(line[1:] for line in patch.splitlines() if line.startswith("+"))
    if SCAN_ALLOW.search(added):
        return "secret scan suppression"
    if name.endswith("Cargo.toml"):
        if change["deletions"] or re.search(r"lints|allow|forbid|warn|deny", added) or TARGETS.search(added):
            return "manifest policy"
    if name.startswith("tests/") and change["deletions"]:
        return "possible test removal"
    if name.endswith(".rs"):
        if SUPPRESSION.search(added) or CFG.search(added) or COMMENTED_ATTRIBUTE.search(added):
            return "lint or test suppression"
        if DISABLING.search(added):
            return "possible test disabling"
        if change["deletions"] and (
            change["status"] in ("removed", "renamed")
            or re.search(r"^-[ \t]*(?:#.*test|.*\b(?:(?:debug_)?assert\w*|panic|matches|unreachable)\s*!|.*\bfn test_|(?:pub(?:\([^)]*\))?[ \t]+)?mod[ \t]+\w+[ \t]*;)", patch, re.M)
        ):
            return "possible test removal"
    return None


if __name__ == "__main__":
    files = json.load(sys.stdin)
    if len(files) != int(os.environ["FILE_COUNT"]) or len({f["filename"] for f in files}) != len(files):
        sys.exit("Incomplete PR file list")
    reasons = {f["filename"]: risk for f in files if (risk := reason(f))}
    for path, risk in reasons.items():
        print(risk, json.dumps(path, ensure_ascii=True))
    with open(os.environ["GITHUB_OUTPUT"], "a") as output:
        print(f"approval={str(bool(reasons)).lower()}", file=output)
