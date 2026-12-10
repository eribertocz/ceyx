# The checks of the repository (AGENTS.md section 7): one line per check, the detail only of what fails.

set shell := ["bash", "-uc"]

# Runs every check; fails when one of them fails.
check:
    #!/usr/bin/env bash
    set -u
    failed=0
    run() {
        local name="$1"; shift
        local output
        if output="$("$@" 2>&1)"; then
            echo "ok    ${name}"
        else
            echo "FAIL  ${name}"
            echo "${output}"
            failed=1
        fi
    }
    run "format" cargo fmt --check
    run "clippy" cargo clippy --all-targets --quiet -- -D warnings
    run "test" cargo test --quiet
    run "dependencies" cargo deny --log-level error check
    run "specification index" python3 scripts/build_index.py --check
    exit "${failed}"

# Runs the conformance cases of one rule or case identifier.
conformance id:
    #!/usr/bin/env bash
    set -u
    if [ -e conformance/run ]; then
        exec conformance/run "{{id}}"
    fi
    echo "No conformance runner yet: conformance/run does not exist."
