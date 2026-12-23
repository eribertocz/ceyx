"""The SPDX expressions of the components of a release (REL-1.3).

An identifier is known when its standard text is kept in `scripts/release/licenses/`, as
`<identifier>.txt`: a license that no component had before enters with its text, or the release
stops. The operator `WITH` is refused, as no component has an exception today.
"""
import pathlib
import re

LICENSES = pathlib.Path(__file__).resolve().parent / "licenses"
IDENTIFIER = re.compile(r"[A-Za-z0-9][A-Za-z0-9.-]*")


class NotAnExpression(ValueError):
    """The text is not an SPDX expression of the licenses this repository keeps."""


def standard_text(identifier):
    """Return the standard text of a license; raise NotAnExpression when it is not kept."""
    path = LICENSES / f"{identifier}.txt"
    if not IDENTIFIER.fullmatch(identifier) or not path.is_file():
        raise NotAnExpression(f"{identifier!r} has no text in scripts/release/licenses/")
    return path.read_text(encoding="utf-8")


def _operand(tokens, found):
    """Consume one identifier or one expression in parentheses; return whether it was there."""
    if not tokens:
        return False
    token = tokens.pop(0)
    if token == "(":
        return _expression(tokens, found) and bool(tokens) and tokens.pop(0) == ")"
    if token in (")", "AND", "OR", "WITH"):
        return False
    standard_text(token)
    found.append(token)
    return True


def _expression(tokens, found):
    """Consume operands joined by `AND` and `OR`; return whether they are well formed."""
    if not _operand(tokens, found):
        return False
    while tokens and tokens[0] in ("AND", "OR"):
        tokens.pop(0)
        if not _operand(tokens, found):
            return False
    return True


def identifiers(expression):
    """Return the identifiers of `expression`, each once, in the order they are written.

    Raises NotAnExpression unless it is an SPDX expression whose identifiers are all known.
    """
    tokens = expression.replace("(", " ( ").replace(")", " ) ").split()
    found = []
    if not _expression(tokens, found) or tokens:
        raise NotAnExpression(f"{expression!r} is not an SPDX expression")
    return list(dict.fromkeys(found))
