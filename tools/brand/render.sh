#!/bin/sh
# tools/brand/render.sh → docs/brand. Needs headless Chrome (CHROME=…) and cwebp.
set -eu

here=$(cd "$(dirname "$0")" && pwd)
out=${OUT:-$here/../../docs/brand}
langs="en es fr pt ru zh ja ko"

if [ -z "${CHROME:-}" ]; then
  for c in "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" google-chrome chromium chromium-browser; do
    if [ -x "$c" ] || command -v "$c" >/dev/null 2>&1; then CHROME=$c; break; fi
  done
fi
[ -n "${CHROME:-}" ] || { echo "headless Chrome not found; set CHROME" >&2; exit 1; }
command -v cwebp >/dev/null || { echo "cwebp not found (brew install webp / apt install webp)" >&2; exit 1; }

mkdir -p "$out"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

shot() { # page query width height png
  "$CHROME" --headless=new --disable-gpu --hide-scrollbars --allow-file-access-from-files \
    --force-device-scale-factor=2 --default-background-color=00000000 \
    --window-size="$3,$4" --screenshot="$5" "file://$here/$1?$2" >/dev/null 2>&1
}

for l in $langs; do
  for theme in dark light; do
    suffix=$([ "$theme" = light ] && echo -light || true)
    shot banner.html "lang=$l&theme=$theme" 1280 360 "$tmp/b.png"
    cwebp -quiet -q 90 "$tmp/b.png" -o "$out/banner-$l$suffix.webp"
  done
done

shot og.html "lang=en" 1280 640 "$tmp/og@2x.png"
sips -Z 1280 "$tmp/og@2x.png" --out "$out/og.png" >/dev/null 2>&1 || cp "$tmp/og@2x.png" "$out/og.png"

cat >"$tmp/logo.html" <<EOF
<!doctype html><html><body style="margin:0;background:transparent"><img src="file://$here/logo.svg" width="256" height="256"></body></html>
EOF
"$CHROME" --headless=new --disable-gpu --hide-scrollbars --force-device-scale-factor=2 \
  --default-background-color=00000000 --window-size=256,256 --screenshot="$out/logo.png" "file://$tmp/logo.html" >/dev/null 2>&1

echo "wrote $(ls "$out" | wc -l | tr -d ' ') files to $out"
