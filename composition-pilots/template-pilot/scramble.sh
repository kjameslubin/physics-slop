#!/bin/sh
set -eu
python3 -B scramble.py prepare
mkdir -p order-control
cp scramble.bin order-control/layout.bin
(cd order-control && ../layout)
cp order-control/layout-runs.csv scramble-runs.csv
shasum -a 256 scramble-runs.csv > scramble-selected.sha256
python3 -B scramble.py score
