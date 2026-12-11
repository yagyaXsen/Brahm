#!/usr/bin/env python3
"""Generate Brahm's SVG design assets (brand, tray icons, voice indicators).

    python3 design/assets/generate_assets.py

Re-running overwrites every file it owns. Geometry and colours match the design
canvas (VoiceIndicators, ConvPanel, Sidebar boards) and design/tokens/design-tokens.json.
Design tooling only, standard library only.
"""
from pathlib import Path

ROOT = Path(__file__).resolve().parent

# ---------------------------------------------------------------- geometry
# Brand mark: four asymmetric bars (Sidebar board). Voice indicator: five symmetric bars.
BRAND_BARS = [(13.5, 20, 8), (19, 15, 18), (24.5, 11, 26), (30, 17, 14)]          # x, y, h  (w=3)
VOICE_BARS = [(13, 20, 8), (18, 16, 16), (23, 12, 24), (28, 16, 16), (33, 20, 8)]  # x, y, h  (w=3)
CAPSULE_BARS = [(10, 21.5, 5), (15, 19, 10), (20, 18, 12), (25, 20, 8), (30, 18.5, 11), (35, 21, 6)]  # w=2
CHECK = "M17 24.5l4.5 4.5 9.5-10"
ALERT = "M24 17v8M24 30.5v.5"
SLASH = "M14 14l20 20"
QUESTION = "M20.5 19.5a3.6 3.6 0 1 1 5.2 3.2c-1.1.6-1.7 1.3-1.7 2.6v.4M24 30.5v.5"
CLOCK = "M24 17.5v7l4 2.5"

THEMES = {
    "dark": {
        "bg": "#0C0C0C", "dim": 0.55, "ring_idle": "#2B2B2B", "ring": "#404040", "ring_active": "#A1A1A1",
        "ink_idle": "#5A5A5A", "ink": "#E5E5E5", "ink_active": "#FAFAFA", "ink_proc": "#A1A1A1",
        "arc": "#E5E5E5", "success": "#8FD19E", "success_ring": "#3F6B4A",
        "danger": "#F08A8A", "danger_ring": "#8A4545", "warning": "#E0A84E", "muted": "#A1A1A1",
    },
    "light": {
        "bg": "#FFFFFF", "dim": 0.8, "ring_idle": "#D4D4D4", "ring": "#A3A3A3", "ring_active": "#171717",
        "ink_idle": "#A3A3A3", "ink": "#171717", "ink_active": "#171717", "ink_proc": "#525252",
        "arc": "#171717", "success": "#1E7A3C", "success_ring": "#9CCFAA",
        "danger": "#B42318", "danger_ring": "#E7A3A3", "warning": "#8A5A00", "muted": "#525252",
    },
}

ANIM_CSS = """
    .vb{transform-box:fill-box;transform-origin:center}
    .spk .vb{animation:vw 1.3s ease-in-out infinite}
    .lst .vb{animation:vw .55s ease-in-out infinite}
    .proc .vb{animation:pz 1.4s ease-in-out infinite}
    .vb:nth-child(2){animation-delay:-.35s}.vb:nth-child(3){animation-delay:-.7s}
    .vb:nth-child(4){animation-delay:-.2s}.vb:nth-child(5){animation-delay:-.9s}.vb:nth-child(6){animation-delay:-.5s}
    .arc{transform-origin:24px 24px}
    .spk .arc,.lst .arc{animation:sp 4s linear infinite}
    .proc .arc{animation:sp 1.6s linear infinite}
    @keyframes vw{0%,100%{transform:scaleY(.4)}50%{transform:scaleY(1)}}
    @keyframes pz{0%,100%{opacity:.35}50%{opacity:1}}
    @keyframes sp{to{transform:rotate(360deg)}}
    @media (prefers-reduced-motion:reduce){.vb,.arc{animation:none!important}}
"""


def bars(spec, w, rx, fill, cls=""):
    c = f' class="{cls}"' if cls else ""
    return f'<g fill="{fill}">' + "".join(
        f'<rect{c} x="{x}" y="{y}" width="{w}" height="{h}" rx="{rx}"/>' for x, y, h in spec) + "</g>"


def svg(body, w=48, h=48, vb=None, title=None, extra=""):
    vb = vb or f"0 0 {w} {h}"
    t = f"<title>{title}</title>" if title else ""
    role = ' role="img"' if title else ' aria-hidden="true"'
    return (f'<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="{vb}"{role}{extra}>'
            f"{t}{body}</svg>\n")


def write(rel, content):
    p = ROOT / rel
    p.parent.mkdir(parents=True, exist_ok=True)
    p.write_text(content)
    return rel


# ---------------------------------------------------------------- voice states
# state -> (ring, ink, glyph, arc, opacity, bars_visible, animation class)
def state_spec(t, state):
    S = {
        "idle":                    (t["ring_idle"], t["ink_idle"], None, False, 1, True, ""),
        "speaking":                (t["ring"], t["ink"], None, True, 1, True, "spk"),
        "listening":               (t["ring_active"], t["ink_active"], None, True, 1, True, "lst"),
        "transcribing":            (t["ring"], t["ink_proc"], None, True, 1, True, "proc"),
        "validating":              (t["ring"], t["ink_proc"], None, True, 1, True, "proc"),
        "saving":                  (t["ring"], t["ink_proc"], None, True, 1, True, "proc"),
        "processing":              (t["ring"], t["ink_proc"], None, True, 1, True, "proc"),
        "clarification":           (t["ring_active"], t["ink"], ("q", t["ink"]), False, 1, False, ""),
        "confirmed":               (t["success_ring"], t["success"], ("check", t["success"]), False, 1, False, ""),
        "error":                   (t["danger_ring"], t["danger"], ("alert", t["danger"]), False, 1, False, ""),
        "timeout":                 (t["ring_idle"], t["muted"], ("clock", t["muted"]), False, 1, False, ""),
        "muted":                   (t["ring_idle"], t["ink_idle"], ("slash", t["muted"]), False, t["dim"], True, ""),
        "permission-denied":       (t["danger_ring"], t["ink_idle"], ("slash", t["danger"]), False, 1, True, ""),
        "recognition-unavailable": (t["ring"], t["ink_idle"], ("slash", t["muted"]), False, 1, True, "", ),
    }
    return S[state]


GLYPHS = {
    "check": lambda c: f'<path d="{CHECK}" fill="none" stroke="{c}" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"/>',
    "alert": lambda c: f'<path d="{ALERT}" fill="none" stroke="{c}" stroke-width="2.4" stroke-linecap="round"/>',
    "slash": lambda c: f'<path d="{SLASH}" stroke="{c}" stroke-width="1.6" stroke-linecap="round"/>',
    "q":     lambda c: f'<path d="{QUESTION}" fill="none" stroke="{c}" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"/>',
    "clock": lambda c: f'<circle cx="24" cy="24" r="9" fill="none" stroke="{c}" stroke-width="1.6"/><path d="{CLOCK}" fill="none" stroke="{c}" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/>',
}

LABELS = {
    "idle": "Voice idle, microphone off", "speaking": "Brahm is speaking", "listening": "Listening, microphone on",
    "transcribing": "Transcribing", "validating": "Checking your request", "saving": "Saving",
    "processing": "Processing", "clarification": "Brahm needs clarification", "confirmed": "Saved",
    "error": "Didn't catch that", "timeout": "No answer heard", "muted": "Voice input off",
    "permission-denied": "Microphone access denied", "recognition-unavailable": "Speech recognition unavailable",
}


def pulse_ring(theme, state, animated=False):
    t = THEMES[theme]
    ring, ink, glyph, arc, op, show_bars, cls = state_spec(t, state)
    dash = ' stroke-dasharray="3 3"' if state == "recognition-unavailable" else ""
    body = f'<circle cx="24" cy="24" r="22.5" fill="{t["bg"]}" stroke="{ring}" stroke-width="1.25"{dash}/>'
    if arc:
        body += (f'<circle class="arc" cx="24" cy="24" r="22.5" fill="none" stroke="{t["arc"]}" stroke-width="1.5"'
                 f' stroke-linecap="round" stroke-dasharray="26 115"/>')
    if show_bars:
        body += bars(VOICE_BARS, 3, 1.5, ink, "vb")
    if glyph:
        body += GLYPHS[glyph[0]](glyph[1])
    style = f"<style>{ANIM_CSS}</style>" if animated else ""
    wrapped = f'<g class="{cls}" opacity="{op}">{body}</g>' if (cls or op != 1) else body
    return svg(style + wrapped, title=LABELS[state])


def capsule(theme, state, animated=False):
    t = THEMES[theme]
    ring, ink, glyph, arc, op, show_bars, cls = state_spec(t, state)
    dash = ' stroke-dasharray="3 3"' if state == "recognition-unavailable" else ""
    body = f'<rect x="1" y="14" width="46" height="20" rx="10" fill="{t["bg"]}" stroke="{ring}" stroke-width="1"{dash}/>'
    if show_bars:
        body += bars(CAPSULE_BARS, 2, 1, ink, "vb")
    if glyph:
        g = glyph[0]
        if g == "check":
            body += f'<path d="M18 24l4 4 8-8" fill="none" stroke="{glyph[1]}" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>'
        elif g == "alert":
            body += f'<path d="M24 19v6M24 29v.5" fill="none" stroke="{glyph[1]}" stroke-width="2.2" stroke-linecap="round"/>'
        elif g == "slash":
            body += f'<path d="M15 16l18 16" stroke="{glyph[1]}" stroke-width="1.5" stroke-linecap="round"/>'
        elif g == "q":
            body += f'<path d="M21.6 21.3a2.6 2.6 0 1 1 3.8 2.3c-.8.4-1.4.9-1.4 1.9M24 29v.5" fill="none" stroke="{glyph[1]}" stroke-width="1.8" stroke-linecap="round"/>'
        elif g == "clock":
            body += f'<circle cx="24" cy="24" r="6" fill="none" stroke="{glyph[1]}" stroke-width="1.4"/><path d="M24 21v3.2l2 1.3" fill="none" stroke="{glyph[1]}" stroke-width="1.4" stroke-linecap="round"/>'
    style = f"<style>{ANIM_CSS}</style>" if animated else ""
    wrapped = f'<g class="{cls}" opacity="{op}">{body}</g>' if (cls or op != 1) else body
    return svg(style + wrapped, w=48, h=24, vb="0 12 48 24", title=LABELS[state])


# ---------------------------------------------------------------- brand
def symbol(theme):
    t = {"dark": ("#0C0C0C", "#404040", "#FAFAFA"), "light": ("#FFFFFF", "#D4D4D4", "#171717")}[theme]
    body = (f'<circle cx="24" cy="24" r="22.5" fill="{t[0]}" stroke="{t[1]}" stroke-width="2"/>'
            + bars(BRAND_BARS, 3, 1.5, t[2]))
    return svg(body, title="Brahm")


def symbol_mono(color):
    body = (f'<circle cx="24" cy="24" r="22" fill="none" stroke="{color}" stroke-width="2.5"/>' + bars(BRAND_BARS, 3, 1.5, color))
    return svg(body, title="Brahm")


def wordmark(theme):
    fg = "#FAFAFA" if theme == "dark" else "#171717"
    ring = "#404040" if theme == "dark" else "#D4D4D4"
    bg = "#0C0C0C" if theme == "dark" else "#FFFFFF"
    mark = (f'<circle cx="24" cy="24" r="22.5" fill="{bg}" stroke="{ring}" stroke-width="2"/>' + bars(BRAND_BARS, 3, 1.5, fg))
    # NOTE: the word uses live Geist SemiBold text. Outline it to paths once the Geist
    # woff2/otf is bundled (see assets/brand/README.md); until then it falls back to system sans.
    text = (f'<text x="60" y="33" fill="{fg}" font-family="Geist, -apple-system, \'Segoe UI\', system-ui, sans-serif"'
            f' font-size="28" font-weight="600" letter-spacing="-0.56">Brahm</text>')
    return svg(mark + text, w=160, h=48, title="Brahm")


def app_icon():
    # 1024 canvas, macOS Big Sur+ grid: 824x824 rounded square at (100,100), radius ~185.
    body = (
        '<rect x="100" y="100" width="824" height="824" rx="185" fill="#0C0C0C"/>'
        '<rect x="100.5" y="100.5" width="823" height="823" rx="184.5" fill="none" stroke="#2B2B2B" stroke-width="1"/>'
        '<g transform="translate(512 512) scale(10.6) translate(-24 -24)">'
        '<circle cx="24" cy="24" r="22.5" fill="none" stroke="#404040" stroke-width="1"/>'
        '<circle cx="24" cy="24" r="22.5" fill="none" stroke="#E5E5E5" stroke-width="1.1" stroke-linecap="round" stroke-dasharray="26 115" transform="rotate(-60 24 24)"/>'
        + bars(BRAND_BARS, 3, 1.5, "#FAFAFA") +
        "</g>"
    )
    return svg(body, w=1024, h=1024, title="Brahm app icon (concept)")


def app_icon_windows():
    # Windows / Linux: full-bleed square with smaller radius; OS applies no mask.
    body = (
        '<rect x="16" y="16" width="224" height="224" rx="48" fill="#0C0C0C"/>'
        '<rect x="16.5" y="16.5" width="223" height="223" rx="47.5" fill="none" stroke="#2B2B2B"/>'
        '<g transform="translate(128 128) scale(3.2) translate(-24 -24)">'
        '<circle cx="24" cy="24" r="22.5" fill="none" stroke="#404040" stroke-width="1.2"/>'
        + bars(BRAND_BARS, 3, 1.5, "#FAFAFA") + "</g>"
    )
    return svg(body, w=256, h=256, title="Brahm app icon, Windows and Linux (concept)")


# ---------------------------------------------------------------- tray
def menubar_template(state):
    """macOS status item: template image, pure black + alpha, 18x18 pt (export @1x/@2x)."""
    k = "#000000"
    body = f'<circle cx="9" cy="9" r="7.6" fill="none" stroke="{k}" stroke-width="1.3"/>'
    if state == "active":
        body += '<g fill="#000000"><rect x="5.2" y="7.6" width="1.4" height="2.8" rx=".7"/><rect x="7.4" y="5.6" width="1.4" height="6.8" rx=".7"/><rect x="9.6" y="4.4" width="1.4" height="9.2" rx=".7"/><rect x="11.8" y="6.6" width="1.4" height="4.8" rx=".7"/></g>'
    elif state == "paused":
        body += '<g fill="#000000"><rect x="6.3" y="5.5" width="1.8" height="7" rx=".6"/><rect x="9.9" y="5.5" width="1.8" height="7" rx=".6"/></g>'
    elif state == "attention":
        # ring and bars are knocked out around the badge so it reads at 18 pt
        body = ('<mask id="a"><rect width="18" height="18" fill="#fff"/><circle cx="14.6" cy="3.4" r="4" fill="#000"/></mask>'
                '<g mask="url(#a)"><circle cx="9" cy="9" r="7.6" fill="none" stroke="#000000" stroke-width="1.3"/>'
                '<g fill="#000000"><rect x="5.2" y="7.6" width="1.4" height="2.8" rx=".7"/><rect x="7.4" y="5.6" width="1.4" height="6.8" rx=".7"/><rect x="9.6" y="4.4" width="1.4" height="9.2" rx=".7"/><rect x="11.8" y="6.6" width="1.4" height="4.8" rx=".7"/></g></g>'
                '<circle cx="14.6" cy="3.4" r="2.6" fill="#000000"/>')
    elif state == "listening":
        # filled disc with knocked-out bars: the only state where the mic is live
        body = ('<mask id="m"><rect width="18" height="18" fill="#fff"/><g fill="#000"><rect x="5.2" y="7.6" width="1.4" height="2.8" rx=".7"/><rect x="7.4" y="5.6" width="1.4" height="6.8" rx=".7"/><rect x="9.6" y="4.4" width="1.4" height="9.2" rx=".7"/><rect x="11.8" y="6.6" width="1.4" height="4.8" rx=".7"/></g></mask>'
                '<circle cx="9" cy="9" r="8.2" fill="#000000" mask="url(#m)"/>')
    return svg(body, w=18, h=18, title=f"Brahm menu bar icon, {state}")


def tray_windows(size, theme, state):
    ink = "#FFFFFF" if theme == "dark" else "#1A1A1A"  # dark = for a dark taskbar
    s = size / 16
    body = f'<g transform="scale({s})"><circle cx="8" cy="8" r="6.9" fill="none" stroke="{ink}" stroke-width="1.2"/>'
    if state == "paused":
        body += f'<g fill="{ink}"><rect x="5.6" y="5" width="1.6" height="6" rx=".5"/><rect x="8.8" y="5" width="1.6" height="6" rx=".5"/></g>'
    else:
        body += f'<g fill="{ink}"><rect x="4.6" y="6.8" width="1.3" height="2.4" rx=".65"/><rect x="6.6" y="5" width="1.3" height="6" rx=".65"/><rect x="8.6" y="3.9" width="1.3" height="8.2" rx=".65"/><rect x="10.6" y="5.9" width="1.3" height="4.2" rx=".65"/></g>'
    if state == "attention":
        accent = "#E0A84E" if theme == "dark" else "#8A5A00"
        body += f'<circle cx="13" cy="3" r="2.6" fill="{accent}" stroke="{"#1F1F1F" if theme == "dark" else "#F3F3F3"}" stroke-width=".8"/>'
    body += "</g>"
    return svg(body, w=size, h=size, title=f"Brahm tray icon, {state}")


def main():
    written = []
    for theme in THEMES:
        written.append(write(f"brand/brahm-symbol-{theme}.svg", symbol(theme)))
        written.append(write(f"brand/brahm-wordmark-{theme}.svg", wordmark(theme)))
    written.append(write("brand/brahm-symbol-mono-black.svg", symbol_mono("#000000")))
    written.append(write("brand/brahm-symbol-mono-white.svg", symbol_mono("#FFFFFF")))
    written.append(write("brand/app-icon-macos-concept.svg", app_icon()))
    written.append(write("brand/app-icon-windows-linux-concept.svg", app_icon_windows()))

    for st in ("active", "paused", "attention", "listening"):
        written.append(write(f"icons/menubar-template-{st}.svg", menubar_template(st)))
    for theme in ("dark", "light"):
        for st in ("active", "paused", "attention"):
            for size in (16, 32):
                written.append(write(f"icons/tray-windows-{theme}-{st}-{size}.svg", tray_windows(size, theme, st)))

    for theme in THEMES:
        written.append(write(f"voice/pulse-ring-speaking-animated-{theme}.svg", pulse_ring(theme, "speaking", True)))
        written.append(write(f"voice/pulse-ring-listening-animated-{theme}.svg", pulse_ring(theme, "listening", True)))
        written.append(write(f"voice/pulse-ring-processing-animated-{theme}.svg", pulse_ring(theme, "processing", True)))
        written.append(write(f"voice/capsule-wave-speaking-animated-{theme}.svg", capsule(theme, "speaking", True)))
        written.append(write(f"voice/capsule-wave-listening-animated-{theme}.svg", capsule(theme, "listening", True)))
        for st in LABELS:
            written.append(write(f"voice/states/{theme}/pulse-ring-{st}.svg", pulse_ring(theme, st)))
            written.append(write(f"voice/states/{theme}/capsule-wave-{st}.svg", capsule(theme, st)))
    print(f"{len(written)} files")


if __name__ == "__main__":
    main()
