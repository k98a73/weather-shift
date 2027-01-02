import unittest

from checks import violation


class Checks(unittest.TestCase):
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
