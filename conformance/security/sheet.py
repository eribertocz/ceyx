"""What the release sheet binds (REL-2.2, REL-2.3), read from the constants of the script that
writes it, `scripts/release/release_sheet.py`, so that a test never keeps a copy of the keys."""
import ast
from pathlib import Path

SCRIPT = Path(__file__).resolve().parents[2] / "scripts" / "release" / "release_sheet.py"


def constants(*names):
    """The values of the constants `names` of the script, which is read and not run: it needs
    packages only a release installs."""
    tree = ast.parse(SCRIPT.read_text(encoding="utf-8"))
    found = {}
    for statement in tree.body:
        if isinstance(statement, ast.Assign) and isinstance(statement.targets[0], ast.Name):
            name = statement.targets[0].id
            if name in names:
                found[name] = ast.literal_eval(statement.value)
    return [found[name] for name in names]


COMMANDS, BINDINGS, STATE = constants("COMMANDS", "BINDINGS", "STATE")
