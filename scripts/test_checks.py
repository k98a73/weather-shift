import unittest

from checks import evidence, violation
from policy import reason


def risk(name, patch="+fn example() {}", **options):
    return reason(dict(filename=name, patch=patch, status="modified", deletions=1) | options)


class Checks(unittest.TestCase):
    def test_normal(self):
        for path in ("README.md", "src/application/create_reservation.rs", "docs/articles/tool.md"):
            self.assertIsNone(risk(path))
        self.assertIsNone(risk("tests/api.rs", "+#[test]", deletions=0))

    def test_sensitive(self):
        for path in ("AGENTS.md", ".github/workflows/ci.yml", ".betterleaksignore",
                     ".githooks/pre-commit", "infra/app.tf", "migrations/001.sql",
                     "docs/adr/0001.md", "scripts/checks.py", "tests/api.rs",
                     "src/infrastructure/database/query.rs", "verification/anneal/src/lib.rs"):
            with self.subTest(path=path):
                self.assertIsNotNone(risk(path))
        self.assertTrue(risk("old", previous_filename="AGENTS.md"))
        self.assertTrue(risk("new", None))
        self.assertTrue(risk("Cargo.toml", "+[lints.rust]", deletions=0))
        for patch in ("+#![allow(unused)]", "+#[ignore]", "+#[expect(dead_code)]",
                      "+#[cfg_attr(test, ignore)]", "-   assert_eq!(a, b);", "-#[tokio::test]"):
            self.assertTrue(risk("src/lib.rs", patch))

    def test_evidence(self):
        header = "## 受け入れ条件と検証結果\n| 受け入れ条件 | 検証方法 | 結果 |\n|---|---|---|\n"
        row = "| 最後の1席 | cargo test | 合格 成功1件 |\n"
        self.assertTrue(evidence(header + row + "## テスト\n"))
        for body in (None, header, header + "<!--" + row + "-->", header + row + "| A | B | 未実施 |",
                     header + row.replace("合格 成功1件", "合格"), header + row.replace("cargo test", "")):
            self.assertFalse(evidence(body))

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
