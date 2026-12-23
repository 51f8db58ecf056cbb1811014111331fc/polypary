#!/usr/bin/env bash
set -euo pipefail

APP="shop"
RELEASES="/tmp/$APP/releases"

log() {
  printf '%s  %s\n' "$(timestamp)" "$*"
}

rollback() {
  log "rolling back"
  link_release "$(previous_release)"
}

previous_release() {
  ls "$RELEASES" | tail -n 2 | head -n 1
}

cleanup() {
  rm -rf "/tmp/$APP/build"
}

link_release() {
  ln -sfn "$RELEASES/$1" "/tmp/$APP/current"
}

build() {
  mkdir -p "$RELEASES/$1"
  for target in web worker; do
    compile "$target" "$1"
  done
}

compile() {
  log "compiling $1"
  touch "$RELEASES/$2/$1"
}

main() {
  local version
  version="$(timestamp)"
  build "$version"
  link_release "$version"
  healthy || rollback
}

healthy() {
  [[ -e "/tmp/$APP/current/web" ]]
}

timestamp() {
  date +%s
}

trap cleanup EXIT
main "$@"
