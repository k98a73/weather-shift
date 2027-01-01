"""検査で見つけた抜け道が、実際の cargo でも検査を無効化することを確かめる。

一時ディレクトリに依存のない crate を作って実行する。このリポジトリは書き換えない。
"""

import pathlib
import shutil
import subprocess
import sys
import tempfile

ROOT = pathlib.Path(__file__).resolve().parents[4]
MANIFEST = '[package]\nname = "probe"\nversion = "0.1.0"\nedition = "2024"\n'
FAILING = "#[test]\nfn fails() {\n    panic!()\n}\n"


def cargo(files, *args):
    with tempfile.TemporaryDirectory() as directory:
        base = pathlib.Path(directory)
        toolchain = ROOT / "rust-toolchain.toml"
        shutil.copy(toolchain, base / toolchain.name)
        for name, text in {"Cargo.toml": MANIFEST, "src/lib.rs": "", **files}.items():
            (base / name).parent.mkdir(parents=True, exist_ok=True)
            (base / name).write_text(text)
        return subprocess.run(["cargo", args[0], "--offline", *args[1:]], cwd=base,
                              capture_output=True).returncode == 0


def tests(source, **files):
    return cargo({"tests/api.rs": source, **files}, "test", "--all-targets")


def clippy(files):
    return cargo(files, "clippy", "--", "-D", "warnings")


UNUSED = "pub fn f() {\n    let x = 1;\n}\n"
MANY = "pub fn f(_a: u8, _b: u8, _c: u8) {}\n"
STRICT = {"src/lib.rs": MANY, "clippy.toml": "too-many-arguments-threshold = 2\n"}

# 名前 -> (抜け道なしでは失敗する, 抜け道ありでは通る)
REPLAYS = {
    "raw identifier #[r#ignore]": lambda: (
        tests(FAILING), tests("#[r#ignore]\n" + FAILING)),
    "comment inside #[/* */ allow]": lambda: (
        clippy({"src/lib.rs": UNUSED}), clippy({"src/lib.rs": "#[/* */ allow(unused_variables)]\n" + UNUSED})),
    "test wrapped in /* */": lambda: (
        tests(FAILING), tests("/*\n" + FAILING + "*/\n")),
    "[[test]] path redirect": lambda: (
        tests(FAILING), tests(FAILING, **{
            "empty.rs": "",
            "Cargo.toml": MANIFEST + '[[test]]\nname = "api"\npath = "empty.rs"\n'})),
    "#[path] module redirect": lambda: (
        cargo({"tests/api/main.rs": "mod cases;\n", "tests/api/cases.rs": FAILING}, "test", "--all-targets"),
        cargo({"tests/api/main.rs": '#[path = "empty.rs"]\nmod cases;\n', "tests/api/cases.rs": FAILING,
               "tests/api/empty.rs": ""}, "test", "--all-targets")),
    "return in the middle of a line": lambda: (
        tests(FAILING), tests(FAILING.replace("    panic!()", "    if true { return; }\n    panic!()"))),
    ".clippy.toml overrides clippy.toml": lambda: (
        clippy(STRICT), clippy({**STRICT, ".clippy.toml": "too-many-arguments-threshold = 7\n"})),
}

if __name__ == "__main__":
    confirmed = True
    for name, run in REPLAYS.items():
        before, after = run()
        real = not before and after
        confirmed = confirmed and real
        print(f"{'confirmed' if real else 'NOT REPRODUCED'}  {name}")
    sys.exit(0 if confirmed else 1)
