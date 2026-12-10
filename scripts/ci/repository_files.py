"""Finding the files of the repository that the checks `unsafe` and `size` read."""
import pathlib

SKIPPED_FOLDERS = {"target", "node_modules", ".git"}


def files_under(root, folder, suffixes):
    """Return the paths, relative to `root` and sorted, of the files under `folder` with a suffix.

    Build and dependency folders (`target`, `node_modules`) are skipped.
    """
    base = pathlib.Path(root) / folder
    if not base.is_dir():
        return []
    found = []
    for path in base.rglob("*"):
        relative = path.relative_to(root)
        if SKIPPED_FOLDERS.intersection(relative.parts) or not path.is_file():
            continue
        if path.name.endswith(tuple(suffixes)):
            found.append(relative.as_posix())
    return sorted(found)


def read_text(root, relative):
    """Return the text of the file at `relative` under `root`."""
    return (pathlib.Path(root) / relative).read_text(encoding="utf-8")


def report(problems):
    """Print each problem on its own line and return the exit status: 0 when there is none."""
    for problem in problems:
        print(problem)
    return 1 if problems else 0


def repository_root():
    """Return the root of this repository: two folders above `scripts/ci`."""
    return pathlib.Path(__file__).resolve().parent.parent.parent
