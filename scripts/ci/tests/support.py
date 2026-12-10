"""Shared helpers of the tests of the checks: a temporary repository and the import path."""
import pathlib
import sys
import tempfile

SCRIPTS = pathlib.Path(__file__).resolve().parent.parent
if str(SCRIPTS) not in sys.path:
    sys.path.insert(0, str(SCRIPTS))

WORKSPACE_MANIFEST = """[workspace]
members = ["crates/*"]

[workspace.lints.rust]
unsafe_code = "forbid"
"""

CRATE_MANIFEST = """[package]
name = "ceyx-example"

[lints]
workspace = true
"""


class TemporaryRepository:
    """A folder that holds an invented repository, removed when the test ends."""

    def __init__(self, test_case):
        folder = tempfile.TemporaryDirectory()
        test_case.addCleanup(folder.cleanup)
        self.root = pathlib.Path(folder.name)
        self.write("Cargo.toml", WORKSPACE_MANIFEST)
        self.write("crates/example/Cargo.toml", CRATE_MANIFEST)
        self.write("size-exceptions.toml", "# None.\n")

    def write(self, relative, text):
        """Write `text` at the path `relative` of the repository."""
        path = self.root / relative
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")
        return path


def code_lines(count, start=0):
    """Return `count` lines of invented Rust code, each a distinct constant."""
    return "".join(f"const VALUE_{start + index}: u32 = {index};\n" for index in range(count))
