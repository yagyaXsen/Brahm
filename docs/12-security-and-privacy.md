# Security and privacy

| Permission or capability | Request in context | Denial or revocation |
|---|---|---|
| Apple Reminders | Optional, when Connect is selected. Explain EventKit access level and list scoping in app. | Preserve local reminders. Suspend imported delivery and show reconnect instructions. |
| Notifications | Optional, when visual system fallback is enabled. Explain lock-screen privacy. | Continue with in-app panel and menu bar. Cancel pending fallback requests where possible. |
| Launch at login | Optional, after user enables preference. Reflect actual system approval. | Continue until Quit. Show approval required or disabled. |
| Microphone and Speech | Optional P1, after first push-to-talk action. Explain each permission and processing route. | End capture, discard transient audio and offer text/buttons. |
| User-selected files | Optional P1, after explicit file picker interaction. | Clear or repair stale access, preserve reminder and provide reselect action. |
| Remote AI | Optional P1 consent per enabled provider and data categories. | Run deterministic features and local parsing only. |

Store reminder data in the app's local container using OS protections. Keep future service credentials in Keychain. Redact titles, notes, URLs, transcripts and provider payloads from diagnostics. Use operation codes and timing buckets. Store no raw audio. P0 includes no assistant-operated remote processing. Explain that Apple may sync its own reminders independently. Allow disconnect, history clearing and explicit app data deletion. Verify deletion stops timers and removes cached content. Document OS backup limitations.

Favor an App Sandbox-compatible build and least-privilege capabilities. Validate the required EventKit usage description and sandbox entitlement, notification behavior and SMAppService approval on the signed target. Add microphone and speech usage strings only when P1 ships. Use hardened runtime, Developer ID signing and notarization for direct distribution if chosen. Validate distribution-specific capability and signing requirements. No privileged helper, global input monitoring, screenshots or screen scraping.

External data and model outputs are untrusted. Validate text lengths and action targets. P1 URL actions allow explicit HTTP(S) targets and user-selected apps or files through OS-mediated access. Reject shell commands and unsafe URL schemes. Use security-scoped bookmarks only if needed and validate scope on each open. Opening a target requires explicit Start and never completes the task.
