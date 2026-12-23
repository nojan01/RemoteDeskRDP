#!/bin/bash
# Run after scripts/notarize.sh. The updater intentionally contains only the manager.
set -euo pipefail
cd "$(dirname "$0")/.."
bundle="$PWD/src-tauri/target/release/bundle"
version=$(node -p 'require("./package.json").version')
app="$bundle/macos/RemoteDeskRDP.app"
cache="$PWD/.build/rustdesk"
out="$bundle/installer"
mkdir -p "$cache" "$out"
tmp=$(mktemp -d)
mounted=0
cleanup() {
  if [[ $mounted == 1 ]]; then hdiutil detach "$tmp/disk" || return 1; fi
  rm -rf "$tmp"
}
trap cleanup EXIT
test "$(/usr/libexec/PlistBuddy -c 'Print :CFBundleShortVersionString' "$app/Contents/Info.plist")" = "$version"
codesign --verify --deep --strict "$app"
xcrun stapler validate "$app"
if [[ ! -f "$cache/rustdesk.dmg" ]]; then
  curl -fLSs --retry 2 https://github.com/rustdesk/rustdesk/releases/download/1.5.5/rustdesk-1.5.5-aarch64.dmg -o "$tmp/client.dmg"
  mv "$tmp/client.dmg" "$cache/rustdesk.dmg"
fi
echo "9ba7e31579d205f8e45aa2701f476f0bd42800f816a98167adec51202c98eb0a  $cache/rustdesk.dmg" | shasum -a 256 -c -
hdiutil attach -quiet -readonly -nobrowse -mountpoint "$tmp/disk" "$cache/rustdesk.dmg"
mounted=1
client="$tmp/disk/RustDesk.app"
codesign --verify --deep --strict "$client"
spctl -a -t exec "$client"
if [[ ! -d "$cache/source" ]]; then
  git clone --depth 1 --branch 1.5.5 --recurse-submodules --shallow-submodules https://github.com/rustdesk/rustdesk.git "$cache/source"
fi
test "$(git -C "$cache/source" rev-parse HEAD)" = c8fcee54fa301850cbe22190e0c2dc38ba4f67bf
test "$(git -C "$cache/source/libs/hbb_common" rev-parse HEAD)" = 4aa4ed26519b15ede45ca3fa5b955c687b4cd3ae
cmp "$cache/source/LICENCE" src-tauri/resources/licenses/RustDesk-AGPL.txt
mkdir "$tmp/rustdesk-1.5.5" "$tmp/resources"
git -C "$cache/source" archive HEAD | tar -xf - -C "$tmp/rustdesk-1.5.5"
git -C "$cache/source/libs/hbb_common" archive HEAD | tar -xf - -C "$tmp/rustdesk-1.5.5/libs/hbb_common"
COPYFILE_DISABLE=1 tar -czf "$out/rustdesk-1.5.5-source.tar.gz" -C "$tmp" rustdesk-1.5.5
for lang in en de; do
  dir="$tmp/resources/$lang.lproj"
  ditto "scripts/installer/$lang.lproj" "$dir"
  plutil -lint "$dir/Localizable.strings"
  if [[ $lang == de ]]; then
    echo "RemoteDeskRDP steht unter der MIT-Lizenz. Für die optionale Anwendung RustDesk gilt die AGPL-3.0."
  else
    echo "RemoteDeskRDP is licensed under MIT. The optional RustDesk application is licensed under AGPL-3.0."
  fi > "$dir/licenses.txt"
  printf '\nhttps://github.com/nojan01/RemoteDeskRDP/releases/download/v%s/rustdesk-1.5.5-source.tar.gz\n\n' "$version" >> "$dir/licenses.txt"
  cat LICENSE "$cache/source/LICENCE" >> "$dir/licenses.txt"
done
component() {
  local key=$1 source=$2 ver=$3 identifier=$4
  mkdir "$tmp/$key"
  ditto "$source" "$tmp/$key/$(basename "$source")"
  pkgbuild --analyze --root "$tmp/$key" "$tmp/$key.plist"
  plutil -replace 0.BundleIsRelocatable -bool NO "$tmp/$key.plist"
  pkgbuild --root "$tmp/$key" --component-plist "$tmp/$key.plist" --install-location /Applications \
    --identifier "$identifier" --version "$ver" "$tmp/$key.pkg"
}
component manager "$app" "$version" com.nojan.remotedesk.pkg
component rustdesk "$client" 1.5.5 com.nojan.remotedesk.rustdesk.pkg
productbuild --distribution scripts/installer/Distribution.xml --resources "$tmp/resources" --package-path "$tmp" \
  --sign "Developer ID Installer: Norbert Jander (TXF2V79Z6N)" --timestamp "$out/RemoteDeskRDP_${version}_aarch64.pkg"

# Separate signed payload for the optional installation offered by the updater.
productbuild --package "$tmp/rustdesk.pkg" \
  --sign "Developer ID Installer: Norbert Jander (TXF2V79Z6N)" --timestamp "$out/RustDesk-1.5.5-aarch64.pkg"
