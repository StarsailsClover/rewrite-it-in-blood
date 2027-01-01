#!/usr/bin/env bash
# Verify the "zero-rewrite 100% Blood port" actually compiles and runs something.
set -euo pipefail
cd "$(dirname "$0")"

if [ -z "${RUSTC:-}" ]; then
  RUSTC="$(command -v rustc || echo "$HOME/.cargo/bin/rustc")"
fi
export RUSTC

if [ ! -x "$RUSTC" ]; then
  echo "SKIP: rustc not found at $RUSTC (the 100% Blood compiler still needs it)"
  exit 0
fi

chmod +x ./bloodc
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

echo "== bloodc --version =="
./bloodc --version

echo
echo "== compiling examples/hello.rs with bloodc =="
./bloodc examples/hello.rs -o "$TMP/hello"

echo
echo "== running the compiled binary =="
OUT="$("$TMP/hello")"
echo "program output: $OUT"
if [ "$OUT" = "hello from Blood" ]; then
  echo "PASS: zero-rewrite port compiled and ran (thanks, rustc)"
else
  echo "FAIL: unexpected output: $OUT" >&2
  exit 1
fi

echo
echo "== count lines of Rust rewritten =="
echo "0"
