import html
import re
import sys

BASE = ["#0b0d12", "#ff5d6c", "#4fe3c1", "#ffd23f", "#6cb6ff", "#c792ea", "#5fd7d7", "#c4c9d8",
        "#4a5062", "#ff7b86", "#7af0d4", "#ffe07a", "#8fd8ff", "#d7a8ff", "#8be9e9", "#eceef5"]


def xterm(n):
    if n < 16:
        return BASE[n]
    if n < 232:
        n -= 16
        steps = [0, 95, 135, 175, 215, 255]
        return "#%02x%02x%02x" % (steps[n // 36], steps[(n // 6) % 6], steps[n % 6])
    v = 8 + (n - 232) * 10
    return "#%02x%02x%02x" % (v, v, v)


FG, BG = "#c4c9d8", "#0b0d12"


def convert(text):
    fg, bg, bold, dim, rev, ital, under = None, None, False, False, False, False, False
    out = []
    for part in re.split(r"(\x1b\[[0-9;]*m)", text):
        if part.startswith("\x1b["):
            codes = [int(c) if c else 0 for c in part[2:-1].split(";")]
            i = 0
            while i < len(codes):
                c = codes[i]
                if c == 0:
                    fg, bg, bold, dim, rev, ital, under = None, None, False, False, False, False, False
                elif c == 1:
                    bold = True
                elif c == 2:
                    dim = True
                elif c == 3:
                    ital = True
                elif c == 4:
                    under = True
                elif c == 7:
                    rev = True
                elif c == 22:
                    bold, dim = False, False
                elif c == 23:
                    ital = False
                elif c == 24:
                    under = False
                elif c == 27:
                    rev = False
                elif 30 <= c <= 37:
                    fg = BASE[c - 30]
                elif 90 <= c <= 97:
                    fg = BASE[c - 90 + 8]
                elif c == 39:
                    fg = None
                elif 40 <= c <= 47:
                    bg = BASE[c - 40]
                elif 100 <= c <= 107:
                    bg = BASE[c - 100 + 8]
                elif c == 49:
                    bg = None
                elif c in (38, 48) and i + 1 < len(codes):
                    if codes[i + 1] == 5:
                        col = xterm(codes[i + 2])
                        i += 2
                    else:
                        col = "#%02x%02x%02x" % tuple(codes[i + 2:i + 5])
                        i += 4
                    if c == 38:
                        fg = col
                    else:
                        bg = col
                i += 1
            continue
        if not part:
            continue
        f, b = fg or FG, bg or BG
        if rev:
            f, b = b, f
        style = ["color:" + f]
        if b != BG:
            style.append("background:" + b)
        if bold:
            style.append("font-weight:700")
        if dim and not rev:
            style.append("opacity:.55")
        if ital:
            style.append("font-style:italic")
        if under:
            style.append("text-decoration:underline")
        out.append('<span style="%s">%s</span>' % (";".join(style), html.escape(part)))
    return "".join(out)


body = convert(sys.stdin.read())
print("""<!doctype html><html><head><meta charset="utf-8"><style>
html,body{margin:0;background:#0b0d12}
pre{margin:0;padding:18px 22px;color:#c4c9d8;font:14px/1.3 "SF Mono","JetBrains Mono",Menlo,monospace}
</style></head><body><pre>%s</pre></body></html>""" % body)
