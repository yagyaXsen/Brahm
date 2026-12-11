# Motion specification

Motion in Brahm confirms cause and effect. It's never decoration. Durations and easings are tokens in `tokens/design-tokens.css` (`--motion-*`).

**Easing**
- `ease-standard` = `cubic-bezier(0.2, 0.8, 0.2, 1)`, for everything that enters or changes.
- `ease-exit` = `cubic-bezier(0.4, 0, 1, 1)`, for things leaving.
- `linear`, only for continuous loops (arc rotation, timer fill).

**Properties**: animate `opacity` and `transform` only, never layout properties (width, height, top), except where noted below. Colour transitions are allowed on hover.

**Reduced motion** (`prefers-reduced-motion: reduce`, or Settings › Appearance › Reduce motion):
- Remove all movement: translate, scale, rotate, and bar waves.
- Keep opacity fades of 120 ms or less.
- Loops stop at a meaningful rest frame.
- The tokens do this automatically for durations, rise and scale. Components must respect `--motion-reduced: 1` for loops.

**Interruption rule**: every transition starts from the element's *current* rendered value, never from its initial value. Reversing an entering animation plays the exit from where it is (CSS transitions do this; with WAAPI, read the current value first).

## Catalogue

| # | Animation | Trigger | Properties | From → to | Duration | Easing | Interruption | Reduced motion |
|---|---|---|---|---|---|---|---|---|
| M1 | Hover | Pointer enters a row, button or item | background-color, color | rest → hover token | 120 ms (`duration-hover`) | standard | Reverses from current | Same (colour only) |
| M2 | Press | Pointer or key down on a button | transform | scale 1 → 0.98, back on release | 80 ms (`duration-press`) | standard | Release mid-way returns from current scale | No scale |
| M3 | Focus ring | Keyboard focus | outline (instant) | none → 2 px ring | 0 ms | — | — | Same |
| M4 | Menu open | Click, key or right-click | opacity, transform | 0, translateY(−4px) scale(0.98) → 1, none | 150 ms (`duration-menu`) | standard | Closing mid-open reverses | Fade 120 ms |
| M5 | Menu close | Select, Esc, outside click | opacity | 1 → 0 | 100 ms | exit | — | Fade 100 ms |
| M6 | Dialog open | Open editor, create or confirm | scrim opacity; dialog opacity and transform | scrim 0 → 1; dialog 0, scale(0.98) translateY(8px) → 1, none | 180 ms (`duration-dialog`) | standard | Close during open reverses from current | Fade 120 ms |
| M7 | Dialog close | Cancel, Esc, save | opacity and transform | 1 → 0, scale(0.98) | 140 ms | exit | — | Fade 120 ms |
| M8 | Floating panel in | Reminder fires | window or content opacity and transform | 0, translateY(8px) → 1, none (macOS: from 8 px above, downward; Windows: from 8 px below, upward) | 220 ms (`duration-panel-in`) | standard | If dismissed during entry, run M9 from current | Fade 120 ms, no rise |
| M9 | Floating panel out | Done, confirmed timeout, Esc | opacity and transform | 1 → 0, translateY(4px) | 160 ms (`duration-panel-out`) | exit | A new reminder during exit cancels exit and swaps content (M10) | Fade 120 ms |
| M10 | Panel content swap | Queue next, view change (menu, reschedule) | content opacity; panel **height** | old 1 → 0 (80 ms), new 0 → 1 (120 ms); height animates to the new content | 200 ms total | standard | Latest target wins; height animates from current | Instant height, fade 120 ms |
| M11 | Voice state change | Any `voice_state` change | glyph and bar opacity; ring stroke colour | old 1 → 0 while new 0 → 1 (cross-fade) | 200 ms (`duration-voice-state`) | standard | Rapid changes: always fade toward the latest state; never queue | Same fade (opacity allowed) |
| M12 | Arc rotation | speaking, listening (4 s/rev); processing (1.6 s/rev) | transform: rotate | 0 → 360° loop | 4000 / 1600 ms | linear | Speed change keeps the current angle (re-time from the current angle) | Static at −60° |
| M13 | Bar wave: speaking | state = speaking | transform: scaleY per bar | 0.4 → 1 → 0.4 loop, staggered (−0.35, −0.7, −0.2, −0.9 s) | 1300 ms | ease-in-out | Switch to listening re-times without resetting phase | Static base heights |
| M14 | Bar wave: listening, simulated | state = listening, no level | as M13 | as M13 | 550 ms | ease-in-out | as M13 | Static |
| M15 | Bar level: listening, live | `level` updates (≤20 Hz) | transform: scaleY | 0.4 + 0.6 × level | 80 ms attack, 200 ms release (smoothing, not a CSS transition) | linear per frame | Each sample retargets | Step updates, no smoothing |
| M16 | Processing pulse | processing sub-states | bar opacity | 0.35 → 1 → 0.35 loop | 1400 ms | ease-in-out | Exit cross-fades (M11) | Static at 0.7 |
| M17 | Confirm check | state = confirmed | stroke-dashoffset of the check path; ring colour | path hidden → drawn; ring → success | 200 ms (check, after a 60 ms delay) | standard | If the state leaves before it finishes, jump to the end then cross-fade | Check appears instantly |
| M18 | Listening timer | listening | transform: scaleX of the fill (origin left) | remaining/total, linear | Matches remaining time | linear | Snap if the event disagrees by more than 250 ms | Updates once per second |
| M19 | Mic button live pulse | MicrophoneControl listening | box-shadow ring opacity | 0 → 0.35 → 0 loop | 1200 ms | ease-in-out | Stops immediately when the mic closes | No pulse; filled button only |
| M20 | Toast in / out | Completion, undo, error | opacity and transform | 0, translateY(8px) → 1, none; out → 0 | 200 / 150 ms | standard / exit | A new toast replaces it: cross-fade 120 ms | Fade only |
| M21 | Row complete | Check pressed | check fill; title strike and colour; row height on removal | check 0 → 1 (120 ms); strike draws (200 ms); after save, row collapses to 0 height (200 ms) and moves to Completed | 520 ms total | standard | Undo during the collapse reverses from the current height | Instant state changes; collapse becomes a fade |
| M22 | Skeleton | Loading longer than 300 ms | background opacity | 0.5 → 1 → 0.5 loop | 1200 ms | ease-in-out | Content replaces it with a 120 ms fade | Static at 0.7 |
| M23 | Sidebar collapse | Window crosses 960 px, or user toggle | sidebar width; label opacity | 224 → 60; labels 1 → 0 in the first 80 ms | 180 ms | standard | Retarget from current width | Instant |
| M24 | Dismissed pill | Panel dismissed | opacity and transform | 0, scale(0.96) → 1, none; leaves after 10 s with a fade | 180 / 160 ms | standard / exit | Show pressed: pill morphs into panel via M8 | Fade |
| M25 | Theme change | Settings or system | — | instant swap (no cross-fade, which would flash) | 0 ms | — | — | Same |

## Implementation notes

- Prefer CSS transitions and keyframes driven by `data-state` attributes. The bar waves run on the compositor via `transform`.
- Never animate SVG `height` or `y` for the bars. Use `transform: scaleY` with `transform-box: fill-box; transform-origin: center`, as the prototype does.
- Pause all loops when the window or panel is hidden (`document.visibilityState`) to save power.
- The floating panel's entry may be done by the native window (macOS `NSWindow` animation or Windows composition) or in the webview. Either way, the content must follow M8 values so the visual result is the same.
