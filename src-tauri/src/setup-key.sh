# Executed in the embedded PTY. OpenSSH reads passwords directly from /dev/tty.
set -eu
umask 077
export PATH=/usr/bin:/bin
target=$1
port=$2
platform=$3
key=$HOME/.ssh/id_ed25519
probe() {
  ssh -T -x -a -o ClearAllForwardings=yes -o ConnectTimeout=10 -o StrictHostKeyChecking=yes -o BatchMode=yes -o PreferredAuthentications=publickey -p "$port" -- "$target" 'echo RemoteDeskOK' | grep -q '^RemoteDeskOK'
}
if probe 2>/dev/null; then exit 0; fi
mkdir -p "$HOME/.ssh"
if [ ! -e "$key" ] && [ ! -e "$key.pub" ] && [ ! -L "$key" ] && [ ! -L "$key.pub" ]; then
  ssh-keygen -t ed25519 -f "$key" -C RemoteDeskRDP
fi
test -f "$key" && test -f "$key.pub" || { echo "Incomplete key pair: $key"; exit 1; }
ssh-keygen -lf "$key.pub"
blob=$(awk 'NR==1 && $1=="ssh-ed25519" && $2 ~ /^[A-Za-z0-9+\/=]+$/ {print $2}' "$key.pub")
test -n "$blob"
if [ "$platform" = unix ]; then
  remote='set -eu
umask 077
mkdir -p "$HOME/.ssh"
cd "$HOME/.ssh"
test ! -L authorized_keys
touch authorized_keys
chmod 700 .
chmod 600 authorized_keys
IFS= read -r line
grep -Fqx "$line" authorized_keys || printf "\\n%s\\n" "$line" >> authorized_keys'
else
  ps='$ErrorActionPreference="Stop"
$line=[Console]::ReadLine()
if ($line -notmatch "^ssh-ed25519 [A-Za-z0-9+/=]+ RemoteDeskRDP$") {throw "Invalid key"}
$dir=Join-Path $env:USERPROFILE ".ssh"
New-Item -ItemType Directory -Force -Path $dir | Out-Null
$file=Join-Path $dir "authorized_keys"
if (!(Test-Path $file) -or !(Get-Content $file | Where-Object {$_ -eq $line})) {
 [IO.File]::AppendAllText($file,"`r`n"+$line+"`r`n",[Text.Encoding]::ASCII)
}'
  remote="powershell.exe -NoProfile -NonInteractive -EncodedCommand $(printf %s "$ps" | iconv -f UTF-8 -t UTF-16LE | base64 | tr -d '\n')"
fi
printf 'ssh-ed25519 %s RemoteDeskRDP\n' "$blob" |
  ssh -T -x -a -o ClearAllForwardings=yes -o ConnectTimeout=10 -o StrictHostKeyChecking=ask -p "$port" -- "$target" "$remote"
probe
