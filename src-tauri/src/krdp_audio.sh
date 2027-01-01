set -eu
export XDG_RUNTIME_DIR="/run/user/$(id -u)"
command -v parec >/dev/null || exit 41
sink=$(pactl get-default-sink) || exit 42
[ -n "$sink" ] || exit 42
# Never fall back to the default input (which may be a microphone).
printf 'KRDPPCM1'
exec parec --device="$sink.monitor" --raw --format=s16le --channels=2 --rate=48000 --latency-msec=40
