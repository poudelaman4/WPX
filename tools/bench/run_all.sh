#!/usr/bin/env bash
# Build the bench WPX app and run all benchmarks. Requires: php, cargo.
set -euo pipefail

cd "$(dirname "$0")"
ROOT="$(cd ../.. && pwd)"

echo "== building bench app =="
"$ROOT/compiler/target/debug/wpx" build --project "$ROOT/tools/bench/app" 2>/dev/null \
  || (cd "$ROOT/compiler" && cargo build -q -p wpx-driver && "$ROOT/compiler/target/debug/wpx" build --project "$ROOT/tools/bench/app")

php -v | head -1
for b in bench_decimal.php bench_query.php bench_validate.php; do
  echo
  echo "== $b =="
  php "$b"
done
