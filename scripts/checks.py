"""Check direct Rust references across layer boundaries."""

from pathlib import Path
import re
import sys


def violation(path, code):
    if path == "src/main.rs" and re.search(r"\b(?:sqlx|reqwest|domain|infrastructure)\s*::", code):
        return True
    if path == "src/domain.rs" or path.startswith("src/domain/"):
        return bool(re.search(r"\b(?:axum|sqlx|reqwest|application|infrastructure|presentation|jobs)\s*::", code))
    if path == "src/presentation.rs" or path.startswith("src/presentation/"):
        return bool(re.search(r"\b(?:sqlx|reqwest|infrastructure)\s*::", code))
    if path == "src/jobs.rs" or path.startswith("src/jobs/"):
        return bool(re.search(r"\b(?:axum|sqlx|reqwest|domain|infrastructure|presentation)\s*::", code))
    return False


if __name__ == "__main__":
    for path in Path("src").rglob("*.rs"):
        if violation(str(path), path.read_text()):
            sys.exit(f"Check layer dependencies in {path}")
