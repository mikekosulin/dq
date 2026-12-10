#!/bin/sh
# tools/screenshots/tui.sh → docs/screenshots/tui.webp. Needs tmux, headless Chrome (CHROME=…), cwebp,
# a release build of dq and installed docsets (DQ_DATA). QUERY sets the search.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
root=$here/../..
out=${OUT:-$root/docs/screenshots}
query=${QUERY:-ruby mutex}
dq=${DQ:-$root/target/release/dq}
CHROME=${CHROME:-"/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"}
mkdir -p "$out"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"; tmux kill-session -t dqshot 2>/dev/null || true' EXIT

tmux new-session -d -s dqshot -x 132 -y 34 "TERM=xterm-256color COLORTERM=truecolor $dq"
sleep 1
tmux send-keys -t dqshot "$query"
sleep 1.5
tmux capture-pane -t dqshot -e -p > "$tmp/screen.ansi"
python3 -I "$here/ansi2html.py" < "$tmp/screen.ansi" > "$tmp/screen.html"
"$CHROME" --headless=new --disable-gpu --hide-scrollbars --force-device-scale-factor=2 \
  --window-size=1172,664 --screenshot="$tmp/screen.png" "file://$tmp/screen.html" >/dev/null 2>&1
cwebp -quiet -q 90 "$tmp/screen.png" -o "$out/tui.webp"
echo "wrote $out/tui.webp"
