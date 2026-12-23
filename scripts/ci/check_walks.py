#!/usr/bin/env python3
"""The check that every screen has its walk (UXQ-1.1), a part of `ci-scripts`.

The screens are read from the application, never from a list of this check: each `screen` of the
type `Address` of `browser/src/router/addresses.ts`, with `administration` in the place of which
each of its areas (`ADMINISTRATION_AREAS`) is one, and Sign-in, which has no address. The walk of a
screen is a call `walk("<screen>", ...)` in a file `browser/tests/end-to-end/walks/*.walk.end-to-end.ts`;
the list of its acts (UXQ-1.7) is its member of `acts.json` beside them.

A screen without a walk, a walk of a screen that does not exist, two walks of one screen, and a list
of acts of a screen without a walk each give one line.

Usage: python3 scripts/ci/check_walks.py [root]
"""
import json
import re
import sys
from pathlib import Path

ADDRESSES = Path("browser/src/router/addresses.ts")
WALKS = Path("browser/tests/end-to-end/walks")
ADDRESS_TYPE = re.compile(r"export type Address =\n(.*?);\n\n", re.DOTALL)
SCREEN = re.compile(r'readonly screen: "([\w-]+)"')
AREAS = re.compile(r"export const ADMINISTRATION_AREAS = \[(.*?)\]", re.DOTALL)
WALK = re.compile(r'^walk\("([\w-]+)"', re.MULTILINE)
ADMINISTRATION = "administration"
SIGN_IN = "sign-in"


def screens(addresses):
    """Return the screens of the source `addresses`, Sign-in last; none when it cannot be read."""
    types, areas = ADDRESS_TYPE.search(addresses), AREAS.search(addresses)
    if types is None or areas is None:
        return []
    found = []
    for screen in SCREEN.findall(types.group(1)):
        if screen == ADMINISTRATION:
            found += [f"{ADMINISTRATION}-{area}" for area in re.findall(r'"([\w-]+)"', areas.group(1))]
        else:
            found.append(screen)
    return [*found, SIGN_IN]


def problems(root):
    """Return one line for each screen or walk of the repository at `root` that misses the other."""
    expected = screens((root / ADDRESSES).read_text(encoding="utf-8"))
    if not expected:
        return [f"{ADDRESSES}: the screens cannot be read (UXQ-1.1)"]
    walked = [
        (screen, path.relative_to(root))
        for path in sorted((root / WALKS).glob("*.walk.end-to-end.ts"))
        for screen in WALK.findall(path.read_text(encoding="utf-8"))
    ]
    names = [screen for screen, _ in walked]
    acts = json.loads((root / WALKS / "acts.json").read_text(encoding="utf-8"))
    found = [f"{ADDRESSES}: the screen {screen} has no walk (UXQ-1.1)"
             for screen in expected if screen not in names]
    found += [f"{path}: {screen} is no screen of the application (UXQ-1.1)"
              for screen, path in walked if screen not in expected]
    found += [f"{WALKS}: the screen {screen} has {names.count(screen)} walks (UXQ-1.1)"
              for screen in sorted(set(names)) if names.count(screen) > 1]
    found += [f"{WALKS / 'acts.json'}: {screen} has no walk (UXQ-1.7)"
              for screen in acts if screen not in names]
    return found


def main():
    """Print the problems of the repository; return 1 when there is one."""
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).resolve().parents[2]
    found = problems(root)
    print("\n".join(found), end="\n" if found else "")
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main())
