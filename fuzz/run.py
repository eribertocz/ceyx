#!/usr/bin/env python3
"""Runs the fuzz targets of `targets.toml` (TST-2.5 kind 15), built by `cargo fuzz` without a
sanitizer and with debug assertions, on the pinned stable toolchain.

- `changed <base branch>`: the check `fuzz` of a pull request (CIN-1.4). Each target whose paths
  the pull request changes against `origin/<base branch>`, every one at once, 5 minutes each.
  Without a base branch (not a pull request) it runs nothing.
- `all <seconds>`: the scheduled check `garbage` (CIN-2.1). Every target, one after another,
  the seconds shared between them.

The corpus committed under `corpus/<target>/` is read and never written: what a run finds goes
to a temporary folder. A crash, a time out or a leak fails the run; its input is printed in
base64, to be added to the corpus with a unit test that fails first. One line per target, and
the detail only of what fails.

Usage: python3 fuzz/run.py changed <base branch> | all <seconds> [--fuzz-dir <folder>]
"""
import argparse
import base64
import pathlib
import subprocess
import sys
import tempfile
import tomllib

FUZZ_DIR = pathlib.Path(__file__).resolve().parent
PULL_REQUEST_SECONDS = 300
LONGEST_INPUT_SECONDS = 30
BUILD = ["cargo", "fuzz", "build", "--sanitizer", "none", "--debug-assertions"]
SHOWN_LINES = 40


def read_targets(fuzz_dir):
    """Return each target of `targets.toml`, by name, with its paths."""
    with open(fuzz_dir / "targets.toml", "rb") as file:
        targets = tomllib.load(file)["targets"]
    return {name: entry["paths"] for name, entry in targets.items()}


def selected(targets, changed_paths):
    """Return, in the order of `targets`, the targets that `changed_paths` run."""
    chosen = set()
    for path in changed_paths:
        if path.startswith("fuzz/targets/") or path.startswith("fuzz/corpus/"):
            name = path.split("/")[2].removesuffix(".rs")
            chosen.update({name} & set(targets))
        elif path.startswith("fuzz/"):
            chosen.update(targets)
        else:
            chosen.update(name for name, paths in targets.items()
                          if any(path == known or (known.endswith("/") and path.startswith(known))
                                 for known in paths))
    return [name for name in targets if name in chosen]


def changed_paths(root, base):
    """Return the paths changed between `origin/<base>` and the commit checked out."""
    result = subprocess.run(["git", "diff", "--name-only", f"origin/{base}...HEAD"], cwd=root,
                            capture_output=True, text=True, check=True)
    return [line for line in result.stdout.split("\n") if line]


def binary(fuzz_dir, name):
    """Return the path of the built target `name`."""
    host = subprocess.run(["rustc", "-vV"], capture_output=True, text=True, check=True).stdout
    triple = next(line.split(": ", 1)[1] for line in host.split("\n") if line.startswith("host: "))
    return fuzz_dir / "target" / triple / "release" / name


def build(fuzz_dir):
    """Check the lock file and build every target; return the output when either fails."""
    for command in (["cargo", "fetch", "--locked", "--manifest-path", str(fuzz_dir / "Cargo.toml")],
                    BUILD + ["--fuzz-dir", str(fuzz_dir)]):
        result = subprocess.run(command, cwd=fuzz_dir.parent, capture_output=True, text=True,
                                check=False)
        if result.returncode != 0:
            return result.stdout + result.stderr
    return None


def start(fuzz_dir, name, seconds, folder):
    """Start the target `name` for `seconds`, writing its findings and its output in `folder`."""
    found = folder / name / "found"
    artifacts = folder / name / "artifacts"
    found.mkdir(parents=True)
    artifacts.mkdir()
    output = open(folder / name / "output", "w", encoding="utf-8")
    command = [str(binary(fuzz_dir, name)), str(found), str(fuzz_dir / "corpus" / name),
               f"-max_total_time={seconds}", f"-timeout={LONGEST_INPUT_SECONDS}",
               f"-artifact_prefix={artifacts}/"]
    process = subprocess.Popen(command, stdout=output, stderr=subprocess.STDOUT)
    return process, output


def outcome(name, process, output, folder):
    """Wait for the target `name`; return its line, and its detail when it failed."""
    status = process.wait()
    output.close()
    if status == 0:
        return [f"ok    {name}"], True
    lines = [f"FAIL  {name}"]
    text = (folder / name / "output").read_text(encoding="utf-8", errors="replace")
    lines += text.rstrip("\n").split("\n")[-SHOWN_LINES:]
    for artifact in sorted((folder / name / "artifacts").iterdir()):
        encoded = base64.b64encode(artifact.read_bytes()).decode("ascii")
        lines.append(f"input {artifact.name} (base64): {encoded}")
    return lines, False


def run(fuzz_dir, names, seconds, at_once):
    """Run the targets `names` for `seconds` each, all at once or one after another."""
    passed = True
    with tempfile.TemporaryDirectory() as temporary:
        folder = pathlib.Path(temporary)
        waves = [names] if at_once else [[name] for name in names]
        for wave in waves:
            running = [(name, *start(fuzz_dir, name, seconds, folder)) for name in wave]
            for name, process, output in running:
                lines, target_passed = outcome(name, process, output, folder)
                print("\n".join(lines))
                passed = passed and target_passed
    return passed


def main(arguments):
    """Run the mode of `arguments`; return the exit status."""
    parser = argparse.ArgumentParser()
    parser.add_argument("mode", choices=["changed", "all"])
    parser.add_argument("value")
    parser.add_argument("--fuzz-dir", type=pathlib.Path, default=FUZZ_DIR)
    options = parser.parse_args(arguments)
    fuzz_dir = options.fuzz_dir.resolve()
    targets = read_targets(fuzz_dir)
    if options.mode == "changed":
        names = selected(targets, changed_paths(fuzz_dir.parent, options.value)) if options.value else []
        seconds, at_once = PULL_REQUEST_SECONDS, True
    else:
        names = list(targets)
        seconds, at_once = max(1, int(options.value) // len(names)), False
    if not names:
        print("ok    fuzz: no target to run")
        return 0
    failure = build(fuzz_dir)
    if failure is not None:
        print(f"FAIL  build\n{failure}")
        return 1
    return 0 if run(fuzz_dir, names, seconds, at_once) else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
