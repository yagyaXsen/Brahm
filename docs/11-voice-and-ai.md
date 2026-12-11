# Voice and AI

## P0 output

Use local templates and system speech through the platform speech adapter. List available voices by locale and preview with generic text. Offer English, Hindi or other choices only as system voices expose them. Hinglish pronunciation and quality need device testing. Evaluate AVSpeechSynthesizer on macOS, Windows SpeechSynthesis or SAPI on Windows, and Speech Dispatcher on Linux. If the service or a voice is absent, surface a visual reminder and an unavailable status. Store voice identifier, language, speed, volume, tone and optional name. If a voice disappears, try an installed same-language voice and show selection status. Otherwise present visually. Discreet mode uses a generic spoken prompt and can hide notification content.

Use one cancellable priority queue across reminders and previews. Reminder delivery preempts preview. Recheck eligibility before playback. Record callbacks as playback outcomes, without assuming audible sound from a callback. If audio route or mute prevents hearing speech, visual actions remain available. Test routing and interruption on each desktop OS. Handle cancel, finish and failure even when the item revision changes during playback.

## MVP voice input

Push-to-talk requests microphone and speech permissions in context. Stop synthesis and wait for playback shutdown before opening the microphone. Show Listening, Transcribing and Review states. Bound capture to a short interaction, close the input stream on release, cancellation or timeout, and offer a transcript edit. Prefer on-device recognition when available for the selected locale. If unavailable, offer typing or buttons. Network-backed recognition requires separate informed opt-in. Discard audio and transcript after the interaction unless the user explicitly saves resulting reminder content.

## MVP reminder intents

Pipeline is user input → local parser → optional opted-in model → schema validation → scoped target resolution → preview/confirmation → existing command handler → persisted result. Mutating intents carry an expected target revision after resolution.

| Field | Schema |
|---|---|
| version | Integer, initially 1 |
| intent | create, edit, complete, snooze, reschedule, skip, query |
| target | Optional occurrence or definition reference scoped by user context, or unresolved search text |
| fields | Allowlisted per intent. Optional title, local date/time, zone ID, recurrence object, priority, duration seconds and scope |
| clarification | Optional missing or ambiguous field list |

Example inputs and draft outputs:

- “Remind me again after 30 minutes” → snooze, focused occurrence, duration 1800 seconds.
- “Every day at 1 PM, solve five questions” → create, title Solve five questions, time 13:00, daily rule, displayed default zone and next available date.
- “Move my workout to after lunch” → reschedule, unresolved Workout reference, request exact time and occurrence or series scope.

Reject unsupported keys, excessive sizes, invalid times, stale or ambiguous targets and unsupported source operations. Confirm creates via editor preview. Require explicit confirmation for series edits and future external or bulk changes. Deletion and bulk updates are unsupported by the initial intent schema. Exact focused snoozes can execute with visible feedback once explicitly submitted. Display editable transcripts before consequential changes.

Treat imported text as data. Send the user utterance and only the minimum consented context to an optional provider. Provider output never gains filesystem, shell, OS or database access. Missing credentials, timeouts, invalid responses and rate limits preserve the user's draft and offer deterministic controls. P0 remains fully operational offline.

Official references for validation · [AVSpeechSynthesizer](https://developer.apple.com/documentation/avfaudio/avspeechsynthesizer), [Speech](https://developer.apple.com/documentation/speech).
