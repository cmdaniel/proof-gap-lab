#!/usr/bin/env bash
# Runs the whole Rattle edition of the lab, inside the toolchain image:
#
#   1. generate    the DSL -> AnTT theorems and Rattle code, into generated/
#   2. check       each theorem with `antt check` (proof tier), and each
#                  contract with `bazel build`, which runs Rattle and, through
#                  it, AnTT (compiled-proof tier)
#   3. experiment  unit, property and conformance tiers in-process, plus the
#                  verdicts from step 2 -> RESULTS.md and results.json
set -euo pipefail
cd "$(dirname "$0")"
RATTLE=${RATTLE:-/opt/rattle/rattle}
ANTT=${ANTT:-/opt/rattle/antt}
antt=$RATTLE/build/cargo/release/antt

rm -rf generated
bazel run //generate -- "$PWD/generated" "$ANTT" "$RATTLE"

: > generated/verdicts.tsv
mkdir -p generated/logs
while IFS=$'\t' read -r tier ident promise target; do
  log="logs/$tier-$ident-$promise.log"
  start=$(date +%s%N)
  status=0
  if [ "$tier" = proof ]; then
    # A fresh check each time: --no-cache trusts no earlier run.
    (cd "generated/$target" && "$antt" check --no-cache src) > "generated/$log" 2>&1 || status=$?
  else
    bazel build "$target" > "generated/$log" 2>&1 || status=$?
  fi
  seconds=$(awk -v ns=$(( $(date +%s%N) - start )) 'BEGIN { printf "%.2f", ns / 1e9 }')
  printf '%s\t%s\t%s\t%s\t%s\t%s\n' "$tier" "$ident" "$promise" "$status" "$seconds" "$log" \
    | tee -a generated/verdicts.tsv
done < generated/checks.tsv

rattle_version="Rattle $(git -C "$RATTLE/.." rev-parse --short=12 HEAD 2>/dev/null || echo unknown)"
antt_version="AnTT (same commit)"
machine="$(uname -s) $(uname -m) in Docker${HOST_NOTE:+ ($HOST_NOTE)}, $(nproc) CPUs"
bazel run //experiment -- "$PWD/generated/verdicts.tsv" "$PWD" "$rattle_version" "$antt_version" "$machine"
