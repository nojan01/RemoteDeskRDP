# Run as the desktop user, never restart an active PipeWire session.
set -eu
[ "$(uname -s)" = Linux ] || exit 41
export XDG_RUNTIME_DIR="${XDG_RUNTIME_DIR:-/run/user/$(id -u)}"
for tool in pw-cli timeout; do command -v "$tool" >/dev/null || exit 41; done
nodes() { timeout 3 pw-cli ls Node 2>/dev/null; }
has_sink() { printf '%s\n' "$1" | grep -Eq 'media[.]class[[:space:]]*=[[:space:]]*"Audio/Sink"'; }
tries=0
until list=$(nodes); do
  tries=$((tries+1))
  [ "$tries" -lt 6 ] || exit 42
  sleep 1
done
if [ "$1" = persist ]; then
  dir="${XDG_CONFIG_HOME:-$HOME/.config}/pipewire/pipewire.conf.d"
  file="$dir/90-remotedesk-fallback.conf"
  config='context.modules = [ { name = libpipewire-module-fallback-sink args = { sink.name = RemoteDeskFallback } flags = [ ifexists nofail ] } ]'
  umask 077
  mkdir -p "$dir" || exit 43
  if [ -e "$file" ] || [ -L "$file" ]; then
    [ -f "$file" ] && [ ! -L "$file" ] && [ "$(cat "$file")" = "$config" ] || exit 43
  else
    (set -C; printf '%s\n' "$config" > "$file") || exit 43
  fi
  exit 0
fi
if ! has_sink "$list"; then
  if command -v flock >/dev/null; then
    exec 9>> "$XDG_RUNTIME_DIR/remotedesk-audio.lock"
    flock -w 5 9 || exit 44
  fi
  sleep 1
  list=$(nodes) || exit 42
  if ! has_sink "$list"; then
    timeout 4 pw-cli create-node adapter '{ factory.name=support.null-audio-sink node.name=RemoteDeskStereo node.description=RemoteDeskStereo media.class=Audio/Sink object.linger=true audio.position=[ FL FR ] }' || exit 44
    sleep 1
    list=$(nodes) || exit 42
    has_sink "$list" || exit 44
  fi
fi
if [ "$1" = test ]; then
  if command -v python3 >/dev/null; then
    python3 -c 'import math,struct,sys
for i in range(120000):
    v=int(2900*min(1,i/480,(119999-i)/480)*math.sin(2*math.pi*550*i/48000))
    sys.stdout.buffer.write(struct.pack("<hh",v,v))' |
      timeout 7 pw-play --raw --rate=48000 --channels=2 --format=s16 - || exit 45
  else
    timeout 5 pw-play --volume=0.25 /usr/share/sounds/freedesktop/stereo/message.oga || exit 45
  fi
fi
