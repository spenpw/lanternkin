#!/bin/bash
# Build the tests once, then run each one in its own capped process, side by side. Failures are listed at the end.
cd "$(dirname "$0")/.."
OUT=$(cargo test --lib --bins --tests --no-run 2>&1) || { echo "$OUT" | grep -E "^error" -A9; exit 1; }
T=$(echo "$OUT" | grep -oP 'tests/\w+\.rs \(\K[^)]+'); L=$(echo "$OUT" | grep -oP 'unittests src/lib.rs \(\K[^)]+'); B=$(echo "$OUT" | grep -oP 'unittests src/main.rs \(\K[^)]+')
mkdir -p shots; rm -f shots/t_*.log
(timeout 110 "$L" > shots/t_lib.log 2>&1; echo "lib exit $?") &
(timeout 110 "$B" > shots/t_main.log 2>&1; echo "main exit $?") &
for t in $T; do for n in $("$t" --list 2>/dev/null | grep -oP '^\w+(?=: test)'); do (timeout 110 "$t" --exact $n --nocapture > shots/t_$n.log 2>&1; echo "$n exit $?") & done; done; wait
grep -h "panicked" -A4 shots/t_*.log | cut -c1-900
