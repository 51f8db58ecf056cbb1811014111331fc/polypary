#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"

NEUTRAL_FOLDER="/private/tmp/polypary"
NEUTRAL_HOME="/build"
IMAGE="download/Polypary.dmg"

copy_to_neutral_folder() {
  mkdir -p "$NEUTRAL_FOLDER"
  rsync -a --delete --exclude /target --exclude /.git --exclude /download --exclude .DS_Store ./ "$NEUTRAL_FOLDER/"
}

build_app() {
  (
    cd "$NEUTRAL_FOLDER"
    export RUSTFLAGS="--remap-path-prefix=$HOME=$NEUTRAL_HOME"
    export CFLAGS="-ffile-prefix-map=$HOME=$NEUTRAL_HOME"
    rune bundle
  )
}

check_for_private_paths() {
  if grep -rqaF "$HOME" "$1"; then
    echo "The app contains paths from $HOME" >&2
    exit 1
  fi
}

make_disk_image() {
  local contents
  contents="$(mktemp -d)"
  ditto "$1" "$contents/Polypary.app"
  ln -s /Applications "$contents/Applications"
  mkdir -p "$(dirname "$IMAGE")"
  hdiutil create -quiet -ov -volname Polypary -srcfolder "$contents" -fs HFS+ -format ULMO "$IMAGE"
  rm -rf "$contents"
}

app="$NEUTRAL_FOLDER/target/bundle/Polypary.app"

copy_to_neutral_folder
build_app
check_for_private_paths "$app"
make_disk_image "$app"
ls -lh "$IMAGE"
