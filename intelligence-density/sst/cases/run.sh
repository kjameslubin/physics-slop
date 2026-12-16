#!/bin/sh
# Optional argument is a local Qwen3-0.6B snapshot directory.
set -eu
cd "$(dirname "$0")"
py="${PYTHON:-python3}"
out="${OUT:-rerun}"
if [ -e "$out" ] || [ "$#" -gt 1 ]; then
    echo "Choose a new OUT directory and supply at most one snapshot path." >&2
    exit 1
fi
mkdir -p "$out"
export VECLIB_MAXIMUM_THREADS=4 OPENBLAS_NUM_THREADS=4 OMP_NUM_THREADS=4 TOKENIZERS_PARALLELISM=false
cache=$(mktemp -d)
trap 'rm -rf "$cache"' EXIT
"$py" -B ../check_math.py
"$py" -B check.py
"$py" -B four.py >"$out/four.txt"
VECLIB_MAXIMUM_THREADS=1 "$py" -Bu limits.py "$out"
"$py" -Bu prepare.py "$cache/first" "$@"
"$py" -Bu routing.py "$cache/first" "$out" "$@"
"$py" -Bu prepare.py "$cache/second" --repeat "$@"
"$py" -Bu routing.py "$cache/second" "$out/repeat" --repeat "$@"
"$py" -Bu routing.py "$cache/first" "$out/r10" --r10 "$@"
"$py" -B summarize.py "$out"
