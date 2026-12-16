#!/bin/sh
# Offline. A fresh output directory keeps the included reference results intact.
set -eu
cd "$(dirname "$0")"
py="${PYTHON:-python3}"
out="${OUT:-rerun}"
if [ -e "$out" ]; then
    echo "Choose a new OUT directory to keep previous runs intact." >&2
    exit 1
fi
export VECLIB_MAXIMUM_THREADS=4 OPENBLAS_NUM_THREADS=4 OMP_NUM_THREADS=4 TOKENIZERS_PARALLELISM=false
cache=$(mktemp -d)
trap 'rm -rf "$cache"' EXIT
"$py" -Bu qwen.py "$cache" "$@"
"$py" -Bu check_math.py --cache "$cache" "$@"
"$py" -Bu experiment.py "$cache" --out "$out" "$@"
"$py" -Bu followup.py "$cache" --out "$out" "$@"
"$py" -Bu punctuation.py "$cache" --out "$out" "$@"
"$py" -Bu diagnose.py "$cache" --out "$out" "$@"
"$py" -B summarize.py "$out"
