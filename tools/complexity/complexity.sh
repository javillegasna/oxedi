#!/usr/bin/env bash
# Measures cyclomatic complexity and nesting of every function in the Rust, Python and TypeScript
# sources and compares them with .github/complexity-baseline.txt (complexity.py says how).
# Measured: crates/*/src (Rust), crates/*/python and crates/*/scripts (Python), ui/src
# (TypeScript). Not measured: tests (tests/, test/, tests.rs, *.test.ts, *.browser.test.ts),
# stories (*.stories.ts), type declarations (*.d.ts), benches, examples, the tooling under
# .github/, tools/, ui/.storybook, ui/tests and ui/*.ts (the UI package's build files), docs/, and
# anything git does not track (target/, site/) or that is not a source file (the generated .pyi
# stubs).
# lizard's TypeScript reader stops at a template literal written inside another's ${...} (a Lit
# template nested in a template): the functions after it in that file are not measured.
# The duplicate check reads every tracked .rs, .py, .js, .mjs, .cjs and .ts file, tests, stories,
# benches, examples and tooling included, and fails on any copied block but a list of `mod`
# declarations; no block it reports holds an import statement.
# A baseline function the change modifies must end within the targets. The change is measured
# against $COMPLEXITY_BASE; unset, that is $COMPLEXITY_PUSH_BEFORE on a push in CI, the first
# parent of HEAD on a pull request (the checkout is the merge with the base branch) and
# origin/master elsewhere.
# Needs uv: lizard.sh runs complexity.py with the pinned lizard. Arguments go to complexity.py:
# --update rewrites the baseline, --accept PATH::FUNCTION records a reviewed exception.
set -euo pipefail

cd "$(dirname "$0")/../.."
# On a push the base is the commit before the push, as ci.yml's path filters use it; a new
# branch (all-zero commit) and a pull request use the first parent of HEAD.
before=${COMPLEXITY_PUSH_BEFORE:-}
case "${GITHUB_EVENT_NAME:-}" in
  push)
    if [ -n "$before" ] && [ -n "${before//0/}" ]; then
      git cat-file -e "$before^{commit}" 2> /dev/null \
        || git fetch --quiet --no-tags origin "$before" 2> /dev/null || true
      : "${COMPLEXITY_BASE:=$before}"
    else
      : "${COMPLEXITY_BASE:=HEAD^1}"
    fi
    ;;
  pull_request) : "${COMPLEXITY_BASE:=HEAD^1}" ;;
esac
export COMPLEXITY_BASE
files=$(mktemp)
all=$(mktemp)
trap 'rm -f "$files" "$all"' EXIT

git ls-files -- \
  'crates/*/src/*.rs' 'crates/*/python/*.py' 'crates/*/scripts/*.py' 'ui/src/*.ts' \
  | grep -vE '(^|/)tests?(/|\.rs$)|\.(test|stories|d)\.ts$' > "$files"
git ls-files -- '*.rs' '*.py' '*.js' '*.mjs' '*.cjs' '*.ts' > "$all"

tools/complexity/lizard.sh tools/complexity/complexity.py .github/complexity-baseline.txt --files "$files" --duplicates "$all" "$@"
