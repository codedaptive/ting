#!/bin/bash
# Records Ting's tests with cjin, batch after batch, until cjin stops asking for more (exit 5).
export PATH=/opt/homebrew/bin:$HOME/.cargo/bin:$PATH RUSTC_WRAPPER= CARGO_NET_OFFLINE=true
export CARGO_TARGET_DIR=$HOME/devlop/ting-ccsrvlib/target-record CJIN_STATE_DIR=$HOME/devlop/ting-ccsrvlib/target-record/cjin-state
mkdir -p "$CJIN_STATE_DIR/logs"
cd "$HOME/devlop/ting-ccsrvlib" || exit 1
n=0
while true; do
  n=$((n + 1))
  start=$(date +%s)
  "$HOME/devlop/jin-cjin/target/debug/cjin" prove --record > "$CJIN_STATE_DIR/logs/batch-$n.log" 2>&1
  code=$?
  echo "$(date '+%H:%M:%S') batch $n exit $code $(( $(date +%s) - start ))s $(tail -1 "$CJIN_STATE_DIR/logs/batch-$n.log")" >> "$CJIN_STATE_DIR/logs/summary.txt"
  ran=$(tail -1 "$CJIN_STATE_DIR/logs/batch-$n.log" | grep -oE "[0-9]+ ran" | grep -oE "[0-9]+")
  [ "${ran:-0}" -eq 0 ] && break
  [ "$code" -eq 0 ] && break
  [ "$n" -ge 200 ] && break
done
echo "$(date '+%H:%M:%S') done after $n batches, last exit $code" >> "$CJIN_STATE_DIR/logs/summary.txt"
