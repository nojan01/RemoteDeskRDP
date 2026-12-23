#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
version=$(node -p 'require("./package.json").version')
pkg="$PWD/src-tauri/target/release/bundle/installer/RemoteDeskRDP_${version}_aarch64.pkg"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
pkgutil --check-signature "$pkg"
installer -showChoiceChangesXML -pkg "$pkg" -target / > "$tmp/default.plist"
python3 - "$tmp" <<'PY'
import pathlib, plistlib, sys
d = pathlib.Path(sys.argv[1])
choices = plistlib.loads((d/'default.plist').read_bytes())
def value(key, attr):
    return next(c['attributeSetting'] for c in choices if c['choiceIdentifier']==key and c['choiceAttribute']==attr)
assert value('manager','selected') and not value('manager','enabled')
assert not value('rustdesk','selected')
assert bool(value('rustdesk','enabled')) == (not pathlib.Path('/Applications/RustDesk.app').exists())
(d/'select.plist').write_bytes(plistlib.dumps([dict(choiceIdentifier='rustdesk',choiceAttribute='selected',attributeSetting=1)]))
PY
if [[ ! -e /Applications/RustDesk.app ]]; then
  installer -showChoicesAfterApplyingChangesXML "$tmp/select.plist" -pkg "$pkg" -target / > "$tmp/optional.plist"
  python3 - "$tmp/optional.plist" <<'PY'
import plistlib, sys
with open(sys.argv[1],'rb') as f:
    selected = {c['choiceIdentifier'] for c in plistlib.load(f) if c['choiceAttribute']=='selected' and c['attributeSetting']}
assert {'manager','rustdesk'} <= selected, selected
PY
fi
pkgutil --expand-full "$pkg" "$tmp/expanded"
for app in RemoteDeskRDP RustDesk; do
  path=$(find "$tmp/expanded" -name "$app.app" -type d)
  codesign --verify --deep --strict "$path"
  spctl -a -vv -t exec "$path"
done
test -z "$(find "$tmp/expanded" -path '*/RemoteDeskRDP.app/*/RustDesk.app')"
echo "Installer choices and signed apps verified"
for lang in de en; do
  dir="$tmp/expanded/Resources/$lang.lproj"
  grep -q "lang=\"$lang\"" "$dir/welcome.html"
  plutil -lint "$dir/Localizable.strings"
  grep -q 'GNU AFFERO GENERAL PUBLIC LICENSE' "$dir/licenses.txt"
done
companion="$(dirname "$pkg")/RustDesk-1.5.5-aarch64.pkg"
pkgutil --check-signature "$companion" | grep -F 'Developer ID Installer: Norbert Jander (TXF2V79Z6N)'
pkgutil --expand-full "$companion" "$tmp/optional"
test -z "$(find "$tmp/optional" -name RemoteDeskRDP.app)"
client=$(find "$tmp/optional" -type d -name RustDesk.app)
codesign --verify --deep --strict "$client"
spctl -a -vv -t exec "$client"
test "$(plutil -extract CFBundleShortVersionString raw -o - "$client/Contents/Info.plist")" = 1.5.5
