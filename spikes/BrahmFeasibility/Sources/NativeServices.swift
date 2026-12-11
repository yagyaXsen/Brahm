import AppKit
import AVFoundation
import EventKit
import ServiceManagement
import SwiftUI

@MainActor
final class SpeechProbe: NSObject, ObservableObject, AVSpeechSynthesizerDelegate {
    nonisolated static let sample = "Hey, it's time to solve your five coding questions."

    @Published var voiceID = ""
    @Published var rate = Double(AVSpeechUtteranceDefaultSpeechRate)
    @Published var volume = 1.0
    @Published private(set) var status = "Idle"
    @Published private(set) var voices = AVSpeechSynthesisVoice.speechVoices()
    private let synth = AVSpeechSynthesizer()
    private struct Message {
        let text: String
        let owner: UUID?
    }
    private var queue: [Message] = []
    private var current: (utterance: AVSpeechUtterance, owner: UUID?)?

    override init() {
        super.init()
        synth.delegate = self
    }

    func reloadVoices() { voices = AVSpeechSynthesisVoice.speechVoices() }

    func speak(_ text: String = SpeechProbe.sample, owner: UUID? = nil) {
        queue.append(Message(text: text, owner: owner))
        playNext()
    }

    func stop(owner: UUID? = nil) {
        queue.removeAll { owner == nil || $0.owner == owner }
        guard let current, owner == nil || current.owner == owner else { return }
        self.current = nil
        synth.stopSpeaking(at: .immediate)
        status = "Stopped"
        playNext()
    }

    private func playNext() {
        guard current == nil, !queue.isEmpty else { return }
        let message = queue.removeFirst()
        let utterance = AVSpeechUtterance(string: message.text)
        if !voiceID.isEmpty, let voice = AVSpeechSynthesisVoice(identifier: voiceID) {
            utterance.voice = voice
        } else if !voiceID.isEmpty {
            status = "Selected voice unavailable; using system default"
        } else {
            status = "Queued"
        }
        utterance.rate = Float(rate)
        utterance.volume = Float(volume)
        current = (utterance, message.owner)
        synth.speak(utterance)
    }

    nonisolated func speechSynthesizer(_ synthesizer: AVSpeechSynthesizer, didStart utterance: AVSpeechUtterance) {
        let id = ObjectIdentifier(utterance)
        Task { @MainActor in
            guard let current, ObjectIdentifier(current.utterance) == id else { return }
            status = current.utterance.voice == nil && !voiceID.isEmpty
                ? "Speaking with system fallback" : "Speaking"
        }
    }

    nonisolated func speechSynthesizer(_ synthesizer: AVSpeechSynthesizer, didFinish utterance: AVSpeechUtterance) {
        finished(ObjectIdentifier(utterance), status: "Finished")
    }

    nonisolated func speechSynthesizer(_ synthesizer: AVSpeechSynthesizer, didCancel utterance: AVSpeechUtterance) {
        finished(ObjectIdentifier(utterance), status: "Cancelled")
    }

    private nonisolated func finished(_ id: ObjectIdentifier, status: String) {
        Task { @MainActor in
            guard let current, ObjectIdentifier(current.utterance) == id else { return }
            self.current = nil
            self.status = status
            playNext()
        }
    }
}

private final class ReminderPanel: NSPanel {
    override var canBecomeKey: Bool { true }
    override var canBecomeMain: Bool { false }
}

@MainActor
final class PanelProbe {
    private var panel: ReminderPanel?
    private var owner: UUID?

    func present(item: Occurrence, done: @escaping () -> Void, snooze: @escaping () -> Void) {
        if panel == nil {
            let window = ReminderPanel(
                contentRect: NSRect(x: 0, y: 0, width: 380, height: 172),
                styleMask: [.titled, .utilityWindow, .nonactivatingPanel],
                backing: .buffered, defer: false
            )
            window.title = "Brahm test reminder"
            window.level = .floating
            window.hidesOnDeactivate = false
            window.becomesKeyOnlyIfNeeded = true
            window.collectionBehavior = [.moveToActiveSpace, .fullScreenAuxiliary]
            panel = window
        }
        guard let panel else { return }
        owner = item.id
        let title = item.title
        let date = item.snoozedAt ?? item.scheduledAt
        panel.contentView = NSHostingView(rootView: VStack(alignment: .leading, spacing: 12) {
            Text(title).font(.headline).accessibilityAddTraits(.isHeader)
            Text(SpeechProbe.sample)
            Text(date.formatted()).accessibilityLabel("Scheduled time, \(date.formatted())")
            HStack {
                Button("Mark as done", action: done)
                Button("Snooze 10 min", action: snooze)
                Button("Dismiss", action: { [weak self] in self?.hide() })
                    .keyboardShortcut(.cancelAction)
            }
        }.padding(16).frame(width: 380, height: 172, alignment: .leading))
        if let frame = (NSScreen.screens.first { $0.frame.contains(NSEvent.mouseLocation) } ?? NSScreen.main)?.visibleFrame {
            panel.setFrameTopLeftPoint(NSPoint(x: frame.maxX - 400, y: frame.maxY - 30))
        }
        panel.orderFrontRegardless()
    }

    func focus() {
        guard let panel, panel.isVisible else { return }
        panel.makeKeyAndOrderFront(nil)
    }

    func hide(owner: UUID? = nil) {
        guard owner == nil || self.owner == owner else { return }
        panel?.orderOut(nil)
        self.owner = nil
    }
}

@MainActor
final class RemindersProbe: ObservableObject {
    struct Row: Identifiable {
        let id: String
        let externalID: String
        let title: String
        let list: String
        let due: String
        let complete: Bool
        let recurrence: String
    }

    @Published private(set) var lists: [EKCalendar] = []
    @Published private(set) var rows: [Row] = []
    @Published var selectedList = "" {
        didSet {
            if selectedList != oldValue {
                generation += 1
                rows = []
            }
        }
    }
    @Published private(set) var authorization = "Unknown"
    @Published private(set) var status = "Choose an owner-created test list"
    private let store = EKEventStore()
    private var generation = 0
    private var observer: NSObjectProtocol?

    init() {
        updateAuthorization()
        observer = NotificationCenter.default.addObserver(
            forName: .EKEventStoreChanged, object: store, queue: .main
        ) { [weak self] _ in
            Task { @MainActor in
                guard let self else { return }
                self.generation += 1
                self.updateAuthorization()
                if EKEventStore.authorizationStatus(for: .reminder) == .fullAccess {
                    self.status = "Store changed; refresh test list"
                }
            }
        }
    }

    func updateAuthorization() {
        let state = EKEventStore.authorizationStatus(for: .reminder)
        authorization = String(describing: state)
        if state != .fullAccess {
            generation += 1
            lists = []
            rows = []
            selectedList = ""
            status = "Reminder access unavailable"
        }
    }

    func request() async {
        do {
            _ = try await store.requestFullAccessToReminders()
            loadLists()
        } catch {
            updateAuthorization()
            status = "Authorization error (\((error as NSError).code))"
        }
    }

    func loadLists() {
        updateAuthorization()
        guard EKEventStore.authorizationStatus(for: .reminder) == .fullAccess else { return }
        lists = store.calendars(for: .reminder).sorted { $0.title.localizedCompare($1.title) == .orderedAscending }
        if !lists.contains(where: { $0.calendarIdentifier == selectedList }) { selectedList = "" }
        status = "Fetched \(lists.count) lists; select a test list"
    }

    func refresh() {
        updateAuthorization()
        guard EKEventStore.authorizationStatus(for: .reminder) == .fullAccess,
              let list = lists.first(where: { $0.calendarIdentifier == selectedList }) else { return }
        generation += 1
        let requestGeneration = generation
        let predicate = store.predicateForReminders(in: [list])
        status = "Fetching test list"
        store.fetchReminders(matching: predicate) { [weak self] reminders in
            // Convert EventKit objects to values before crossing back to the main actor.
            let snapshot = reminders?.map { item in
                let components = item.dueDateComponents
                let timed = components?.hour != nil && components?.minute != nil
                let due = components.map {
                    let raw = [$0.year, $0.month, $0.day].map { $0.map { String($0) } ?? "?" }.joined(separator: "-")
                    let clock = timed ? String(format: " %02d:%02d", $0.hour ?? 0, $0.minute ?? 0) : " (date only)"
                    return raw + clock + ($0.timeZone.map { " [\($0.identifier)]" } ?? "")
                } ?? "No due date"
                let rules = (item.recurrenceRules ?? []).map {
                    "\($0.frequency), interval \($0.interval)"
                }.joined(separator: "; ")
                return Row(
                    id: item.calendarItemIdentifier, externalID: item.calendarItemExternalIdentifier ?? "",
                    title: item.title ?? "", list: item.calendar.title, due: due,
                    complete: item.isCompleted, recurrence: rules.isEmpty ? "None" : rules
                )
            }
            Task { @MainActor in
                guard let self, requestGeneration == self.generation else { return }
                self.updateAuthorization()
                guard requestGeneration == self.generation else { return }
                guard let snapshot else { self.status = "Fetch failed; earlier snapshot retained"; return }
                let unique = Dictionary(grouping: snapshot, by: \.id)
                self.rows = unique.values.compactMap { $0.first }.sorted { $0.id < $1.id }
                let duplicates = snapshot.count - self.rows.count
                self.status = "Fetched \(self.rows.count) unique items; \(duplicates) duplicate item IDs"
            }
        }
    }
}

@MainActor
final class LoginProbe: ObservableObject {
    @Published private(set) var status = "Unknown"

    init() { refresh() }

    func refresh() { status = String(describing: SMAppService.mainApp.status) }

    func setEnabled(_ enabled: Bool) {
        do {
            if enabled {
                try SMAppService.mainApp.register()
            } else {
                try SMAppService.mainApp.unregister()
            }
            refresh()
        } catch {
            status = "\(SMAppService.mainApp.status) — error \((error as NSError).code)"
        }
    }
}
