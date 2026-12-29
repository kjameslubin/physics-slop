#!/bin/sh
set -eu
cd "$(dirname "$0")"
mkdir -p build
if [ -n "${TSC:-}" ]; then compile(){ node "$TSC" "$@"; }; else compile(){ node_modules/.bin/tsc "$@"; }; fi
compile --strict --skipLibCheck --module commonjs --target ES2022 --lib ES2022,DOM --types node --typeRoots "${TYPES:-node_modules/@types}" --outDir build src/*.ts
compile --strict --skipLibCheck --module none --target ES2022 --lib ES2022,DOM --typeRoots build/empty --outFile build/browser.js ui/web.ts
cp ui/index.html ui/style.css build/
cp build/server.js build/server.cjs
node build/author.js
