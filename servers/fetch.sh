#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"

RUST_ANALYZER="https://github.com/rust-lang/rust-analyzer/releases/download/2026-12-21/rust-analyzer-aarch64-apple-darwin.gz"
RUST_ANALYZER_SHA="eb71f5344cb3ab3c91ebd392390388d829c82fe2629a421871cc7247534aad7d"
SORBET="https://rubygems.org/downloads/sorbet-static-0.6.13807-universal-darwin.gem"
SORBET_SHA="07f852d0b2e583a9fda3a0e1a01226783ee0a7bd39a8ff7ad39e9556ba181a14"
TYPESCRIPT="https://registry.npmjs.org/@typescript/typescript-darwin-arm64/-/typescript-darwin-arm64-7.1.2.tgz"
TYPESCRIPT_SHA="2b7fe05be9042551561fe37c9e5e9056d2dd44682593e236246a99c45698e673"

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

fail() {
  echo "$1" >&2
  exit 1
}

download() {
  local url="$1" checksum="$2" file="$work/$3"

  curl -fsSL --retry 3 -o "$file" "$url"
  echo "$checksum  $file" | shasum -a 256 -c - >/dev/null || fail "Checksum mismatch for $url"
}

download_all() {
  download "$RUST_ANALYZER" "$RUST_ANALYZER_SHA" rust-analyzer.gz &
  download "$SORBET" "$SORBET_SHA" sorbet.gem &
  download "$TYPESCRIPT" "$TYPESCRIPT_SHA" typescript.tgz &

  for job in $(jobs -p); do
    wait "$job"
  done
}

unpack_rust_analyzer() {
  gunzip -c "$work/rust-analyzer.gz" > "$work/bin/rust-analyzer"
}

unpack_sorbet() {
  mkdir "$work/sorbet"
  tar xf "$work/sorbet.gem" -C "$work/sorbet"
  tar xzf "$work/sorbet/data.tar.gz" -C "$work/sorbet"
  cp "$work/sorbet/libexec/sorbet" "$work/bin/sorbet"
}

unpack_typescript() {
  tar xzf "$work/typescript.tgz" -C "$work"
  cp -R "$work/package/lib" "$work/bin/typescript"
}

build_goresolve() {
  (cd goresolve && CGO_ENABLED=0 go build -trimpath -ldflags '-s -w' -o "$work/bin/goresolve" .)
}

[[ "$(uname -sm)" == "Darwin arm64" ]] || fail "Only Apple silicon Macs are set up so far."

mkdir "$work/bin"
download_all
unpack_rust_analyzer
unpack_sorbet
unpack_typescript
build_goresolve
chmod +x "$work/bin/"{rust-analyzer,sorbet,goresolve} "$work/bin/typescript/tsc"

rm -rf bin
mv "$work/bin" bin
du -sh bin/*
