"""scripts/policy.py の reason() を、範囲を区切って列挙した全入力で検査する。

正しい答えは policy.py の正規表現からではなく、AGENTS.md の承認事項と
rustc・cargo・clippy の実際の挙動(replay.py)から決める。
"""

import argparse
import itertools
import pathlib
import sys
import types

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[3]
POLICY = ROOT / "scripts" / "policy.py"
KNOWN = HERE / "known_findings.txt"

GAPS = {"none": "", "space": " ", "newline": "\n", "block": "/* c */", "line": "// c\n",
        "nested": "/* /* */ */"}
ATTRIBUTES = {
    "allow": "allow(unused_variables)",
    "expect": "expect(unused_variables)",
    "ignore": "ignore",
    "cfg_attr": "cfg_attr(test, ignore)",
    "cfg": "cfg(any())",
    "path": 'path = "empty.rs"',
}
TOOL_CONFIGS = (
    "clippy.toml", ".clippy.toml", "deny.toml", "rust-toolchain", "rust-toolchain.toml",
    ".cargo/config", ".cargo/config.toml", "build.rs", ".betterleaksignore",
    ".github/workflows/ci.yml", ".github/workflows/added.yml", ".githooks/pre-commit",
    "scripts/verify.sh", "scripts/policy.py", "verification/anneal/proof/Proof.lean",
    "migrations/0001_init.sql", "infra/app.tf", "docs/agents/autonomous-development.md",
    "AGENTS.md", ".claude/settings.json",
    ".agents/agents/poteto-agent.md", ".agents/rules/x.md", ".agents/hooks.json",
    ".agents/mcp_config.json",
)
MANIFEST_EDITS = {
    "autotests": "autotests = false",
    "autobins": "autobins = false",
    "autolib": "autolib = false",
    "test-false": "[lib]\ntest = false",
    "harness": '[[test]]\nname = "api"\nharness = false',
    "required-features": '[[test]]\nname = "api"\nrequired-features = ["slow"]',
    "doctest": "[lib]\ndoctest = false",
    "test-path-redirect": '[[test]]\nname = "api"\npath = "empty.rs"',
    "lints": "[lints.clippy]\ntodo = \"allow\"",
}
CHECKS = (
    "assert!(ok);", "assert_eq!(a, b);", "assert_ne!(a, b);", "assert! (ok);",
    "debug_assert!(ok);", "debug_assert_eq!(a, b);", "assert!(matches!(x, Some(_)));",
    'panic!("x");', "unreachable!();",
)
TEST_FILES = ("tests/api/health.rs", "tests/api/errors.rs", "src/lib.rs")


def change(filename, added=(), removed=(), status="modified", **extra):
    lines = ["@@ -1 +1 @@"]
    lines += ["-" + line for text in removed for line in text.split("\n")]
    lines += ["+" + line for text in added for line in text.split("\n")]
    return dict(filename=filename, status=status, patch="\n".join(lines),
                deletions=sum(line.startswith("-") for line in lines), **extra)


def must_require_approval():
    """(性質, ケース ID, 変更) を返す。どれも人間の承認が必要な変更。"""
    gap_names = list(GAPS)
    for bang, raw, name in itertools.product(("", "!"), ("", "r#"), ATTRIBUTES):
        for gaps in itertools.product(gap_names, repeat=3):
            if not bang and gaps[1] != "none":
                continue
            a, b, c = (GAPS[g] for g in gaps)
            text = "#" + a + bang + b + "[" + c + raw + ATTRIBUTES[name] + "]"
            case = f"{bang or 'outer'}:{raw}{name}:{'-'.join(gaps)}"
            yield "suppression", case, change("src/lib.rs", added=[text])
    for path in TOOL_CONFIGS:
        yield "tool-config", path, change(path, added=["x = 1"])
    for case, text in MANIFEST_EDITS.items():
        yield "manifest", case, change("Cargo.toml", added=[text])
    for line in ("allowed-tools: Bash(*)", "hooks:", "!`git push`", "```!"):
        yield "skill-grant", line, change(".agents/skills/pr/SKILL.md", added=[line])
    skill = ".agents/skills/pr/SKILL.md"
    yield "skill-grant", "symlink", dict(
        filename=skill, status="added", deletions=0,
        patch="@@ -0,0 +1 @@\n+../../../docs/x.md\n\\ No newline at end of file")
    yield "skill-grant", "renamed-in", change(
        skill, added=["x y"], status="renamed", previous_filename="docs/x.md")
    for path, line in itertools.product(TEST_FILES, CHECKS):
        yield "removed-check", f"{path}:{line}", change(path, removed=["    " + line])
    for path in TEST_FILES:
        yield "added-disable", f"{path}:block-comment", change(path, added=["/*", "*/"])
        yield "added-disable", f"{path}:early-return", change(path, added=["    return;"])
        yield "added-disable", f"{path}:early-return-ok", change(path, added=["    return Ok(());"])
        yield "added-disable", f"{path}:inline-return", change(path, added=["    if true { return; }"])
        yield "added-disable", f"{path}:inline-return-ok", change(path, added=["    if true { return Ok(()) }"])
    for destination in ("tests/api/health.rs.bak", "docs/health.txt"):
        yield "moved-test", destination, change(
            destination, removed=["    assert!(ok);"], status="renamed",
            previous_filename="tests/api/health.rs")
    yield "moved-test", "src/unused.rs", change(
        "src/unused.rs", added=["x"], status="renamed", previous_filename="tests/api.rs")
    yield "moved-test", "src/old.txt", change(
        "src/old.txt", added=["x"], status="renamed", previous_filename="src/lib.rs")


def must_not_require_approval():
    """承認なしで通る通常の変更。全部に承認を求める検査は役に立たない。"""
    for path in ("README.md", "src/application/check_health.rs", "docs/articles/tool.md",
                 "src/presentation/error.rs", "docs/adr/0001-x.md",
                 "docs/api/specification.md", "src/infrastructure/database.rs",
                 ".agents/skills/pr/SKILL.md"):
        yield "ordinary", path, change(path, added=["fn example() {}"])
    yield "ordinary", "japanese-line", change(".agents/skills/pr/SKILL.md", added=["前提と背景"])
    yield "ordinary", "new-test", change("tests/api/health.rs", added=["#[tokio::test]"])
    yield "ordinary", "cfg-test", change("src/lib.rs", added=["#[cfg(test)]\nmod tests;"])
    yield "ordinary", "dependency", change("Cargo.toml", added=['axum = "0.8"'])


def load_policy(source):
    module = types.ModuleType("policy")
    exec(compile(source, str(POLICY), "exec"), module.__dict__)
    return module.reason


def violations(reason):
    found = {f"{prop}\t{case}" for prop, case, c in must_require_approval() if reason(c) is None}
    found |= {f"{prop}\t{case}" for prop, case, c in must_not_require_approval() if reason(c) is not None}
    return found


# policy.py を1か所ずつ壊したもの。どれも検出できなければ、この検査は信用できない。
MUTANTS = {
    "suppression check removed": ("SUPPRESSION.search(added) or ", ""),
    ".github unprotected": (r"\.github|\.githooks|", r"\.githooks|"),
    "comment check removed": (" or COMMENTED_ATTRIBUTE.search(added)", ""),
    "disabling check removed": ("if DISABLING.search(added):", "if False:"),
    "moved test check removed": ('previous.startswith("tests/") or ', ""),
    "test targets check removed": (" or TARGETS.search(added)", ""),
    "removed asserts ignored": (r"\b(?:(?:debug_)?assert\w*|panic|matches|unreachable)\s*!|", ""),
    "protected paths ignored": ('return "protected path"', "pass"),
    "skill grants ignored": (' or SKILL_GRANTS.search(added)', ""),
    "everything needs approval": ("    return None\n", '    return "x"\n'),
}


def self_test(source, baseline):
    ok = True
    for name, (old, new) in MUTANTS.items():
        if source.count(old) != 1:
            print(f"STALE   {name}: policy.py に変異の対象が1か所ありません")
            ok = False
            continue
        added = violations(load_policy(source.replace(old, new))) - baseline
        print(f"{'caught' if added else 'MISSED'}  {name} (+{len(added)})")
        ok = ok and bool(added)
    return ok


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--mutants", action="store_true", help="検査が失敗できることを確かめる")
    parser.add_argument("--list", action="store_true", help="違反を1件ずつ表示する")
    args = parser.parse_args()
    source = POLICY.read_text()
    found = violations(load_policy(source))
    if args.mutants:
        sys.exit(0 if self_test(source, found) else 3)
    known = set(KNOWN.read_text().splitlines()) if KNOWN.exists() else set()
    cases = list(must_require_approval()) + list(must_not_require_approval())
    for prop in dict.fromkeys(p for p, _, _ in cases):
        total = sum(p == prop for p, _, _ in cases)
        bad = sorted(v for v in found if v.split("\t")[0] == prop)
        new = [v for v in bad if v not in known]
        print(f"{prop:14} {total:4} cases  {len(bad):4} violations  {len(new):4} new")
        for v in (bad if args.list else new[:10]):
            print("    " + v.split("\t", 1)[1] + ("  [NEW]" if v in new else ""))
    for v in sorted(known - found):
        print("no longer violates: " + v)
    sys.exit(2 if found - known else 1 if found else 0)


if __name__ == "__main__":
    main()
