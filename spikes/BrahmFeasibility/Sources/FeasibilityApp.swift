import AppKit
import SwiftUI

@MainActor
final class AppDelegate: NSObject, NSApplicationDelegate {
    func applicationShouldTerminateAfterLastWindowClosed(_ sender: NSApplication) -> Bool { false }
}

@MainActor
final class FeasibilitySession: ObservableObject {
    let scheduler = Scheduler()
    let speech = SpeechProbe()
    let panel = PanelProbe()
    let reminders = RemindersProbe()
    let login = LoginProbe()
    private var observers: [NSObjectProtocol] = []
    private var sessionActive = true

    init() {
        scheduler.deliver = { [weak self] item, speak in
            guard let self, self.sessionActive else { return }
            let (id, generation, ordinal) = (item.id, item.generation, item.ordinal)
            self.panel.present(item: item, done: { [weak self] in
                self?.scheduler.complete(id, generation: generation, ordinal: ordinal)
            }, snooze: { [weak self] in
                self?.scheduler.snooze(id, generation: generation, ordinal: ordinal)
            })
            if speak { self.speech.speak(owner: id) }
        }
        scheduler.invalidate = { [weak self] id in
            self?.panel.hide(owner: id)
            self?.speech.stop(owner: id)
        }

        let workspace = NSWorkspace.shared.notificationCenter
        observe(workspace, NSWorkspace.didWakeNotification) { session in
            session.scheduler.note("Wake signal")
            session.scheduler.reconcile(recovery: true)
        }
        observe(workspace, NSWorkspace.sessionDidResignActiveNotification) { session in
            session.sessionActive = false
            session.scheduler.setSessionAvailable(false)
        }
        observe(workspace, NSWorkspace.sessionDidBecomeActiveNotification) { session in
            session.sessionActive = true
            session.scheduler.setSessionAvailable(true)
        }
        observe(.default, .NSSystemClockDidChange) { session in
            session.scheduler.note("System clock changed")
            session.scheduler.reconcile(recovery: true)
        }
        observe(.default, NSApplication.didBecomeActiveNotification) { session in
            session.reminders.updateAuthorization()
            session.login.refresh()
        }
        Task { @MainActor [weak self] in self?.scheduler.reconcile(recovery: true) }
    }

    private func observe(
        _ center: NotificationCenter, _ name: Notification.Name,
        action: @escaping @MainActor (FeasibilitySession) -> Void
    ) {
        observers.append(center.addObserver(forName: name, object: nil, queue: .main) { [weak self] _ in
            Task { @MainActor in
                if let self { action(self) }
            }
        })
    }
}

@main
@MainActor
struct FeasibilityApp: App {
    @NSApplicationDelegateAdaptor(AppDelegate.self) private var delegate
    @StateObject private var session = FeasibilitySession()

    var body: some Scene {
        Window("Brahm Feasibility", id: "diagnostics") {
            Dashboard(session: session, scheduler: session.scheduler, speech: session.speech,
                      reminders: session.reminders, login: session.login)
                .frame(minWidth: 650, minHeight: 480)
        }
        MenuBarExtra("Brahm Feasibility", systemImage: "bell.badge") {
            ProbeMenu(session: session, scheduler: session.scheduler)
        }
    }
}

private struct ProbeMenu: View {
    let session: FeasibilitySession
    @ObservedObject var scheduler: Scheduler
    @Environment(\.openWindow) private var openWindow

    var body: some View {
        Text(scheduler.paused ? "Assistant paused" : scheduler.status)
        Button("Schedule test reminder in 10 seconds") {
            scheduler.schedule(Date().addingTimeInterval(10))
        }
        Button("Speak sample reminder") { session.speech.speak() }
        Button("Open diagnostic window") {
            NSApp.activate(ignoringOtherApps: true)
            openWindow(id: "diagnostics")
        }
        Button("Focus visible reminder panel") { session.panel.focus() }
        Button(scheduler.paused ? "Resume test reminders" : "Pause test reminders") {
            scheduler.setPaused(!scheduler.paused)
        }
        Divider()
        Button("Quit Brahm Feasibility") { NSApp.terminate(nil) }
            .keyboardShortcut("q")
    }
}

private struct Dashboard: View {
    let session: FeasibilitySession
    @ObservedObject var scheduler: Scheduler
    @ObservedObject var speech: SpeechProbe
    @ObservedObject var reminders: RemindersProbe
    @ObservedObject var login: LoginProbe
    @State private var customTime = Date().addingTimeInterval(120)

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 16) {
                GroupBox("Environment") {
                    Text(ProcessInfo.processInfo.operatingSystemVersionString)
                    Text(Bundle.main.bundleIdentifier ?? "Unknown bundle identifier")
                }
                GroupBox("Speech synthesis") {
                    Picker("System voice", selection: $speech.voiceID) {
                        Text("System default").tag("")
                        if !speech.voiceID.isEmpty && !speech.voices.contains(where: { $0.identifier == speech.voiceID }) {
                            Text("Unavailable selection").tag(speech.voiceID)
                        }
                        ForEach(speech.voices, id: \.identifier) { voice in
                            Text("\(voice.name) (\(voice.language))").tag(voice.identifier)
                        }
                    }
                    Slider(value: $speech.rate, in: 0.1...0.65) { Text("Speaking rate") }
                    Slider(value: $speech.volume, in: 0...1) { Text("Volume") }
                    HStack {
                        Button("Speak sample") { speech.speak() }
                        Button("Stop") { speech.stop() }
                        Button("Queue three") {
                            for index in 1...3 { speech.speak("Sample \(index). \(SpeechProbe.sample)") }
                        }
                        Button("Refresh voices") { speech.reloadVoices() }
                    }
                    Text(speech.status)
                }
                GroupBox("Menu bar and floating panel") {
                    Text(scheduler.paused ? "Assistant paused" : scheduler.status)
                    Text("Close this window to test menu bar scheduling. Scheduled reminders open the panel.")
                    Button("Focus visible panel") { session.panel.focus() }
                }
                GroupBox("Scheduling, persistence and follow-ups") {
                    HStack {
                        ForEach([10, 30, 60], id: \.self) { seconds in
                            Button("In \(seconds)s") { scheduler.schedule(Date().addingTimeInterval(Double(seconds))) }
                        }
                        Button("Reconcile") { scheduler.reconcile(recovery: true) }
                    }
                    HStack {
                        DatePicker("Custom time", selection: $customTime)
                        Button("Schedule") { scheduler.schedule(customTime) }
                    }
                    Stepper(value: $scheduler.graceMinutes, in: 0...120, step: 1) {
                        Text("Catch-up window: \(Int(scheduler.graceMinutes)) min")
                    }
                    Text("Follow-up offsets: 10, 20 and 30 seconds")
                    ForEach(scheduler.items) { item in
                        HStack {
                            VStack(alignment: .leading) {
                                Text("\(item.title) · \(item.phase)")
                                Text(item.scheduledAt.formatted())
                                if let next = item.nextDeadline {
                                    Text("Next delivery: \(next.formatted())")
                                }
                                Text("\(item.attempts.count) claims · \(item.retriesClaimed) follow-up slots used")
                                ForEach(item.attempts) { attempt in
                                    Text("\(attempt.claimedAt.formatted(date: .omitted, time: .standard)) · \(attempt.outcome)")
                                        .foregroundStyle(.secondary)
                                }
                            }
                            Spacer()
                            if item.completedAt == nil {
                                Button("Done") { scheduler.complete(item.id, generation: item.generation, ordinal: item.ordinal) }
                            }
                            Button("Delete", role: .destructive) { scheduler.delete(item.id) }
                        }
                    }
                }
                GroupBox("Apple Reminders — read-only") {
                    Text(reminders.authorization + " · " + reminders.status)
                    HStack {
                        Button("Request access") { Task { await reminders.request() } }
                        Button("Fetch lists") { reminders.loadLists() }
                        Button("Refresh selected list") { reminders.refresh() }
                            .disabled(reminders.selectedList.isEmpty)
                    }
                    Picker("Owner-created test list", selection: $reminders.selectedList) {
                        Text("Select a list").tag("")
                        ForEach(reminders.lists, id: \.calendarIdentifier) { list in
                            Text(list.title).tag(list.calendarIdentifier)
                        }
                    }
                    ForEach(reminders.rows) { row in
                        VStack(alignment: .leading) {
                            Text("\(row.title) · \(row.list)")
                            Text("\(row.due) · \(row.complete ? "Completed" : "Open")")
                            Text("Recurrence: \(row.recurrence)")
                            Text("Local ID: \(row.id) · External ID: \(row.externalID)")
                                .textSelection(.enabled)
                        }
                    }
                }
                GroupBox("Launch at login") {
                    Text(login.status)
                    HStack {
                        Button("Enable") { login.setEnabled(true) }
                        Button("Disable") { login.setEnabled(false) }
                        Button("Refresh status") { login.refresh() }
                    }
                }
                GroupBox("Diagnostic events") {
                    ForEach(scheduler.events.indices, id: \.self) { index in
                        Text(scheduler.events[index])
                    }
                }
            }.padding(16).frame(maxWidth: .infinity, alignment: .leading)
        }
    }
}
