#!/bin/bash
# webcheck.sh [DIR]: every browser check, side by side, against a built web folder.
exec 9>/tmp/lanternkin-webcheck.lock; flock 9   # the ports are fixed, so only one at a time
cd "$(dirname "$0")/.."; D=${1:-shots/staging}; L=http://127.0.0.1:8399/
python3 -I web/serve.py "$D" 127.0.0.1 8399 >/dev/null 2>&1 9>&- & S=$!
sleep 1; P=()
for m in touch:4471 mouse:4472; do timeout 100 python3 .tools/update.py "$D" ${m%:*} ${m#*:} > shots/w_update_${m%:*}.txt 2>&1 & P+=($!); done
for m in touch:4461 mouse:4462; do timeout 170 python3 .tools/savefile.py $L ${m%:*} ${m#*:} > shots/w_save_${m%:*}.txt 2>&1 & P+=($!); done
timeout 100 python3 .tools/reload.py $L > shots/w_reload.txt 2>&1 & P+=($!)
timeout 100 python3 .tools/sound.py $L > shots/w_sound.txt 2>&1 & P+=($!)
wait "${P[@]}"; kill $S
grep -H "FAIL\|Error" shots/w_*.txt; tail -qn1 shots/w_*.txt
