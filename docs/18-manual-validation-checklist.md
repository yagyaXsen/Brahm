# macOS manual validation checklist

Run on macOS 14 Sonoma first, then on any newer supported OS. Record OS/build, hardware, Xcode, SDK, signing type, app location, and whether an operation was observed. Use PASS, FAIL, BLOCKED or MANUAL VALIDATION REQUIRED. Keep personal reminders, full external IDs and signing identity output out of shared results.

**Run record** · Date ___ · OS ___ · Device ___ · Xcode/SDK ___ · Build ___ · Test ___ · Signing ___ · App location ___

## Build and run

From the repository root on a Mac with Xcode 15 or later selected:

```sh
sw_vers
uname -m
xcode-select -p
xcodebuild -version
swift --version
xcodebuild -showsdks
xcrun --sdk macosx --show-sdk-path
security find-identity -v -p codesigning
git status --short

cd spikes/BrahmFeasibility
xcodebuild -project BrahmFeasibility.xcodeproj -list
xcodebuild -project BrahmFeasibility.xcodeproj -scheme BrahmFeasibility \
  -configuration Debug -destination 'platform=macOS' -derivedDataPath DerivedData build
xcodebuild -project BrahmFeasibility.xcodeproj -scheme BrahmFeasibility \
  -configuration Debug -destination 'platform=macOS' -derivedDataPath DerivedData test
app="DerivedData/Build/Products/Debug/BrahmFeasibility.app"
codesign --verify --strict --verbose=2 "$app"
codesign -d --entitlements :- "$app"
plutil -p "$app/Contents/Info.plist"
open "$app"
```

If the computer lacks an active Xcode selection, choose the installed Xcode in Xcode Settings → Locations, or set `DEVELOPER_DIR` for the command to the installed Xcode’s `Contents/Developer` directory. Use the same locally signed app for permission runs. Confirm bundle ID `com.yagyaxsen.brahm.feasibility`, deployment target 14.0, reminder usage description and sandbox/calendar entitlement. The default is Sign to Run Locally. If TCC or login registration requires a stable Apple Development signature, choose an authorized team in Signing & Capabilities and repeat the affected check. Keep any team overrides local. If the build or tests fail, record the exact failing command and output without private identifiers.

Using Xcode instead, open `spikes/BrahmFeasibility/BrahmFeasibility.xcodeproj`, select scheme **BrahmFeasibility**, destination **My Mac**, choose Product → Run, and use Product → Test to run the four cases. Confirm the runner executes all four. Build artifacts belong in an ignored DerivedData directory.

## Permission and test data setup

In Apple Reminders, manually create a disposable list named **Brahm Feasibility Test**. Add clearly generic titles for a reminder with a time, a date-only item, an undated item, a completed item and a timed repeating item. Keep the list outside shared or production workflows. In Brahm, request access, first deny if prompted, then enable access through System Settings → Privacy & Security → Reminders. Fetch lists and select only the test list. The spike never writes to EventKit. Make edits, completion and deletion from Apple Reminders. For revocation, turn off access in System Settings and return to Brahm. Avoid recording real titles, IDs or account details.

## Validation record

Start each unrelated test with an empty local diagnostic list or delete prior test occurrences using the app. Use custom time to align multiple deadlines. Report expected and actual behavior separately. The rows were unexecuted in Cloud.

| Probe | Exact action | Expected observation | Result / evidence |
|---|---|---|---|
| A1 Speech | Set audible output. Select an installed voice, press Speak sample, adjust rate and volume, and speak again. | Audible output changes as selected and the UI stays responsive. Record observed voice locales. | ___ |
| A2 Queue and cancel | Press Queue three, listen for order, press Stop during a second run. Start again and close the diagnostic window mid-utterance. | No overlapping utterances. Stop cancels active and queued samples. Window closure allows ongoing speech. | ___ |
| A3 Offline and fallback | With an installed voice, disconnect network and replay. Where practical, remove a previously selected optional system voice, refresh and replay. Restore device state. | Installed-voice playback is audible where supported. An unavailable voice falls back or reports the limitation and the UI remains usable. Record skipped optional voice removal separately. | ___ |
| B Menu bar | Confirm menu appears. Close the window, schedule from the menu, wait ten seconds, reopen diagnostics, pause, schedule another test, then resume. Choose Quit at the end. | Menu and deliveries survive window closure, pause prevents delivery, resume reconciles, and Quit terminates. | ___ |
| C1 Panel focus and actions | Schedule and switch to another app with a text field focused. Keep typing at delivery. Dismiss once, then on separate reminders choose Snooze and Done. | Panel appears without taking passive typing focus. Dismiss preserves state, Snooze changes the deadline, Done cancels future retries. | ___ |
| C2 Window placement | Run C1 on each connected display with pointer on that display, then across Spaces and while another app is fullscreen. | One panel at most. Record which Space/screen displays it, and any restrictions. Menu remains a route to diagnostics. | ___ |
| C3 Accessibility | Turn on VoiceOver and keyboard navigation. Use menu bar Focus visible reminder panel, read title/time, Tab through actions, activate one and test Escape. | Action labels and focus are usable. Esc dismisses. | ___ |
| D Deadlines | Schedule 10s, 30s, 60s and custom deadlines. Schedule two for the same time. Press Reconcile repeatedly. | Eligible deadlines create one claim each, speech is serialized, controls remain responsive and panels never stack. | ___ |
| D Clock | On a disposable test machine with owner-controlled settings, schedule a custom deadline. Move clock forward across it and back, then restore automatic time. | Reconciliation responds to observed clock events. Backward movement cannot replay an existing claim. Record skipped system mutation if unavailable. | ___ |
| E1 Sleep and wake | Schedule +30s, sleep before due, wake after 30s but within grace. | No speech while asleep. Record wake signal and bounded catch-up after wake. | ___ |
| E2 Quit, startup and backlog | Set three near deadlines, quit, wait until all are due, and reopen. Repeat with grace reduced to zero. | Within grace, at most one catch-up speech and other items listed. Outside grace, overdue entries and no replay burst. | ___ |
| E3 Lock and power | Lock for a pending deadline, unlock and record session events and output. Separately power off before a pending deadline and reopen after powering on. | Record whether ordinary lock emits an availability signal, and whether speech or panel occurs while locked. Power-off has no playback. Relaunch reconciles by grace. | ___ |
| E4 Interrupted claim | Trigger delivery, force quit while speaking, reopen and reconcile twice. Inspect claim count and outcome. | The same claim is never spoken again. A later distinct eligible follow-up may run. Record whether uncertain status was reproducible. | ___ |
| F1 Persistence | Schedule, snooze, quit and reopen. Confirm timestamps, then complete and delete from diagnostics and reopen again. | Store survives relaunch, completion cancels retries and test deletion persists. | ___ |
| F2 Storage failure | In a disposable macOS user account, quit the spike and back up its sandbox container. In a scratch instance only, obstruct access to the experimental store directory, then launch. Restore from backup afterward. | UI reports a storage failure, no delivery begins and app performs no automatic wipe. | ___ |
| G1 Permissions | Deny access, fetch lists, grant in System Settings, fetch and refresh the test list. Revoke while the app runs and return to diagnostics. | Denial and revocation remove the local snapshot from view. Granted access permits a fetch. No external writes. | ___ |
| G2 Timing and recurrence | Compare the timed, date-only, undated, completed and repeating test items in Reminders and in the probe. Complete one repeat occurrence externally then refresh. | Raw due components and recurrence information are inspectable. Capture whether a clock time/zone and item IDs remain stable. No external delivery. | ___ |
| G3 Reconciliation | Refresh twice, compare counts and IDs, relaunch and refresh, then externally edit and delete a test item. Refresh after each. | Snapshots do not accumulate duplicate IDs. Change indication and refreshed fields reflect source state. Record valid ID churn and collisions. | ___ |
| H Login | Verify no automatic registration. Click Enable, inspect System Settings → General → Login Items & Extensions, approve if prompted, log out and back in, then Disable and repeat. If registration fails from DerivedData, repeat from a stable location such as ~/Applications using the same signing configuration. | Registration is explicit, approval and errors are visible, enabled build starts on real login where supported, and Disable removes only the probe's registration. Record effective app path. | ___ |
| I Retries | Ignore one item, dismiss another, snooze a third, and complete a fourth during the retry window. Repeat with Pause at a retry deadline and rapid actions on the same panel. | Initial + at most three automatic claims. Dismiss stays incomplete, snooze invalidates the earlier deadline, completion and pause stop eligible retry delivery, repeated actions do not duplicate claims. | ___ |

## Close out

Disable the probe’s login item if enabled, revoke access if desired and remove the disposable reminders from Apple Reminders. Retain the build/test output and the redacted observations needed for the [feasibility report](17-macos-feasibility-report.md). Resolve failures and blockers against the [architecture decisions](19-architecture-decisions.md) before requesting Phase 2 approval.
