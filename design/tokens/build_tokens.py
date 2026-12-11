#!/usr/bin/env python3
"""Generate design-tokens.css from design-tokens.json and verify WCAG contrast.

Usage:
    python3 design/tokens/build_tokens.py          # write CSS and print the contrast report
    python3 design/tokens/build_tokens.py --check  # exit 1 if CSS is stale or any required pair fails

Design tooling only. Standard library, no dependencies.
"""
import json
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
TOKENS = json.loads((HERE / "design-tokens.json").read_text())
CSS_PATH = HERE / "design-tokens.css"

# (foreground, background, minimum ratio, note). 4.5 = WCAG AA body text,
# 3.0 = AA large text / non-text UI (focus rings, icons, control boundaries).
PAIRS = {
    "dark": [
        ("text", "bg-canvas", 4.5, "primary text"),
        ("text", "bg-floating", 4.5, "floating panel text"),
        ("text-secondary", "bg-canvas", 4.5, "secondary text"),
        ("text-secondary", "bg-floating", 4.5, ""),
        ("text-secondary", "bg-selected", 4.5, "secondary on selected row"),
        ("text-muted", "bg-canvas", 4.5, "muted text"),
        ("text-muted", "bg-sidebar", 4.5, ""),
        ("text-muted", "bg-surface", 4.5, ""),
        ("text-muted", "bg-floating", 4.5, ""),
        ("on-accent", "accent", 4.5, "primary button label"),
        ("focus-ring", "bg-canvas", 3.0, "focus indicator"),
        ("focus-ring", "bg-floating", 3.0, ""),
        ("success", "bg-floating", 4.5, "success text"),
        ("warning", "bg-canvas", 4.5, "warning text"),
        ("danger", "bg-floating", 4.5, "error text"),
        ("danger", "danger-bg", 4.5, "error text on error fill"),
        ("text", "bg-selected", 4.5, "title on selected row"),
    ],
    "light": [
        ("text", "bg-canvas", 4.5, "primary text"),
        ("text-secondary", "bg-canvas", 4.5, "secondary text"),
        ("text-secondary", "bg-selected", 4.5, "secondary on selected row"),
        ("text-muted", "bg-canvas", 4.5, "muted text"),
        ("text-muted", "bg-sidebar", 4.5, "muted on sidebar (reason for #6B6B6B)"),
        ("text-muted", "bg-surface", 4.5, ""),
        ("text-muted", "bg-hover", 4.5, "muted on hover row"),
        ("on-accent", "accent", 4.5, "primary button label"),
        ("focus-ring", "bg-canvas", 3.0, "focus indicator"),
        ("success", "bg-surface", 4.5, "success text"),
        ("warning", "warning-bg", 4.5, "warning text on warning fill"),
        ("warning", "bg-surface", 4.5, ""),
        ("danger", "bg-surface", 4.5, "error text"),
        ("danger-text-on-bg", "danger-bg", 4.5, "error text on error fill"),
        ("text", "bg-selected", 4.5, "title on selected row"),
    ],
}

# Known failures that are rules, not bugs: documented so nobody "fixes" them by accident.
KNOWN_FAILS = {
    "dark": [
        ("text-muted", "bg-selected", "Never put muted text on a selected row: use text-secondary."),
        ("text-muted", "bg-hover", "Hovered rows and menu items promote muted text to text-secondary."),
    ],
    "light": [("text-muted", "bg-selected", "Never put muted text on a selected row: use text-secondary.")],
}

# Borders are decorative separators (WCAG 1.4.11 does not apply to them). Controls whose
# boundary is the only affordance use border-strong, or increased-contrast tokens.
INFO = {
    "dark": [("border", "bg-canvas"), ("border-strong", "bg-canvas"), ("text-disabled", "bg-canvas")],
    "light": [("border", "bg-surface"), ("border-strong", "bg-surface"), ("text-disabled", "bg-surface")],
}


def lum(hex_color):
    h = hex_color.lstrip("#")
    rgb = [int(h[i:i + 2], 16) / 255 for i in (0, 2, 4)]
    lin = [c / 12.92 if c <= 0.03928 else ((c + 0.055) / 1.055) ** 2.4 for c in rgb]
    return 0.2126 * lin[0] + 0.7152 * lin[1] + 0.0722 * lin[2]


def ratio(a, b):
    la, lb = sorted((lum(a), lum(b)), reverse=True)
    return (la + 0.05) / (lb + 0.05)


def css_block(selector, mapping, prefix="--color-"):
    lines = [f"{selector} {{"]
    lines += [f"  {prefix}{k}: {v};" for k, v in mapping.items()]
    lines.append("}")
    return "\n".join(lines)


def build_css():
    t = TOKENS
    root = {}
    for k, v in t["font"].items():
        root[f"--font-{k}"] = v
    for name, spec in t["type"].items():
        root[f"--type-{name}-size"] = spec["size"]
        root[f"--type-{name}-line"] = spec["line"]
        root[f"--type-{name}-weight"] = spec["weight"]
        root[f"--type-{name}-tracking"] = spec["tracking"]
    for k, v in t["space"].items():
        root[f"--space-{k}"] = v
    for k, v in t["size"].items():
        root[f"--size-{k}"] = v
    for k, v in t["radius"].items():
        root[f"--radius-{k}"] = v
    for k, v in t["focus"].items():
        root[f"--focus-{k}"] = v
    for k, v in t["motion"].items():
        root[f"--motion-{k}"] = v
    root["--motion-reduced"] = 0
    for k, v in t["z"].items():
        root[f"--z-{k}"] = v

    out = [
        "/*",
        " * Brahm design tokens. GENERATED from design-tokens.json by build_tokens.py: do not edit by hand.",
        " * Design handoff: not yet consumed by application code.",
        " *",
        " * Theme: dark is the default. Set data-theme=\"light\" | \"dark\" on <html> to force one;",
        " * without the attribute the system preference decides.",
        " */",
        "",
        ":root {",
    ]
    out += [f"  {k}: {v};" for k, v in root.items()]
    out.append("}")
    out.append("")

    def theme_vars(name):
        m = dict(t["color"][name])
        m.update({f"shadow-{k}": v for k, v in t["shadow"][name].items()})
        return m

    def emit(selector, name):
        lines = [f"{selector} {{", f"  color-scheme: {name};"]
        for k, v in theme_vars(name).items():
            prefix = "--" if k.startswith("shadow-") else "--color-"
            lines.append(f"  {prefix}{k}: {v};")
        lines.append("}")
        return "\n".join(lines)

    out.append(emit(":root,\n:root[data-theme=\"dark\"]", "dark"))
    out.append("")
    out.append("@media (prefers-color-scheme: light) {")
    out.append("  " + emit(":root:not([data-theme])", "light").replace("\n", "\n  "))
    out.append("}")
    out.append("")
    out.append(emit(":root[data-theme=\"light\"]", "light"))
    out.append("")
    ic = t["color"]["increased-contrast"]
    out.append("@media (prefers-contrast: more) {")
    out.append("  " + css_block(":root,\n  :root[data-theme=\"dark\"]", ic["dark"]).replace("\n", "\n  "))
    out.append("  " + css_block(":root[data-theme=\"light\"]", ic["light"]).replace("\n", "\n  "))
    out.append("}")
    out.append("@media (prefers-contrast: more) and (prefers-color-scheme: light) {")
    out.append("  " + css_block(":root:not([data-theme])", ic["light"]).replace("\n", "\n  "))
    out.append("}")
    out.append("")
    out.append("@media (prefers-reduced-motion: reduce) {")
    out.append("  /* Reduced motion removes movement, keeps short opacity fades (MOTION-SPEC.md). */")
    out.append("  :root {")
    out.append("    --motion-reduced: 1;")
    for k in ("duration-menu", "duration-dialog", "duration-panel-in", "duration-panel-out", "duration-toast"):
        out.append(f"    --motion-{k}: 120ms;")
    out.append("    --motion-panel-rise: 0px;")
    out.append("    --motion-press-scale: 1;")
    out.append("  }")
    out.append("}")
    out.append("")
    return "\n".join(out)


def contrast_report():
    failures = []
    lines = ["| Theme | Foreground | Background | Ratio | Needs | Result | Note |", "|---|---|---|---|---|---|---|"]
    for theme, pairs in PAIRS.items():
        c = TOKENS["color"][theme]
        for fg, bg, need, note in pairs:
            r = ratio(c[fg], c[bg])
            ok = r >= need
            if not ok:
                failures.append(f"{theme}: {fg} on {bg} = {r:.2f} < {need}")
            lines.append(f"| {theme} | {fg} `{c[fg]}` | {bg} `{c[bg]}` | {r:.2f} | {need} | {'pass' if ok else 'FAIL'} | {note} |")
    lines.append("")
    lines.append("Known failures (enforced as usage rules):")
    lines.append("")
    for theme, items in KNOWN_FAILS.items():
        c = TOKENS["color"][theme]
        for fg, bg, rule in items:
            lines.append(f"- {theme}: {fg} `{c[fg]}` on {bg} `{c[bg]}` = {ratio(c[fg], c[bg]):.2f}. {rule}")
    lines.append("")
    lines.append("Informational (decorative or disabled, exempt from WCAG minimums):")
    lines.append("")
    for theme, items in INFO.items():
        c = TOKENS["color"][theme]
        for fg, bg in items:
            lines.append(f"- {theme}: {fg} `{c[fg]}` on {bg} `{c[bg]}` = {ratio(c[fg], c[bg]):.2f}")
    return "\n".join(lines), failures


def main():
    css = build_css()
    report, failures = contrast_report()
    if "--check" in sys.argv:
        stale = not CSS_PATH.exists() or CSS_PATH.read_text() != css
        if stale:
            print("design-tokens.css is out of date: run build_tokens.py")
        for f in failures:
            print("FAIL", f)
        sys.exit(1 if stale or failures else 0)
    CSS_PATH.write_text(css)
    print(report)
    if failures:
        print("\n".join("FAIL " + f for f in failures))
        sys.exit(1)


if __name__ == "__main__":
    main()
