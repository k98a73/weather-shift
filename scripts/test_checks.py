import unittest

from checks import violation
from policy import reason


def risk(name, patch="+fn example() {}", **options):
    return reason(dict(filename=name, patch=patch, status="modified", deletions=1) | options)


class Checks(unittest.TestCase):
    def test_normal(self):
        for path in ("README.md", "src/application/create_reservation.rs", "docs/articles/tool.md",
                     "docs/adr/0001.md", "src/infrastructure/database.rs",
                     "src/infrastructure/database/query.rs", ".agents/skills/pr/SKILL.md"):
            self.assertIsNone(risk(path))
        self.assertIsNone(risk("tests/api.rs", "+#[test]", deletions=0))

    def test_sensitive(self):
        for path in ("AGENTS.md", ".github/workflows/ci.yml", ".betterleaksignore",
                     ".githooks/pre-commit", "infra/app.tf", "migrations/001.sql",
                     "docs/agents/domain.md", "scripts/checks.py", "tests/api.rs",
                     ".agents/skills/x/scripts/check.py", "verification/anneal/src/lib.rs"):
            with self.subTest(path=path):
                self.assertIsNotNone(risk(path))
        self.assertTrue(risk("old", previous_filename="AGENTS.md"))
        self.assertTrue(risk("new", None))
        self.assertTrue(risk("Cargo.toml", "+[lints.rust]", deletions=0))
        for patch in ("+#![allow(unused)]", "+#[ignore]", "+#[expect(dead_code)]",
                      "+#[cfg_attr(test, ignore)]", "-   assert_eq!(a, b);", "-#[tokio::test]"):
            self.assertTrue(risk("src/lib.rs", patch))

    def test_agent_permissions(self):
        for path in (".agents/agents/poteto-agent.md", ".agents/rules/x.md",
                     ".agents/hooks.json", ".agents/mcp_config.json"):
            with self.subTest(path=path):
                self.assertTrue(risk(path))
        for line in ("allowed-tools: Bash(*)", "hooks:", '"hooks": {}', "- !`git push`", "```!"):
            with self.subTest(line=line):
                self.assertTrue(risk(".agents/skills/pr/SKILL.md", "+" + line, deletions=0))

    def test_skill_replaced_without_visible_grants(self):
        skill = ".agents/skills/pr/SKILL.md"
        self.assertTrue(risk(skill, "@@ -0,0 +1 @@\n+../../../docs/x.md\n\\ No newline at end of file"))
        self.assertIsNone(risk(skill, "@@ -3 +3 @@\n-背景\n+前提と背景"))
        self.assertTrue(risk(skill, status="renamed", previous_filename="docs/x.md"))

    def test_secret_scan_suppression(self):
        for marker in ("betterleaks:allow", "gitleaks:allow"):
            with self.subTest(marker=marker):
                self.assertTrue(risk("src/application/client.rs", "+let t = 1; // " + marker))
                self.assertTrue(risk("docs/articles/tool.md", "+" + marker, deletions=0))

    def test_disabled_modules(self):
        for patch in ("-mod tests;", "-    pub mod slot;", "-pub(crate) mod hold;",
                      "+#[cfg(any())]", "+#![cfg(any())]", "+#[cfg(all(test, any()))]", "+#[cfg("):
            with self.subTest(patch=patch):
                self.assertTrue(risk("src/lib.rs", patch))
        for patch in ("+mod tests;", "+#[cfg(test)]", "+    # [ cfg ( test ) ]"):
            with self.subTest(patch=patch):
                self.assertIsNone(risk("src/lib.rs", patch))

    def test_manifest_test_targets(self):
        for line in ("autotests = false", "autobins = false", "autolib = false", "test = false",
                     "harness = false", 'required-features = ["slow"]'):
            with self.subTest(line=line):
                self.assertTrue(risk("Cargo.toml", "+" + line, deletions=0))
        for line in ('axum = "0.8"', 'axum-test = "17"'):
            with self.subTest(line=line):
                self.assertIsNone(risk("Cargo.toml", "+" + line, deletions=0))

    def test_disguised_attributes(self):
        for patch in ("+#[r#ignore]", "+#[r#cfg(any())]", "+#[/* */ allow(unused)]",
                      "+#/* /* */ */[ignore]", "+#! // x\n+[expect(dead_code)]",
                      '+#[path = "empty.rs"]'):
            with self.subTest(patch=patch):
                self.assertTrue(risk("src/lib.rs", patch, deletions=0))

    def test_disabled_by_addition(self):
        for patch in ("+/*", "+    return;", "+    return Ok(());",
                      "+    if true { return; }", "+    if true { return Ok(()) }", "+    _ => return,"):
            with self.subTest(patch=patch):
                self.assertTrue(risk("src/lib.rs", patch, deletions=0))

    def test_removed_macro_checks(self):
        for patch in ("-    debug_assert!(ok);", "-    debug_assert_eq!(a, b);", "-    unreachable!();"):
            with self.subTest(patch=patch):
                self.assertTrue(risk("src/lib.rs", patch))

    def test_moved_out_of_compilation(self):
        for name, previous in (("docs/health.txt", "tests/api/health.rs"), ("src/old.txt", "src/lib.rs"),
                               ("src/unused.rs", "tests/api.rs")):
            with self.subTest(name=name):
                self.assertTrue(risk(name, status="renamed", previous_filename=previous))

    def test_overriding_config_and_targets(self):
        self.assertTrue(risk(".clippy.toml", deletions=0))
        for patch in ("+doctest = false", '+"test" = false', "+[[test]]", '+path = "empty.rs"'):
            with self.subTest(patch=patch):
                self.assertTrue(risk("Cargo.toml", patch, deletions=0))

    def test_jobs_boundaries(self):
        for path in ("src/jobs.rs", "src/jobs/weather.rs"):
            for code in ("use sqlx::PgPool;", "use crate::infrastructure::Client;"):
                with self.subTest(path=path, code=code):
                    self.assertTrue(violation(path, code))
        self.assertFalse(violation("src/jobs.rs", "use crate::application::Judge;"))

    def test_module_roots(self):
        self.assertTrue(violation("src/domain.rs", "use sqlx::Pool;"))
        self.assertTrue(violation("src/presentation.rs", "use crate::infrastructure::Client;"))
        self.assertFalse(violation("src/presentation.rs", "use axum::Router;"))

    def test_boundaries(self):
        self.assertTrue(violation("src/domain/user.rs", "use axum::Router;"))
        self.assertTrue(violation("src/presentation/routes.rs", "sqlx::query()"))
        self.assertTrue(violation("src/main.rs", "use crate::domain::Slot;"))
        self.assertFalse(violation("src/infrastructure/database.rs", "use sqlx::Pool;"))
        self.assertFalse(violation("src/domain/user.rs", "use std::time::Duration;"))
