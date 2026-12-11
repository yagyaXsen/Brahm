# Security and privacy

| Permission or capability | Request in context | Denial or revocation |
|---|---|---|
| Apple Reminders | Optional, when Connect is selected. Explain EventKit access level and list scoping in app. | Preserve local reminders. Suspend imported delivery and show reconnect instructions. |
| Notifications | Optional, when visual system fallback is enabled. Explain lock-screen privacy. | Continue with in-app panel and menu bar. Cancel pending fallback requests where possible. |
| Launch at login | Optional, after user enables preference. Reflect actual system approval. | Continue until Quit. Show approval required or disabled. |
| Microphone and Speech | Optional P1, after first push-to-talk action. Explain each permission and processing route. | End capture, discard transient audio and offer text/buttons. |
| User-selected files | Optional P1, after explicit file picker interaction. | Clear or repair stale access, preserve reminder and provide reselect action. |
| Remote AI | Optional P1 consent per enabled provider and data categories. | Run deterministic features and local parsing only. |

Store reminder data in the OS application-data directory using OS protections. Keep future credentials in Keychain, Windows Credential Manager or a verified Linux Secret Service backend. Disable credential-dependent features where secure storage is unavailable. Redact titles, notes, URLs, transcripts and provider payloads from diagnostics. Use operation codes and timing buckets. Store no raw audio. P0 includes no assistant-operated remote processing. Explain that Apple may sync its own reminders independently. Allow disconnect, history clearing and explicit app data deletion. Verify deletion stops timers and removes cached content. Document OS backup limitations.

Favor an App Sandbox-compatible build and least-privilege capabilities. Validate the required EventKit usage description and sandbox entitlement, notification behavior and SMAppService approval on the signed target. Add microphone and speech usage strings only for builds with voice input. Use hardened runtime, Developer ID signing and notarization for direct distribution if chosen. Validate distribution-specific capability and signing requirements. No privileged helper, global input monitoring, screenshots or screen scraping.

External data and model outputs are untrusted. Validate text lengths and action targets. P1 URL actions allow explicit HTTP(S) targets and user-selected apps or files through OS-mediated access. Reject shell commands and unsafe URL schemes. Use security-scoped bookmarks only if needed and validate scope on each open. Opening a target requires explicit Start and never completes the task.

## Tauri boundary

Serve bundled assets only. Apply a restrictive CSP and scope capabilities to named windows. Allowlist typed commands by caller and operation. Keep SQL, app-data paths and system services in Rust. Validate identifiers, revisions, timestamps and bounded text at IPC boundaries. Never expose raw SQL, general file access, shell execution or unrestricted remote navigation to the WebView. Use OS-specific signing and permission review for release builds. Treat imported text and future model outputs as untrusted data throughout.
