#!/bin/sh
set -eu
cd "$(dirname "$0")/../.."
mock=$(mktemp -d)
trap 'rm -rf "$mock"' EXIT
export PATH="$mock:$PATH"
cat >"$mock/pactl" <<'STUB'
#!/bin/sh
[ "$1" = get-default-sink ] && echo "virtual sink"
STUB
cat >"$mock/parec" <<'STUB'
#!/bin/sh
set -eu
[ "$1" = "--device=virtual sink.monitor" ]
[ "$2 $3 $4 $5" = "--raw --format=s16le --channels=2 --rate=48000" ]
printf PCM
STUB
chmod +x "$mock/pactl" "$mock/parec"
[ "$(sh -s <src-tauri/src/krdp_audio.sh)" = KRDPPCM1PCM ]
printf '#!/bin/sh\nexit 1\n' >"$mock/pactl"
status=0
sh -s <src-tauri/src/krdp_audio.sh >"$mock/data" || status=$?
[ "$status" = 42 ] && [ ! -s "$mock/data" ] || exit 1
echo 'PASS: playback monitor only, PCM format, no fallback on missing sink'
