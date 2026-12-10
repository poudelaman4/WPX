#!/usr/bin/env bash
# Build the WPX v1.0.0 release tarball: release binary + docs site +
# VS Code extension + reference example, with checksums.
set -euo pipefail

cd "$(dirname "$0")/.."
ROOT="$PWD"
VERSION=$(grep -m1 '^version' compiler/crates/wpx-driver/Cargo.toml | sed 's/.*"\(.*\)"/\1/')
TARGET=$(rustc -vV | sed -n 's/host: //p')
STAGE="dist-release/wpx-v${VERSION}-${TARGET}"
TARBALL="dist-release/wpx-v${VERSION}-${TARGET}.tar.gz"

echo "== wpx v${VERSION} (${TARGET}) =="
(cd compiler && cargo build --release -q -p wpx-driver --bin wpx)
python3 tools/make_docs_site.py >/dev/null

rm -rf "$STAGE"
mkdir -p "$STAGE/bin" "$STAGE/docs" "$STAGE/editors" "$STAGE/examples"
cp compiler/target/release/wpx "$STAGE/bin/wpx"
cp -r docs/site "$STAGE/docs/site"
cp -r docs/guide.md docs/performance.md docs/benchmarks.md docs/validation.md docs/security-audit.md docs/feedback.md "$STAGE/docs/"
cp -r editors/vscode "$STAGE/editors/vscode"
rm -rf "$STAGE/editors/vscode/node_modules" "$STAGE/editors/vscode/out"
cp -r examples/student-manager "$STAGE/examples/student-manager"
rm -rf "$STAGE/examples/student-manager/dist"
cp CHANGELOG.md README.md "$STAGE/"

mkdir -p dist-release
tar -czf "$TARBALL" -C dist-release "wpx-v${VERSION}-${TARGET}"
(cd dist-release && sha256sum "$(basename "$TARBALL")" > "$(basename "$TARBALL").sha256")
echo "wrote $TARBALL"
echo "contents:"
tar -tzf "$TARBALL" | head -30
