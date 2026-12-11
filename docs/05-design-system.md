# Design system

Use system typography and familiar desktop control styling. Verify layout, focus indicators and contrast in WKWebView, WebView2 and WebKitGTK. Prefer flat lists, restrained borders and one accent color.

| Token | Light | Dark |
|---|---|---|
| Canvas | #F7F7F3 | #181D1A |
| Surface | #FFFFFF | #222824 |
| Text | #202923 | #EEF3EE |
| Secondary | #66736B | #B0BCB4 |
| Accent | #386650 | #9AC8AC |
| Accent wash | #E4EEE5 | #2A4034 |
| Border | #DCE3DC | #424F46 |

Use semantic system colors for success, warning, error and information with text/icon labels. Overdue uses warning styling plus the word Overdue. Disabled controls use native disabled appearance. Test text contrast at 4.5:1 for normal text and 3:1 for large text and meaningful controls. Adjust tokens in increased-contrast mode.

Use the system font. Suggested point sizes are 17 semibold for window titles, 24 semibold for page headings, 15 semibold for sections, 13 for body/buttons/menu and 11–12 for metadata. Prefer system control sizing and allow text wrapping. Spacing steps are 4, 8, 12, 16, 24, 32 and 48 pt. Start with a 200 pt sidebar, 24 pt page gutter, 44 pt minimum list rows and a 760 × 480 pt main window minimum. Editor starts around 460 pt wide and floating panel around 380 pt. Wrap actions, scroll long content and collapse the sidebar as available width decreases.

Use the default button for the contextual primary action, secondary buttons for alternatives and destructive confirmation for series deletion. Give icon buttons accessible names and help text. Reminder rows expose title, time, source and status in logical order. Use native search, date/time controls, weekday toggles and snooze menus. Integration rows show plain-text connection status. Empty states offer a relevant action. Inline errors stay near the affected field and permission explanations link to System Settings where practical.

Use a short fade for panel presentation and static playback text under Reduce Motion. Keep focus visible. Announce user-initiated changes through accessibility APIs where appropriate and avoid forcing focus on passive delivery. Test with VoiceOver, keyboard-only operation, increased contrast and both appearances.
