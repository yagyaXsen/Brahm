# Brahm design handoff

This folder is the design and engineering handoff for Brahm's production UI, written for Codex and other implementers.

> **Status: design only.** Nothing in this folder is application code. The prototype simulates microphone levels and speech recognition, and no Rust, Tauri, scheduler, database or speech work was started from it. Milestone A and later milestones need explicit product-owner approval (see `AGENTS.md`).

## What is here

| Path | What it is |
|---|---|
| [DESIGN-HANDOFF.md](DESIGN-HANDOFF.md) | Start here. Principles, decisions, build order, open questions, what is and is not verified. |
| [SCREEN-SPECIFICATIONS.md](SCREEN-SPECIFICATIONS.md) | Every screen: layout, content, states and keyboard behaviour, mapped to its prototype board. |
| [COMPONENT-SPECIFICATIONS.md](COMPONENT-SPECIFICATIONS.md) | Component anatomy, sizes, props, states and accessibility. Covers the eight voice components in full. |
| [VOICE-INTERACTION-SPEC.md](VOICE-INTERACTION-SPEC.md) | The voice session state machine (14 states), the three interaction modes, conversation flow, copy and IPC. |
| [MOTION-SPEC.md](MOTION-SPEC.md) | Every animation's duration, easing, properties, start and end states, interruption and reduced-motion fallback. |
| [ACCESSIBILITY-SPEC.md](ACCESSIBILITY-SPEC.md) | Keyboard model, screen-reader behaviour, verified contrast results, focus, scaling and voice alternatives. |
| [PLATFORM-SPEC.md](PLATFORM-SPEC.md) | macOS, Windows and Linux shells and trays, the floating panel, window sizes, responsive breakpoints and display scaling. |
| [tokens/](tokens/) | `design-tokens.json` (source), `design-tokens.css` (generated), and `build_tokens.py` (generates the CSS and checks contrast). |
| [assets/](assets/) | SVG brand marks, app-icon concepts, menu-bar and tray icons, and voice indicators (animated, plus 14 static states in each theme). Includes the font and licence notes. |
| [prototype/](prototype/) | The complete source of the design canvas: 23 boards plus `canvas.json`, a local preview runtime and an index page. |
| [references/screenshots/](references/screenshots/) | PNG renders of every board, responsive renders at five window sizes, and an asset preview. |

## Viewing the prototype

```bash
python3 -m http.server 8765 --directory design/prototype/canvas
```

Then open http://127.0.0.1:8765/ for all boards, or open any `*.dc.html` file directly. It needs an http server because the boards are fetched; it won't work from `file://`. Fonts load from Google Fonts in the prototype only; production must bundle them (see [assets/README.md](assets/README.md)).

The original, editable canvas is a private Claude artifact owned by the designer. The files in `prototype/canvas/` are a full export of it, so this folder doesn't depend on that artifact.

## Regenerating tokens and assets

```bash
python3 design/tokens/build_tokens.py
```

```bash
python3 design/tokens/build_tokens.py --check
```

```bash
python3 design/assets/generate_assets.py
```

`--check` exits non-zero if the CSS is out of date or any required contrast pair fails. Both scripts use only the Python standard library.

## Board index

| # | Board | File | Size | Theme |
|---|---|---|---|---|
| 1 | Today | `Main.dc.html` | 1120×760, fluid | dark |
| 2 | Upcoming | `Upcoming.dc.html` | 1120×760, fluid | light |
| 3 | Edit reminder | `Editor.dc.html` | 1120×800 | dark |
| 4 | Voice indicator exploration | `VoiceIndicators.dc.html` | 1520×1180 | dark + light strip |
| 5 | Floating reminder states | `FloatingStates.dc.html` | 1520×1100 | dark |
| 6 | Command palette (interactive) | `CommandPalette.dc.html` | 1120×760 | dark |
| 7 | Settings · Voice interaction | `Settings.dc.html` | 1120×760, fluid | dark |
| 8 | Integrations | `Integrations.dc.html` | 1120×760, fluid | light, collapsed sidebar |
| 9 | Onboarding step 3 | `Onboarding.dc.html` | 1120×760 | dark |
| 10 | Menu bar / tray | `MenuBar.dc.html` | 560×760 | dark |
| 11 | All Reminders | `AllReminders.dc.html` | 1120×760, fluid | dark |
| 12 | Sidebar (component) | `Sidebar.dc.html` | 224×760 | prop-driven |
| 13 | Completed | `Completed.dc.html` | 1120×760, fluid | light |
| 14 | Activity | `Activity.dc.html` | 1120×760, fluid | dark |
| 15 | New reminder | `CreateReminder.dc.html` | 1120×800 | light |
| 16 | Settings · every section | `SettingsAll.dc.html` | 2440×1400 | dark |
| 17 | Onboarding steps 1, 2, 4, 5 | `OnboardingSteps.dc.html` | 2440×800 | dark |
| 18 | One complete conversation | `Conversation.dc.html` | 2440×960 | dark |
| 19 | Floating panel (component) | `ConvPanel.dc.html` | 440×230 | prop-driven |
| 20 | Floating: choosing, recovering, stacking | `FloatingMore.dc.html` | 1520×980 | dark |
| 21 | Interaction and interface states | `ComponentStates.dc.html` | 1600×1500 | dark + light |
| 22 | Platforms | `Platforms.dc.html` | 1600×1280 | dark |
| 23 | Engineering handoff | `Handoff.dc.html` | 2440×1600 | dark |

The canvas has 23 boards. Earlier messages counted 24 because `canvas.json` was listed alongside them. All 23 are exported, and all 23 were rendered and screenshotted.
