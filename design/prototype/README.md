# Design prototype

> **DESIGN PROTOTYPE, not application code.** These boards show intended layouts, states and copy. Microphone levels, recognition, timings and data are simulated. Don't ship, import or adapt this code as production UI; build the real components from the specs in `design/`.

`canvas/` is a complete export of the Brahm design canvas: 23 boards (`*.dc.html`) and `canvas.json` (board positions, sizes, titles and canvas notes).

## View it

```bash
python3 -m http.server 8765 --directory design/prototype/canvas
```

- http://127.0.0.1:8765/ shows every board at 50%, 75% or 100% scale.
- `http://127.0.0.1:8765/Main.dc.html` (or any board file) shows a single board. Resize the window to test the fluid page boards.
- *Command palette* is interactive: type to filter, ↑/↓ to move, ↵ to run, Esc to clear.

## How the files work

Each board is HTML with a small template layer:
- `<x-dc>` holds the markup.
- `{{ path }}` holes read from `renderVals()` in the board's `<script data-dc-script>`.
- `<sc-for>` and `<sc-if>` repeat and condition.
- `<dc-import name="Sidebar" …>` mounts another board as a component (Sidebar, ConvPanel).

`support.js` is a dependency-free re-implementation of that format, written for this export, because the canvas tool's own runtime isn't distributable. It is faithful enough to render every board, and it was used for all screenshots in `../references/screenshots/`. The original canvas lives in the designer's private Claude artifact; this folder doesn't depend on it.

The browser may log harmless console errors such as `attribute d: Expected moveto path command, "{{ i.icon }}"`. The browser parses the raw template once before `support.js` renders the real values.

## Mapping to production

| Prototype | Production |
|---|---|
| Inline styles with hex values | `var(--color-*)` and the other tokens from `design/tokens/design-tokens.css` |
| `Sidebar.dc.html` props `active`, `dark`, `platform` | `<Sidebar active collapsed platform />`, with the theme from CSS |
| `ConvPanel.dc.html` prop `panel` | `<FloatingReminder>` driven by `voice_state` and `occurrence_changed` events |
| CSS keyframes in VoiceIndicators | `PulseRing` / `CapsuleWave` (MOTION-SPEC M12–M16) |
| Sample data | Typed IPC (`list_occurrences`, …), with nothing hard-coded |
