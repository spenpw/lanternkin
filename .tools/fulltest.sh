#!/bin/bash
# fulltest.sh: formatting, the whole test suite and every browser check, side by side. Says only what went wrong.
cd "$(dirname "$0")/.."; mkdir -p shots
(cargo fmt --all --check >/dev/null && echo "fmt ok" || echo "fmt FAILED") &
(.tools/ptest.sh > shots/ptest.txt 2>&1; echo "suite: $(grep -c 'exit 0' shots/ptest.txt) good"; grep -v "exit 0" shots/ptest.txt | cut -c1-300 | head -20) &
(nice ./build-web.sh shots/staging > shots/build-web.txt 2>&1 || echo "web build FAILED"; .tools/webcheck.sh) &
wait; echo "all done"
