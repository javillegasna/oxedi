#!/usr/bin/env bash
# Checks complexity.py's comparison with a baseline on hand-written measurements, then, through
# the pinned lizard (lizard.sh), its measures of TypeScript and its duplicate check.
# Run: tools/complexity/tests/complexity.sh
set -uo pipefail

script="$(cd "$(dirname "$0")/.." && pwd)/complexity.py"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
failed=0

baseline() {
  printf '# header\n' > "$tmp/baseline"
  printf '%s\n' "$@" | tr ' ' '\t' >> "$tmp/baseline"
}

measurements() {
  printf '%s\n' "$@" > "$tmp/measured.csv"
}

duplicates() {
  printf '%s\n' "$@" > "$tmp/duplicates.csv"
}

# expect STATUS PATTERN [ARGS...]: runs the check and wants that exit status and output line.
expect() {
  local status=$1 pattern=$2 output actual
  shift 2
  output=$(python3 "$script" "$tmp/baseline" --measurements "$tmp/measured.csv" "$@" 2>&1)
  actual=$?
  if [ "$actual" != "$status" ] || ! grep -qE -- "$pattern" <<< "$output"; then
    echo "FAIL: wanted status $status and /$pattern/, got $actual:"
    echo "$output"
    failed=1
  fi
}

baseline 'a.rs big 12 2' 'a.rs fmt 20 0' 'a.rs fmt 9 1'
measurements 'a.rs,big,12,2' 'a.rs,fmt,9,1' 'a.rs,fmt,20,0' 'a.rs,small,7,3'
expect 0 'ok, 4 functions measured'

measurements 'a.rs,big,12,2' 'a.rs,fmt,9,1' 'a.rs,fmt,20,0' 'a.rs,small,8,3'
expect 1 'FAIL a.rs: small: CCN 8, nesting 3 is over the targets'

measurements 'a.rs,big,12,2' 'a.rs,fmt,9,1' 'a.rs,fmt,20,0' 'a.rs,small,2,4'
expect 1 'FAIL a.rs: small: CCN 2, nesting 4 is over the targets'

measurements 'a.rs,big,13,2' 'a.rs,fmt,9,1' 'a.rs,fmt,20,0'
expect 1 "FAIL a.rs: big: CCN 13, nesting 2 is worse than the baseline's CCN 12, nesting 2"

measurements 'a.rs,big,12,4' 'a.rs,fmt,9,1' 'a.rs,fmt,20,0'
expect 1 "FAIL a.rs: big: CCN 12, nesting 4 is worse"

# Nesting within the target is not a regression of a function kept for its CCN.
measurements 'a.rs,big,12,3' 'a.rs,fmt,9,1' 'a.rs,fmt,20,0'
expect 0 'ok'

measurements 'a.rs,big,11,2' 'a.rs,fmt,9,1' 'a.rs,fmt,20,0'
expect 1 "STALE a.rs: big: CCN 11, nesting 2 is better than the baseline's CCN 12, nesting 2"

measurements 'a.rs,big,7,2' 'a.rs,fmt,9,1' 'a.rs,fmt,20,0'
expect 1 'STALE a.rs: big: baseline entry CCN 12, nesting 2 is now within the targets'

measurements 'a.rs,fmt,9,1' 'a.rs,fmt,20,0'
expect 1 'STALE a.rs: big: baseline entry .* or the function is gone'

# Functions sharing a name are compared worst with worst: a third one over the target is new.
measurements 'a.rs,big,12,2' 'a.rs,fmt,9,1' 'a.rs,fmt,20,0' 'a.rs,fmt,8,0'
expect 1 'FAIL a.rs: fmt: CCN 8, nesting 0 is over the targets'

measurements 'a.rs,big,13,2' 'a.rs,fmt,9,1' 'a.rs,fmt,20,0'
expect 1 'baseline was not updated' --update
grep -q 'big	12	2' "$tmp/baseline" || { echo "FAIL: a refused update changed the baseline"; failed=1; }

measurements 'a.rs,big,10,2' 'a.rs,fmt,20,0'
expect 0 'wrote .*rs 2' --update
if ! grep -q 'big	10	2' "$tmp/baseline" || grep -q 'fmt	9' "$tmp/baseline"; then
  echo "FAIL: the update did not lower big and drop the second fmt:"
  cat "$tmp/baseline"
  failed=1
fi

baseline 'a.rs big twelve 2'
expect 1 'expected path, function, ccn and nesting separated by tabs'

# A function whose file moved matches its gone entry; --update records the move.
baseline 'a.rs big 12 2' 'a.rs fmt 20 0'
measurements 'b.rs,big,11,2' 'a.rs,fmt,20,0'
expect 1 "MOVED b.rs: big: CCN 11, nesting 2 matches the gone baseline entry a.rs: big \(CCN 12, nesting 2\)"
expect 0 'wrote' --update
if ! grep -q 'b.rs	big	11	2' "$tmp/baseline" || grep -q 'a.rs	big' "$tmp/baseline"; then
  echo "FAIL: the update did not record the move:"
  cat "$tmp/baseline"
  failed=1
fi

# A moved function that got worse is not a move: it is new, and its old entry is stale.
baseline 'a.rs big 12 2'
measurements 'b.rs,big,13,2'
expect 1 'FAIL b.rs: big: CCN 13, nesting 2 is over the targets'
expect 1 'STALE a.rs: big: baseline entry CCN 12, nesting 2 is now within the targets'

# A function simplified below the targets still exists, so its entry cannot move to a new
# function of the same name elsewhere: the entry is stale and the new function fails.
baseline 'a.rs fmt 20 0'
measurements 'a.rs,fmt,5,0' 'b.rs,fmt,15,0'
expect 1 'STALE a.rs: fmt: baseline entry CCN 20, nesting 0 is now within the targets'
expect 1 'FAIL b.rs: fmt: CCN 15, nesting 0 is over the targets'
if grep -q MOVED <<< "$(python3 "$script" "$tmp/baseline" --measurements "$tmp/measured.csv")"; then
  echo "FAIL: an entry whose function still exists was taken as moved"
  failed=1
fi

# A reviewed exception is recorded on purpose with --accept.
baseline 'a.rs fmt 20 0'
measurements 'a.rs,fmt,21,0' 'a.rs,other,9,0'
expect 1 "make complexity-update ACCEPT='a.rs::fmt'"
expect 1 'baseline was not updated: 1 FAIL' --update --accept 'a.rs::fmt'
expect 0 'ACCEPTED FAIL a.rs: fmt: CCN 21' --update --accept 'a.rs::fmt' --accept 'a.rs::other'
grep -q 'a.rs	fmt	21	0' "$tmp/baseline" || { echo "FAIL: --accept did not raise fmt"; failed=1; }
expect 1 "--accept 'a.rs::nothing' names no function" --update --accept 'a.rs::nothing'
expect 2 'need --update' --accept 'a.rs::fmt'

# Sources measured for the first time enter the baseline with --adopt, unmarked; a worse function
# or a prefix with no new function is refused.
baseline 'a.rs big 12 2'
measurements 'a.rs,big,13,2' 'ui/src/a.ts,render,9,1' 'ui/src/b.ts,walk,3,4'
expect 1 'baseline was not updated: 1 FAIL' --update --adopt 'ui/src/'
measurements 'a.rs,big,12,2' 'ui/src/a.ts,render,9,1' 'ui/src/b.ts,walk,3,4'
expect 1 "--adopt 'web/' matches no function" --update --adopt 'web/'
expect 0 'ADOPTED FAIL ui/src/a.ts: render: CCN 9' --update --adopt 'ui/src/'
if ! grep -qP '^ui/src/a.ts\trender\t9\t1$' "$tmp/baseline" \
  || ! grep -qP '^ui/src/b.ts\twalk\t3\t4$' "$tmp/baseline"; then
  echo "FAIL: --adopt did not record the new sources unmarked:"; cat "$tmp/baseline"; failed=1
fi
expect 0 'ok, 3 functions measured'
expect 2 'need --update' --adopt 'ui/src/'

# The pull request report lists added and raised entries, counts moves and never fails.
printf '# old\na.rs\tfmt\t20\t0\na.rs\tbig\t12\t2\n' > "$tmp/old"
baseline 'a.rs fmt 22 0' 'b.rs big 12 2' 'c.rs fresh 9 1'
output=$(GITHUB_STEP_SUMMARY="$tmp/summary" python3 "$script" "$tmp/baseline" --compare-with "$tmp/old")
status=$?
for want in '::warning title=Complexity baseline::2 entry' \
  'a.rs. .fmt.: CCN 22, nesting 0, raised from CCN 20, nesting 0' \
  'c.rs. .fresh.: CCN 9, nesting 1, added' '1 entry\(ies\) moved' \
  '- .big.: .a\.rs. → .b\.rs., CCN 12, nesting 2'; do
  if [ "$status" != 0 ] || ! grep -qE -- "$want" <<< "$output"; then
    echo "FAIL: the report wanted /$want/ and status 0, got $status:"
    echo "$output"
    failed=1
  fi
done
grep -q 'entries added or raised' "$tmp/summary" || { echo "FAIL: no job summary written"; failed=1; }
output=$(python3 "$script" "$tmp/old" --compare-with "$tmp/old")
grep -q 'no entry added or raised' <<< "$output" || { echo "FAIL: unchanged report: $output"; failed=1; }

# Python nesting comes from the ast module: an elif sits at its if's level, a nested function
# and a comprehension do not deepen the enclosing one, try and with do.
cat > "$tmp/sample.py" <<'EOF'
def outer(x):
    if x:
        pass
    elif x > 1:
        for i in x:
            if i:
                pass
    else:
        with x:
            pass
    def inner():
        try:
            while x:
                pass
        except ValueError:
            pass
    return [y for y in x if y]


def flat(x):
    return [y for y in x if y]
EOF
depths=$(python3 -B -c "import sys; sys.path.insert(0, sys.argv[1]); import complexity; \
print(sorted(complexity.python_nesting(sys.argv[2]).items()))" "$(dirname "$script")" "$tmp/sample.py")
if [ "$depths" != "[(1, 3), (11, 2), (20, 0)]" ]; then
  echo "FAIL: Python nesting: wanted [(1, 3), (11, 2), (20, 0)], got $depths"
  failed=1
fi

# ---- the touch rule: a change that modifies a baseline function must leave it within the targets.
# These cases build a throwaway git repository, so the changed lines are real diffs.

repo="$tmp/repo"

# new_repo: a repository whose branch `base` holds a.rs of 20 lines.
new_repo() {
  rm -rf "$repo"
  mkdir "$repo"
  git -C "$repo" init -q -b main
  git -C "$repo" config user.email t@example.com
  git -C "$repo" config user.name t
  seq 1 20 | sed 's/^/line /' > "$repo/a.rs"
  git -C "$repo" add a.rs
  git -C "$repo" commit -q -m base
  git -C "$repo" branch base
}

# in_repo STATUS PATTERN [ARGS...]: like expect, run inside the repository against `base`.
in_repo() {
  local status=$1 pattern=$2 output actual
  shift 2
  output=$(cd "$repo" && python3 "$script" "$tmp/baseline" --measurements "$tmp/measured.csv" \
    --base base "$@" 2>&1)
  actual=$?
  if [ "$actual" != "$status" ] || ! grep -qE -- "$pattern" <<< "$output"; then
    echo "FAIL: wanted status $status and /$pattern/, got $actual:"
    echo "$output"
    failed=1
  fi
  last_output=$output
}

# no_line PATTERN: the last in_repo output must not hold that line.
no_line() {
  if grep -qE -- "$1" <<< "$last_output"; then
    echo "FAIL: output holds /$1/:"
    echo "$last_output"
    failed=1
  fi
}

# An uncommitted change inside big (lines 3 to 9), which stays over the targets.
new_repo
sed -i '5s/.*/changed/' "$repo/a.rs"
baseline 'a.rs big 12 2'
measurements 'a.rs,big,12,2,3,9'
in_repo 1 "TOUCHED a.rs::big ccn 12 nesting 2 \(targets: ccn 7, nesting 3\): this change modifies it; bring it within the targets by fixing its cause, or record a flat dispatch with make complexity-update ACCEPT='a.rs::big'"

# The same change, committed.
git -C "$repo" commit -q -am change
in_repo 1 'TOUCHED a.rs::big'

# A reviewed flat dispatch is exempt.
baseline 'a.rs big 12 2 flat'
in_repo 0 'ok, 1 functions measured'

# Brought within the targets, the entry is stale and nothing is touched.
baseline 'a.rs big 12 2'
measurements 'a.rs,big,7,2,3,9'
in_repo 1 'STALE a.rs: big: baseline entry CCN 12, nesting 2 is now within the targets'
no_line TOUCHED

# A baseline function in a modified file but outside the changed lines.
measurements 'a.rs,big,12,2,10,18'
in_repo 0 'ok'

# A deletion between two lines of a function modifies it; one between two functions does not.
new_repo
sed -i '5d' "$repo/a.rs"
measurements 'a.rs,big,12,2,3,9' 'a.rs,other,9,1,12,18'
baseline 'a.rs big 12 2' 'a.rs other 9 1'
in_repo 1 'TOUCHED a.rs::big'
no_line 'TOUCHED a.rs::other'
git -C "$repo" checkout -q a.rs
sed -i '10d' "$repo/a.rs"
measurements 'a.rs,big,12,2,3,9' 'a.rs,other,9,1,11,18'
in_repo 0 'ok'

# A renamed file whose functions are unchanged: MOVED, not TOUCHED.
new_repo
git -C "$repo" mv a.rs b.rs
baseline 'a.rs big 12 2'
measurements 'b.rs,big,12,2,3,9'
in_repo 1 'MOVED b.rs: big'
no_line TOUCHED

# --update --accept records the flat marker, and a later --update keeps it.
new_repo
sed -i '5s/.*/changed/' "$repo/a.rs"
baseline 'a.rs big 12 2'
measurements 'a.rs,big,12,2,3,9'
in_repo 1 'baseline was not updated' --update
in_repo 0 'wrote' --update --accept 'a.rs::big'
grep -qP 'a.rs\tbig\t12\t2\tflat$' "$tmp/baseline" || {
  echo "FAIL: --accept did not write the flat marker:"; cat "$tmp/baseline"; failed=1; }
in_repo 0 'ok'
measurements 'a.rs,big,12,2,3,9' 'a.rs,other,9,1,12,18'
in_repo 0 'wrote' --update --accept 'a.rs::other'
in_repo 0 'wrote' --update
grep -qP 'a.rs\tbig\t12\t2\tflat$' "$tmp/baseline" || {
  echo "FAIL: a later --update lost the flat marker:"; cat "$tmp/baseline"; failed=1; }

# A flat entry follows its function when the file moves.
new_repo
git -C "$repo" mv a.rs b.rs
baseline 'a.rs big 12 2 flat'
measurements 'b.rs,big,12,2,3,9'
in_repo 0 'wrote' --update
grep -qP 'b.rs\tbig\t12\t2\tflat$' "$tmp/baseline" || {
  echo "FAIL: the move lost the flat marker:"; cat "$tmp/baseline"; failed=1; }

# A fifth field other than flat is refused.
baseline 'a.rs big 12 2 other'
in_repo 1 'expected path, function, ccn and nesting'

# A base ref that cannot be found skips the check with one line and does not fail.
new_repo
sed -i '5s/.*/changed/' "$repo/a.rs"
baseline 'a.rs big 12 2'
measurements 'a.rs,big,12,2,3,9'
output=$(cd "$repo" && python3 "$script" "$tmp/baseline" --measurements "$tmp/measured.csv" \
  --base nosuchref 2>&1)
status=$?
if [ "$status" != 0 ] || [ "$(grep -c 'touched check skipped' <<< "$output")" != 1 ] \
  || ! grep -q 'nosuchref' <<< "$output"; then
  echo "FAIL: a missing base ref should skip the touched check with one line, got $status:"
  echo "$output"
  failed=1
fi

# A file renamed and edited inside a baseline function in one change: TOUCHED, not a quiet move.
new_repo
git -C "$repo" mv a.rs b.rs
sed -i '5s/.*/changed/' "$repo/b.rs"
baseline 'a.rs big 12 2'
measurements 'b.rs,big,12,2,3,9'
in_repo 1 'TOUCHED b.rs::big'
baseline 'a.rs big 12 2 flat'
in_repo 0 'wrote' --update
grep -qP 'b.rs\tbig\t12\t2\tflat$' "$tmp/baseline" || { echo "FAIL: flat lost"; failed=1; }
baseline 'a.rs big 12 2'
in_repo 0 'wrote' --update --accept 'b.rs::big'

# A content line that looks like a file header does not end the file's ranges.
new_repo
sed -i '5s/.*/-- x/' "$repo/a.rs"
git -C "$repo" commit -q -am dashes
git -C "$repo" branch -f base
sed -i -e '5s/.*/++ y/' -e '15s/.*/changed/' "$repo/a.rs"
baseline 'a.rs big 12 2' 'a.rs other 9 1'
measurements 'a.rs,big,12,2,3,9' 'a.rs,other,9,1,12,18'
in_repo 1 'TOUCHED a.rs::big'
if ! grep -q 'TOUCHED a.rs::other' <<< "$last_output"; then
  echo "FAIL: a content line starting with +++ hid the next hunk:"; echo "$last_output"; failed=1
fi

# The report names the entries newly marked flat and those no longer flat.
printf '# old\na.rs\tfmt\t20\t0\na.rs\tbig\t12\t2\tflat\nc.rs\tkept\t9\t1\tflat\nd.rs\tmv\t9\t1\tflat\n' > "$tmp/old"
baseline 'a.rs fmt 20 0 flat' 'a.rs big 12 2' 'c.rs kept 9 1 flat' 'e.rs mv 9 1 flat'
output=$(GITHUB_STEP_SUMMARY="$tmp/summary" python3 "$script" "$tmp/baseline" --compare-with "$tmp/old")
status=$?
for want in 'marked flat' 'a.rs. .fmt.' 'no longer flat' 'a.rs. .big.'; do
  if [ "$status" != 0 ] || ! grep -qE -- "$want" <<< "$output"; then
    echo "FAIL: the report wanted /$want/ and status 0, got $status:"; echo "$output"; failed=1
  fi
done
if grep -qE 'kept|e.rs' <<< "$(grep -E 'flat' <<< "$output")"; then
  echo "FAIL: an unchanged or moved flat entry was reported:"; echo "$output"; failed=1
fi
grep -q 'marked flat' "$tmp/summary" || { echo "FAIL: flat marks missing from the summary"; failed=1; }

# Duplicate blocks: every distinct block fails, and a block reported twice counts once.
baseline 'a.rs big 12 2' 'a.rs fmt 20 0' 'a.rs fmt 9 1'
measurements 'a.rs,big,12,2' 'a.rs,fmt,9,1' 'a.rs,fmt,20,0' 'a.rs,small,7,3'
duplicates
expect 0 'ok, 4 functions measured; baseline: .*; no duplicate code' \
  --duplicate-blocks "$tmp/duplicates.csv"

duplicates '1,a.rs,10,13' '1,b.py,40,43'
expect 1 '^complexity: DUPLICATE a.rs:10-13, b.py:40-43: the same code is written 2 times; write it once \(a helper, a fixture, a table of cases or a shared base\) and use it from each place$' \
  --duplicate-blocks "$tmp/duplicates.csv"
expect 1 '1 duplicate block\(s\); each line above says how to resolve it' \
  --duplicate-blocks "$tmp/duplicates.csv"

duplicates '1,a.rs,1,4' '1,a.rs,9,12' '1,a.rs,20,23'
expect 1 'DUPLICATE a.rs:1-4, a.rs:9-12, a.rs:20-23: the same code is written 3 times' \
  --duplicate-blocks "$tmp/duplicates.csv"

duplicates '1,a.rs,1,4' '1,b.rs,9,12' '2,a.rs,1,4' '2,b.rs,9,12'
expect 1 '1 duplicate block\(s\)' --duplicate-blocks "$tmp/duplicates.csv"
if [ "$(python3 "$script" "$tmp/baseline" --measurements "$tmp/measured.csv" \
  --duplicate-blocks "$tmp/duplicates.csv" | grep -c DUPLICATE)" != 1 ]; then
  echo "FAIL: a block reported twice was not one DUPLICATE line"; failed=1
fi

# One block whose copies come in another order is one line, not two.
duplicates '1,a.rs,1,4' '1,b.rs,9,12' '2,b.rs,9,12' '2,a.rs,1,4'
expect 1 '1 duplicate block\(s\)' --duplicate-blocks "$tmp/duplicates.csv"
if [ "$(python3 "$script" "$tmp/baseline" --measurements "$tmp/measured.csv" \
  --duplicate-blocks "$tmp/duplicates.csv" | grep -c DUPLICATE)" != 1 ]; then
  echo "FAIL: one_block_in_another_order_is_one_line"; failed=1
fi

# A block whose every copy is a module's list of its files (mod lines, attributes, blank lines)
# is not a duplicate; any other line in a copy, or a copy that cannot be read, keeps it.
printf 'mod a;\npub mod b;\n#[cfg(test)]\npub(crate) mod c;\n\nmod r#type;\n' > "$tmp/list_one.rs"
printf '//! Tests.\nmod a;\npub mod b;\n#[cfg(test)]\npub(crate) mod c;\n\nmod r#type;\n' > "$tmp/list_two.rs"
printf 'mod a;\nfn f() {}\nmod b;\n' > "$tmp/logic.rs"
duplicates "1,$tmp/list_one.rs,1,6" "1,$tmp/list_two.rs,2,7"
expect 0 'no duplicate code' --duplicate-blocks "$tmp/duplicates.csv"
duplicates "1,$tmp/list_one.rs,1,6" "1,$tmp/list_two.rs,1,7"
expect 1 "DUPLICATE $tmp/list_one.rs:1-6, $tmp/list_two.rs:1-7" --duplicate-blocks "$tmp/duplicates.csv"
duplicates "1,$tmp/list_one.rs,1,6" "1,$tmp/logic.rs,1,3"
expect 1 "DUPLICATE $tmp/list_one.rs:1-6, $tmp/logic.rs:1-3" --duplicate-blocks "$tmp/duplicates.csv"
duplicates "1,$tmp/list_one.rs,1,6" "1,$tmp/missing.rs,1,6"
expect 1 "DUPLICATE $tmp/list_one.rs:1-6, $tmp/missing.rs:1-6" --duplicate-blocks "$tmp/duplicates.csv"
printf 'mod x {\n}\n' > "$tmp/inline.rs"
printf '#[cfg(test)]\nfn f() {}\n' > "$tmp/attr_fn.rs"
printf '#[cfg(test)]\n#[allow(dead_code)]\n\n' > "$tmp/attrs.rs"
duplicates "1,$tmp/inline.rs,1,2" "1,$tmp/inline.rs,1,2"
expect 1 "DUPLICATE $tmp/inline.rs:1-2, $tmp/inline.rs:1-2" --duplicate-blocks "$tmp/duplicates.csv"
duplicates "1,$tmp/attr_fn.rs,1,2" "1,$tmp/attr_fn.rs,1,2"
expect 1 "DUPLICATE $tmp/attr_fn.rs:1-2, $tmp/attr_fn.rs:1-2" --duplicate-blocks "$tmp/duplicates.csv"
duplicates "1,$tmp/attrs.rs,1,3" "1,$tmp/attrs.rs,1,3"
expect 1 "DUPLICATE $tmp/attrs.rs:1-3, $tmp/attrs.rs:1-3" --duplicate-blocks "$tmp/duplicates.csv"

# No duplicate holds an import statement: the lines each one spans, lists of names over several
# lines included, are found in every language; a call, import(), import.meta, a key named import
# and other code are not.
# imported NAME PATH WANT: wants import_lines(PATH) to be the lines WANT.
imported() {
  local actual
  actual=$(python3 -c 'import sys; sys.path.insert(0, sys.argv[1]); import complexity
print(" ".join(map(str, sorted(complexity.import_lines(sys.argv[2])))))' "$(dirname "$script")" "$2")
  if [ "$actual" != "$3" ]; then echo "FAIL: $1: wanted import lines '$3', got '$actual'"; failed=1; fi
}
cat > "$tmp/imports.ts" <<'TS'
import type { A, B } from './a.ts';
import {
  C,
} from './c.ts';
import './side.ts';
export type { E, F } from './e.ts';
export * as G from './g.ts';
const glob = import.meta.glob('x', {
  import: 'default',
});
const later = import('./later.ts');
export { glob, later };
TS
imported TypeScript "$tmp/imports.ts" '1 2 3 4 5 6 7'
printf 'from a import (\n    b,\n    c,\n)\nimport d, e\nx = important(1)\n' > "$tmp/imports.py"
imported Python "$tmp/imports.py" '1 2 3 4 5'
printf 'use a::{\n    b, c,\n};\npub(crate) use d;\nfn f() { let used = 1; }\n' > "$tmp/imports.rs"
imported Rust "$tmp/imports.rs" '1 2 3 4'
imported 'an unread file' "$tmp/missing.ts" ''
# Every window of tokens that touches an import line gets a hash of its own; the others keep theirs.
actual=$(python3 -c 'import sys; sys.path.insert(0, sys.argv[1]); import complexity
from types import SimpleNamespace as W
nodes = [W(start_line=1, end_line=2, hash="h"), W(start_line=2, end_line=3, hash="h"),
         W(start_line=4, end_line=5, hash="h")]
complexity.unmatched_imports(nodes, {2})
print(len({n.hash for n in nodes}), nodes[2].hash)' "$(dirname "$script")")
if [ "$actual" != "3 h" ]; then
  echo "FAIL: windows over an import line: wanted three hashes and the last kept, got '$actual'"; failed=1
fi

measurements 'a.rs,big,12,2' 'a.rs,fmt,9,1' 'a.rs,fmt,20,0' 'a.rs,small,8,3'
duplicates '1,a.rs,10,13' '1,b.py,40,43'
expect 1 'FAIL a.rs: small' --duplicate-blocks "$tmp/duplicates.csv"
expect 1 'DUPLICATE a.rs:10-13' --duplicate-blocks "$tmp/duplicates.csv"

# The update and the comparison do not read the duplicates.
measurements 'a.rs,big,12,2' 'a.rs,fmt,9,1' 'a.rs,fmt,20,0'
expect 0 'wrote ' --update --duplicate-blocks "$tmp/duplicates.csv"

expect 2 'not allowed with argument' --duplicates x --duplicate-blocks y

# TypeScript is measured by the pinned lizard: a class method, an arrow function and a Lit render
# over a target fail, and a function within the targets does not.
cat > "$tmp/view.ts" <<'TS'
import { LitElement, html, type TemplateResult } from 'lit';

export class View extends LitElement {
  state = 'empty';

  pick(a: number, b: number): number {
    if (a > 1) {
      for (const x of [a, b]) {
        while (x > b) {
          if (x > 2) {
            return x;
          }
        }
      }
    }
    return 0;
  }

  override render(): TemplateResult {
    if (this.state === 'empty') return html`<p>empty</p>`;
    if (this.state === 'loading') return html`<p>loading</p>`;
    if (this.state === 'failed') return html`<p role="alert">failed</p>`;
    if (this.state === 'masked') return html`<p>masked</p>`;
    if (this.state === 'closed') return html`<p>closed</p>`;
    if (this.state === 'big') return html`<p>big</p>`;
    if (this.state === 'small') return html`<p>small</p>`;
    return html`<p>${this.state}</p>`;
  }
}

export const label = (n: number): string => {
  if (n === 1) return 'one';
  if (n === 2) return 'two';
  if (n === 3) return 'three';
  if (n === 4) return 'four';
  if (n === 5) return 'five';
  if (n === 6) return 'six';
  if (n === 7) return 'seven';
  return 'many';
};

export const plain = (n: number): number => (n > 0 ? n : 0);
TS
printf '%s\n' "$tmp/view.ts" > "$tmp/files"
baseline
lizard="$(dirname "$script")/lizard.sh"
output=$("$lizard" "$script" "$tmp/baseline" --files "$tmp/files" 2>&1)
status=$?
for want in "FAIL $tmp/view.ts: pick: CCN 5, nesting 4 is over the targets" \
  "FAIL $tmp/view.ts: render: CCN 8, nesting 1 is over the targets" \
  "FAIL $tmp/view.ts: label: CCN 8, nesting 1 is over the targets"; do
  if [ "$status" != 1 ] || ! grep -qE -- "$want" <<< "$output"; then
    echo "FAIL: TypeScript: wanted status 1 and /$want/, got $status:"; echo "$output"; failed=1
  fi
done
if grep -q 'plain' <<< "$output"; then
  echo "FAIL: TypeScript: a function within the targets was reported:"; echo "$output"; failed=1
fi

# The pinned lizard's duplicate check: two modules importing the same long list of names are not
# reported, the same function written in two files is.
for module in one two; do
  {
    echo 'import {'
    for i in $(seq 0 79); do echo "  Name$i,"; done
    echo "} from './$module-names.ts';"
    echo "export const $module = Name0.length;"
  } > "$tmp/imports_$module.ts"
  cat > "$tmp/logic_$module.ts" <<'TS'
export function total(rows: readonly { price: number; count: number }[]): number {
  let sum = 0;
  for (const row of rows) {
    if (row.count > 0 && row.price > 0) {
      sum += row.price * row.count;
    } else if (row.count < 0) {
      sum -= row.price;
    }
  }
  const rounded = Math.round(sum * 100) / 100;
  if (rounded > 1000) {
    console.log('large total', rounded, rows.length);
  }
  return rounded;
}
TS
done
printf '%s\n' "$tmp"/imports_*.ts "$tmp"/logic_*.ts > "$tmp/duplicates"
baseline
measurements
output=$("$lizard" "$script" "$tmp/baseline" --measurements "$tmp/measured.csv" --duplicates "$tmp/duplicates" 2>&1)
if ! grep -qE -- "^complexity: DUPLICATE $tmp/logic_one.ts:1-[0-9]+, $tmp/logic_two.ts:1-[0-9]+: " <<< "$output" \
  || grep -q 'imports_' <<< "$output"; then
  echo "FAIL: duplicates through lizard: wanted the function reported and the imports not, got:"; echo "$output"; failed=1
fi

if [ "$failed" = 0 ]; then echo "complexity: ok"; fi
exit "$failed"
