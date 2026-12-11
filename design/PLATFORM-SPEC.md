# Platform specification

The same tokens, type and components run everywhere. Window chrome, shortcuts, tray and panel placement follow each OS. Board: Platforms (`22-Platforms.png`).

Target status (from `docs/17-*` and `docs/18-*`): macOS and Windows are primary; Linux is secondary. Speech output is validated on macOS only.

## 1. Chrome and conventions

| Concern | macOS | Windows 10/11 | Linux |
|---|---|---|---|
| Title bar | Overlay (`titleBarStyle: Overlay`), native traffic lights at (16, 18). Keep a 28 px drag region; the sidebar starts below the lights | Native title bar and caption buttons (minimise, maximise, close) on the right, with the app icon and "Brahm". **Never draw traffic lights.** Dark caption follows the theme | Native decorations from the desktop environment. No custom chrome |
| Window radius | System | System (Windows 11 rounds 8 px); inner radii 8 match it | System |
| Selected nav | `bg-selected` fill | `bg-selected` fill **plus** a 3 px left indicator, as Windows users expect | As Windows |
| Modifier | ⌘ | Ctrl | Ctrl |
| Shortcuts | ⌘K palette · ⌘N new · ⌘F search · ⌘1/⌘2 Today/Upcoming · ⌘, settings · ⌘Z undo · ⌘. stop speech · ⌃⌥B focus panel | Ctrl K · Ctrl N · Ctrl F · Ctrl 1/2 · Ctrl , · Ctrl Z · Ctrl . · Ctrl Alt B | As Windows |
| Settings | Separate window (⌘,) | Page in the main window | Page in the main window |
| Quit vs close | Closing the window keeps Brahm in the menu bar; ⌘Q quits with a note | Closing hides to tray, with a first-time toast; Exit is in the tray menu | As Windows if a tray exists; otherwise closing asks |
| Tray | Menu-bar status item; **template** image (black + alpha) from `assets/icons/menubar-template-*.svg`; dropdown 300 px | Notification-area icon with light and dark variants (`tray-windows-{dark,light}-*`). Left-click opens a flyout; right-click opens the native menu | AppIndicator / StatusNotifierItem when present; otherwise no tray, and a taskbar window instead (stated in Settings › General) |
| Floating panel | Non-activating `NSPanel`-style window, top-right of the active display, 16 px from the menu bar and the edge | Tool window, bottom-right above the taskbar, 16 px inset, no taskbar button, no focus steal | X11: as Windows. Wayland: always-on-top isn't guaranteed, so fall back to a system notification with action buttons (open decision D4) |
| Permissions copy | "System Settings › Privacy & Security › Microphone" | "Settings › Privacy & security › Microphone" | Desktop-specific; a generic "your system's privacy settings" |
| Apple Reminders | Available (read-only) | "Needs macOS" (unsupported state) | "Needs macOS" |
| Speech output | System voices (validated) | Planned, not validated | speech-dispatcher if installed, not validated |
| Speech input | Milestone B decides | Not validated | Not validated; buttons always work |
| Fonts | Bundled Geist; fallback `-apple-system` | Bundled Geist; fallback `Segoe UI Variable` | Bundled Geist; fallback `system-ui` |
| Scrollbars | Overlay (system) | Thin, themed: `border-strong` thumb, transparent track | System |

## 2. Window sizes

| Property | Value | Reason |
|---|---|---|
| Minimum | **800 × 600** | The smallest size where the collapsed sidebar (60) and a usable list (≥ 640 content) fit. Smaller would truncate row metadata to nothing |
| Default (first launch) | **1120 × 760** | The boards' design size. Fits a 1366×768 laptop with the taskbar, and centres on larger screens |
| Restore | Last size, position and display; clamped to the visible area if a display was removed | — |
| Maximum | None (maximise allowed). Content caps at `content-max` (1040) | Long rows are hard to scan |

Settings window (macOS): 760 × 560 default, 680 × 480 minimum. Onboarding: fixed 1120 × 760, or the available area minus 40 if smaller.

## 3. Responsive behaviour

Breakpoints use the **window's CSS width**, which already accounts for display scaling and in-app zoom.

| Window width | Sidebar | Main padding | Content | Lists and tables |
|---|---|---|---|---|
| ≥ 1280 | 224 expanded | 40 / 32 | max 1040, left-aligned after the sidebar | All columns |
| 960–1279 | 224 expanded | 40 / 32 | fills | All columns; badges may truncate |
| 800–959 | **60 collapsed** (icons, tooltips, count dots) | 32 / 24 | fills | All Reminders hides *Source*; Today hides the source badge (kept in the row's accessible name and menu) |
| < 800 | Not reachable (window minimum). At zoom ≥ 125% the effective width can drop below 800: then the main page header stacks its actions under the title, and toolbars wrap to two lines | 24 / 16 | fills | Upcoming hides the repeat rule; the time stays |

The user can also collapse the sidebar manually at any width (⌘\ / Ctrl \, plus a button in the sidebar footer). Their choice persists until they change it, and automatic collapse never expands a sidebar the user collapsed.

Verified renders (in `references/screenshots/responsive/`): 7 page boards at 800×600, 1024×768, 1120×760, 1440×900 and 1920×1080. The prototype doesn't implement the 960 px sidebar collapse, because the canvas boards show fixed variants (expanded on most boards, collapsed on Integrations). The renders verify overflow, wrapping, content max-width and full-height shells.

Measured results (after fixes):
- No horizontal overflow at any size on any page board.
- At 800×600, pages are 0–50 px taller than the window. The main region scrolls, and the sidebar and its status card stay put. Production: `main { overflow-y: auto }`, sidebar `position: sticky; height: 100vh`.
- At 1920×1080, the shell fills the height, and content stops at 1040 px so rows stay scannable.

## 4. Scrolling, truncation and overflow

- **Scroll containers**: only the main region, the dialog body (when it's taller than 80% of the window), menus taller than 420 px, the palette list (max 8.5 rows visible, so a cut row signals more), and the floating panel body (past 420 px). The page itself never scrolls horizontally.
- **Sticky**: section headers in long lists; dialog header and footer; the floating panel header and action row.
- **Truncation**:
  - Row titles: one line with an ellipsis. The full title is in the tooltip (after a 500 ms hover delay) and in the accessible name.
  - Meta lines: one line.
  - Spoken quotes in the panel: 2 lines in compact, 4 expanded.
  - Never truncate times, counts, or state labels. Those columns are `white-space: nowrap` and shrink last.
- **Long words or URLs** in titles: `overflow-wrap: anywhere` inside dialogs and the editor. Lists use the ellipsis.
- **Empty and very long lists**: the empty state centres within the first 40% of the main height (not the full height, which looks lost on large windows). Lists of more than 200 rows virtualise; the scroll position is kept per screen.

## 5. Dialogs and floating surfaces

| Surface | Width | Height | Placement | Small-window behaviour |
|---|---|---|---|---|
| Confirm dialog | 420 (`dialog-sm`) | content | centred, 20% from top | min(420, window − 48) |
| Editor / Create | 520 (`dialog`) | content, max 85% of window | centred | Below 600 px of window height, the body scrolls and the header and footer stay |
| Command palette | 640 (`palette`) | up to 8.5 rows + header + footer | 18% from top | min(640, window − 48) |
| Menus | 220–260 | max 420, then scroll | anchored; flips to stay on screen | — |
| Floating panel | 440 (min 400, max 460) | content (≈150–420) | OS-specific corner (§1) | At 200% text it grows taller, never wider; actions wrap |
| Tray dropdown / flyout | 300 / 340 | content, max 560 | OS-anchored | — |
| Toast | auto, max 480 | 40 | bottom centre, 24 px up | — |

## 6. Display scaling

- All sizes are CSS px. Tauri's webview applies the OS scale factor (100%, 125%, 150%, 175%, 200%), so a 1120×760 window is 2240×1520 device px at 200%.
- Hairlines: 1 px borders stay 1 CSS px. At 125% and 175% that's fractional, so let the browser snap; don't use 0.5 px borders.
- Icons are SVG, so there's no raster scaling. Tray icons are the exception: export the SVGs to PNG at 16, 20, 24 and 32 (Windows) and at 18 and 36 (macOS @1x and @2x, template) when packaging. ICO and ICNS come from the app-icon master.
- Fractional scaling on Linux (125%, 150%) can blur text in some webkit2gtk builds. That needs a device test; it isn't verified.
- In-app zoom (⌘+ / ⌘−, 80–200%) multiplies with OS scaling, and responsive breakpoints react to the result (§3).
- The floating panel uses the scale of the display it appears on, not that of the main window.
- **Not verified on real hardware**: everything in this section. The prototype was rendered at device-scale-factor 1 only.

## 7. Multi-monitor and edge cases

- The floating panel appears on the display with the active window (macOS) or the primary display (Windows), configurable later.
- If the screen is locked or the display is asleep, the panel waits. On wake, overdue reminders queue in time order (FloatingMore "Multiple pending").
- Full-screen apps on macOS: the panel shows above them as a non-activating panel. On Windows, presentation mode or Focus Assist suppresses speech, but the panel still appears, unless the user chose silence.
