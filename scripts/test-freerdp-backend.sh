#!/usr/bin/env bash
# Runs native tests against the patched source and the actual bundled libraries.
# Requires a completed build: npm run build:rdp-backend
set -euo pipefail
project_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
source_root="${project_root}/.build/freerdp/FreeRDP"
build_root="${source_root}/build-macos/build/freerdp"
frameworks="${project_root}/src-tauri/resources/freerdp/MacFreeRDP.app/Contents/Frameworks"
freerdp_version="$(/usr/libexec/PlistBuddy -c 'Print :CFBundleShortVersionString' "${project_root}/scripts/MacFreeRDP-Info.plist")"
test_root="$(mktemp -d)"
trap 'rm -rf "${test_root}"' EXIT
includes=(-I "${source_root}/include" -I "${build_root}/include"
          -I "${source_root}/winpr/include" -I "${build_root}/winpr/include"
          -I "${source_root}/build-macos/src/SDL/include")
for test in TestSDLInputMapping TestSDLDisplayOffsets TestSDLClipFormatSelection; do
  clang++ -std=c++17 "${includes[@]}" \
    "${source_root}/client/SDL/SDL3/test/${test}.cpp" -o "${test_root}/${test}"
  "${test_root}/${test}"
  echo "PASS: ${test}"
done
clang -std=gnu11 "${includes[@]}" "${project_root}/scripts/tests/freerdp-apple-drag.c" \
  -L "${frameworks}" -Wl,-rpath,"${frameworks}" \
  "${frameworks}/libfreerdp-client3.${freerdp_version}.dylib" \
  "${frameworks}/libfreerdp3.${freerdp_version}.dylib" \
  "${frameworks}/libwinpr3.${freerdp_version}.dylib" -o "${test_root}/TestAppleDragDownload"
"${test_root}/TestAppleDragDownload"
clang -std=gnu11 "${includes[@]}" "${project_root}/scripts/tests/freerdp-options.c" \
  -L "${frameworks}" -Wl,-rpath,"${frameworks}" \
  "${frameworks}/libfreerdp-client3.${freerdp_version}.dylib" \
  "${frameworks}/libfreerdp3.${freerdp_version}.dylib" \
  "${frameworks}/libwinpr3.${freerdp_version}.dylib" -o "${test_root}/TestOptions"
"${test_root}/TestOptions" /v:localhost /kbd:remap:41=86,remap:86=41
"${test_root}/TestOptions" /v:localhost /kbd:layout:0x00000407,remap:41=86,remap:86=41 \
  +fonts -wallpaper +themes -aero +window-drag -menu-anims +compression \
  +heartbeat +mouse-motion -grab-keyboard +decorations /timeout:15000 \
  /frame-ack:2 /compression-level:2
echo 'PASS: FreeRDP keyboard mappings, layout and advanced options'
"${test_root}/TestOptions" /v:localhost
"${test_root}/TestOptions" /v:localhost /bpp:32 /gfx
echo 'PASS: GNOME automatic and fixed 32-bit depth with GFX'
for option in /size:1920x1080 /bpp:32; do
  "${test_root}/TestOptions" /v:localhost "$option" /gfx:AVC420 +dynamic-resolution /audio-mode:none +clipboard /network:auto
done
echo 'PASS: KRDP AVC420 with automatic and fixed 32-bit depth, dynamic resolution and no playback'
