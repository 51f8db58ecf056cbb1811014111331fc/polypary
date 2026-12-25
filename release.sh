#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"

NEUTRAL_FOLDER="/private/tmp/polypary"
NEUTRAL_HOME="/build"
IMAGE="download/Polypary.dmg"
IMAGE_LOOK="assets/disk-image"
UPDATE_FOLDER="target/update"
UPDATE_KEY="$HOME/.config/polypary/update-key"
VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml)"
RUNE_REV="$(sed -n 's/^rune = .*rev = "\([0-9a-f]*\)".*/\1/p' Cargo.toml)"
RELEASE_URL="https://github.com/sandcurl/polypary/releases/download/v$VERSION"

check_for_update_key() {
  if [ ! -f "$UPDATE_KEY" ]; then
    echo "The update key is missing: $UPDATE_KEY" >&2
    echo "Restore it from your backup. Installed apps refuse updates signed with a new key." >&2
    exit 1
  fi
}

install_signer() {
  cargo install --quiet --locked --git https://github.com/anomalyco/rune --rev "$RUNE_REV" \
    rune-update --features manifest-sign
}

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
  mkdir "$contents/.background"
  cp "$IMAGE_LOOK/background.tiff" "$contents/.background/"
  cp "$IMAGE_LOOK/DS_Store" "$contents/.DS_Store"
  mkdir -p "$(dirname "$IMAGE")"
  hdiutil create -quiet -ov -volname Polypary -srcfolder "$contents" -fs HFS+ -format ULMO "$IMAGE"
  rm -rf "$contents"
}

make_update() {
  local bundle="$1"
  rm -rf "$UPDATE_FOLDER"
  mkdir -p "$UPDATE_FOLDER"
  cp "$bundle/polypary-macos-aarch64.app.zip" "$UPDATE_FOLDER/"
  rune-update-sign manifest \
    --app polypary --artifact desktop --channel stable \
    --sequence "$(git rev-list --count HEAD)" \
    --from-bundle "$bundle/polypary.bundle.json@$RELEASE_URL" \
    --target "macos-arm64-dmg=$IMAGE@$RELEASE_URL/Polypary.dmg" \
    --key-file "$UPDATE_KEY" \
    --out "$UPDATE_FOLDER/latest.json"
}

bundle="$NEUTRAL_FOLDER/target/bundle"
app="$bundle/Polypary.app"

check_for_update_key
install_signer
copy_to_neutral_folder
build_app
check_for_private_paths "$app"
make_disk_image "$app"
make_update "$bundle"
ls -lh "$IMAGE" "$UPDATE_FOLDER"/*
echo "Put all three files on the release, or installed apps won't find the update:"
echo "gh release create v$VERSION $IMAGE $UPDATE_FOLDER/*"
