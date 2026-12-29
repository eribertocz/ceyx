# The checks of the repository (AGENTS.md section 7): one line per check, the detail only of what fails.
# Each check of CIN-1.4 is one recipe, named as its job in `.github/workflows/ci.yml`.

set shell := ["bash", "-uc"]

# Keeps the scripts and their tests from writing caches into the repository.
export PYTHONDONTWRITEBYTECODE := "1"

# PRF-2.12: the test implementation of Accipiter, which the recipe `laboratory` builds and a test
# of any crate starts by this path.
export CEYX_LABORATORY := justfile_directory() / "target/perf/release/laboratory"

# Runs every check; fails when one of them fails.
check:
    #!/usr/bin/env bash
    set -u
    failed=0
    run() {
        local name="$1"
        local output
        if output="$("{{just_executable()}}" --justfile "{{justfile()}}" "${name}" 2>&1)"; then
            echo "ok    ${name}"
        else
            echo "FAIL  ${name}"
            echo "${output}"
            failed=1
        fi
    }
    run "format"
    run "lint"
    run "unsafe"
    run "size"
    run "test"
    run "dependencies"
    run "coverage"
    run "dependency-graph"
    run "doors"
    run "boundaries"
    run "rule-coverage"
    run "error-registry"
    run "texts"
    run "types"
    run "spec-structure"
    run "ci-scripts"
    run "size-budget"
    exit "${failed}"

# ENG-3.3: Rust and browser code are formatted (`rustfmt`; Prettier with its Svelte plugin).
format:
    cargo fmt --check
    npm --prefix browser ci --no-audit --no-fund
    npm --prefix browser run format

# ENG-3.3, ENG-3.5, ENG-3.8: clippy pedantic as errors, functions of at most 50 lines and at most
# two booleans in a type or among the parameters of a function (`clippy.toml`). TST-1.3: no test
# skipped or retried in its code. ENG-5.8: every public function of the modules it names has an
# example. ENG-3.3, ENG-3.11, ENG-1.2: `oxlint` over the browser application, warnings as errors.
lint:
    cargo clippy --all-targets --locked -- -D warnings
    npm --prefix browser ci --no-audit --no-fund
    npm --prefix browser run lint
    python3 scripts/ci/check_skips.py
    python3 scripts/ci/check_examples.py

# ENG-3.1: no unsafe code, in any crate.
unsafe:
    python3 scripts/ci/check_unsafe.py

# ENG-3.5: code files of at most 400 lines, no file over 600, exceptions only as listed.
size:
    python3 scripts/ci/check_size.py

# PRF-2.6, PRF-2.12: the programs of `perf/`, a workspace of its own whose lock file is not the one
# of the server: the fixtures, the test implementation of Accipiter and what measures it. The tests
# and the lints of that workspace are run by `ci-scripts`.
laboratory:
    cargo build --locked --release --manifest-path perf/Cargo.toml --target-dir target/perf

# CIN-1.4: the unit tests, server and browser. ENG-5.8: the examples of the documentation.
test: laboratory
    cargo test --locked --all-targets
    cargo test --locked --doc
    npm --prefix browser ci --no-audit --no-fund
    npm --prefix browser test

# ENG-7.1, ENG-7.3, CIN-1.4: approved dependencies, licences, sources, advisories, lock files;
# the advisories of the browser's dependencies, read only from its lock file.
dependencies:
    cargo deny --log-level error check
    npm --prefix browser audit --package-lock-only --audit-level=low

# TST-1.9: the lines and regions of each crate (`cargo llvm-cov`, test files excluded) and the
# lines and branches of each module of the browser application (Vitest with V8), each at or over
# its floor in `coverage-floors.toml`; no floor lower than on `origin/main`.
coverage: laboratory
    mkdir -p target/coverage
    cargo llvm-cov --workspace --locked --json --summary-only --ignore-filename-regex '(/tests/|/tests\.rs$)' --output-path target/coverage/server.json
    npm --prefix browser ci --no-audit --no-fund
    npm --prefix browser run coverage
    python3 scripts/ci/check_coverage.py --base origin/main target/coverage/server.json target/coverage/browser/coverage-summary.json

# ENG-2.1: the order of the modules.
dependency-graph:
    python3 scripts/ci/check_dependency_graph.py

# ENG-1.2: every library only behind its door, in Rust and in the browser.
doors:
    python3 scripts/ci/check_doors.py

# ENG-4.2: time and randomness only through the port Clock and randomness. ENG-3.12: no markup
# from strings in the browser application. DSG-1.3, DSG-1.4, DSG-2.4, ENG-3.15: styles only from
# the design tokens, with the custom properties the door `design/` generates from the tokens
# document, and only pairs the document declares. DSG-3.5: the check `palette`, the colors of the
# tokens document in the four themes.
boundaries:
    python3 scripts/ci/check_boundaries.py
    python3 scripts/ci/check_styles.py
    python3 scripts/ci/check_palette.py
    node browser/scripts/check-design-literals.mjs browser/src

# TST-1.1, CFS-1.3: every test cites a rule, and every rule a test or a case cites exists.
rule-coverage:
    python3 scripts/ci/check_rule_coverage.py --tests

# ERR-1.2: no code outside the registry, in the code, the contracts and the conformance suite.
error-registry:
    cargo test --locked -p ceyx-contracts --lib error::tests::

# TST-1.1, CIN-4.2: every rule of a version's coverage scope has a test or a case (release gate).
rule-coverage-version version:
    python3 scripts/ci/check_rule_coverage.py --version {{version}}

# ENG-3.17, ENG-3.14: the text catalog against itself, the code and the registry of codes.
texts:
    python3 scripts/ci/check_texts.py

# ENG-3.11: TypeScript in strict mode, the components included (`svelte-check`), without a warning.
types:
    node --version
    npm --prefix browser ci --no-audit --no-fund
    npm --prefix browser run typecheck

# CIN-1.5: the specification's structure and generated files.
spec-structure:
    python3 scripts/build_index.py --check

# TST-1.7: the tests of the checks themselves.
ci-scripts:
    python3 -m unittest discover -s scripts/ci/tests -t .

# ENG-7.4, PRF-3.16: every chunk of the build of the browser application within its budget.
size-budget:
    npm --prefix browser ci --no-audit --no-fund
    npm --prefix browser run size-budget

# TST-2.5 kind 15, CIN-1.4: on a pull request into `base`, each fuzz target whose function it
# changes (`fuzz/targets.toml`), 5 minutes each, all at once; nothing outside a pull request. It
# needs `cargo-fuzz` 0.13.2 and is not part of `check`, which would take that long.
fuzz base:
    python3 fuzz/run.py changed "{{base}}"

# TST-2.5 kind 15, CIN-2.1: every fuzz target, one after another, 30 minutes in all, as the
# nightly workflow `garbage` runs it.
garbage:
    python3 fuzz/run.py all 1800

# TST-2.5 kinds 9 to 11, CIN-1.4: the checks in a real browser, inside the container of
# Playwright pinned by its digest, as the workflow `end-to-end` runs them (TST-2.1, CIN-1.1):
# Chromium, English, the four appearances (CIN-1.2). They are not part of `check`, which runs
# outside that container. `image` passes empty until the first reference image is approved.
image:
    npm --prefix browser ci --no-audit --no-fund
    npm --prefix browser run image

# TST-2.5 kind 10: each function by pointer, by touch and by keyboard.
interaction:
    npm --prefix browser ci --no-audit --no-fund
    npm --prefix browser run interaction

# TST-2.5 kind 11: the automatic checker with its WCAG 2.2 AA rule set, and names.
accessibility:
    npm --prefix browser ci --no-audit --no-fund
    npm --prefix browser run accessibility

# CIN-2.1: the three checks above in the three browsers, every language and the four
# appearances, as the nightly workflow `full-matrix` runs them inside the same container.
full-matrix:
    npm --prefix browser ci --no-audit --no-fund
    npm --prefix browser run full-matrix

# CIN-2.1, STO-12: the measurement of storage against the S3-compatible store of the
# environment (`CEYX_LOAD_ENDPOINT`, `CEYX_LOAD_BUCKET` and its keys), as the workflow
# `storage-load` runs it.
storage-load:
    cargo run --locked --release -p ceyx-activity-log --example storage_load

# CIN-2.1, STO-12.19: the measurement of the library and of the index against the same store, as
# the job `library-load` of the workflow `storage-load` runs it.
library-load:
    cargo run --locked --release -p ceyx-maintenance --example library_load

# PRF-8.2: every record measured on this machine, each value printed beside the published one: those
# of the server, on the S3-compatible store of the environment or, without one, on a folder of this
# machine, whose servers hold the browser application, as a release does; then those of the browser,
# in the Chromium of Playwright. With `server`, as the job `records` of the workflow `storage-load`
# runs it, only the first; with the program of another commit in `CEYX_LOAD_REFERENCE`, which `build`
# makes there, each time of it too, in turns with this one (PRF-8.3). With `counts`, as the check `speed-budgets` runs it, only what does not
# depend on the load of the machine, which fails when it is worse than its record (PRF-8.3).
records run="every":
    #!/usr/bin/env bash
    set -euo pipefail
    mkdir -p target
    if [ "{{run}}" != counts ]; then
        npm --prefix browser ci --no-audit --no-fund
        npm --prefix browser run generate
        npm --prefix browser run build
        export CEYX_APPLICATION="{{justfile_directory()}}/target/browser"
    fi
    cargo build --locked --release -p ceyx --example records
    if [ "{{run}}" = build ]; then
        exit 0
    fi
    # What the builds wrote reaches the disk before a time is taken, not while it is.
    sync
    target/release/examples/records "{{run}}" | tee target/records.txt
    if [ "{{run}}" = counts ]; then
        python3 scripts/ci/check_records.py compare counts target/records.txt
    elif [ "{{run}}" = every ]; then
        # The suite judges by the records of the runner: here its values are shown, not judged.
        npm --prefix browser run speed -- growth | tee -a target/records.txt || true
        python3 scripts/ci/check_records.py show target/records.txt
    fi

# PRF-7.2: what does not depend on the load of the machine: the counts of the records (PRF-8.3) and
# the instructions of the work of Ceyx on the fixtures, each at most 10 % over its committed count
# (`perf/counts/`). It needs `valgrind`. A count is never measured again to pass (PRF-7.6).
speed-budgets:
    "{{just_executable()}}" --justfile "{{justfile()}}" laboratory
    mkdir -p target/speed
    target/perf/release/fixtures definition dashboard_a > target/speed/dashboard_a.json
    target/perf/release/fixtures definition dashboard_b > target/speed/dashboard_b.json
    cargo build --locked --release -p ceyx --example speed
    python3 scripts/ci/check_speed.py count target/release/examples/speed target/speed > target/speed/counts.txt
    python3 scripts/ci/check_speed.py compare counts target/speed/counts.txt
    "{{just_executable()}}" --justfile "{{justfile()}}" records counts

# PRF-7.3: the absolute budgets, against the test implementation of Accipiter. On a machine that is
# not the one of `perf/reference-machine.toml` every value is printed and none is judged (PRF-2.1).
speed-absolute:
    "{{just_executable()}}" --justfile "{{justfile()}}" laboratory
    mkdir -p target/speed
    python3 scripts/ci/check_speed.py machine
    target/perf/release/measure > target/speed/absolute.txt
    python3 scripts/ci/check_speed.py compare absolute target/speed/absolute.txt

# PRF-9: a night of 60 minutes that breaks three servers over the store of the environment
# (`CEYX_LOAD_ENDPOINT`, `CEYX_LOAD_BUCKET` and its keys), as the job `chaos` of the workflow
# `storage-load` runs it. `just chaos --seed <seed>` breaks the same things in the same order as the
# night that printed that seed, `--minutes <minutes>` lasts another time, and `--only slow` breaks
# nothing but the time of the store.
chaos *arguments:
    cargo build --locked --release -p ceyx --example chaos
    target/release/examples/chaos {{arguments}}

# TST-2.5 kind 16, CIN-2.1, ADM-11.4: the last release, built from its tag, and this version on
# one S3-compatible store, as the job `upgrade` of the workflow `storage-load` runs it. It needs
# Docker, for the store, and the packages of `conformance/requirements.txt`.
upgrade:
    python3 conformance/upgrade/build.py target/upgrade
    python3 -m unittest discover -s conformance/upgrade -t .

# Runs the conformance cases of one rule or case identifier.
conformance id:
    #!/usr/bin/env bash
    set -u
    if [ -e conformance/run ]; then
        exec conformance/run "{{id}}"
    fi
    echo "No conformance runner yet: conformance/run does not exist."
