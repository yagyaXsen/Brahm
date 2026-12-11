import Foundation
import SwiftData

@Model
final class Occurrence {
    @Attribute(.unique) var id: UUID
    var title: String
    var scheduledAt: Date
    var nextDeadline: Date?
    var snoozedAt: Date?
    var completedAt: Date?
    var lastDeliveryAt: Date?
    var anchor: Date?
    var retriesClaimed = 0
    var phase = "Scheduled"
    var generation = 0
    var ordinal = 0
    @Relationship(deleteRule: .cascade) var attempts: [Attempt] = []

    init(title: String, due: Date) {
        id = UUID()
        self.title = title
        scheduledAt = due
        nextDeadline = due
    }

    var claimKey: String { "\(id.uuidString)/\(generation)/\(ordinal)" }
}

@Model
final class Attempt {
    @Attribute(.unique) var key: String
    var claimedAt: Date
    var presentedAt: Date?
    var outcome = "Claimed"

    init(key: String, at date: Date) {
        self.key = key
        claimedAt = date
    }
}

@MainActor
final class Scheduler: ObservableObject {
    @Published private(set) var items: [Occurrence] = []
    @Published private(set) var status = "Starting"
    @Published private(set) var paused = false
    @Published var graceMinutes = 30.0 {
        didSet { reconcile(recovery: true) }
    }
    @Published private(set) var events: [String] = []

    var deliver: ((Occurrence, Bool) -> Void)?
    var invalidate: ((UUID) -> Void)?
    private var sessionAvailable = true
    private var context: ModelContext?
    private var timer: Task<Void, Never>?
    private let now: () -> Date

    init(container suppliedContainer: ModelContainer? = nil, now: @escaping () -> Date = Date.init) {
        self.now = now
        do {
            let container: ModelContainer
            if let suppliedContainer {
                container = suppliedContainer
            } else if ProcessInfo.processInfo.environment["BRAHM_TEST_HOST"] == "1" {
                container = try ModelContainer(for: Occurrence.self, Attempt.self,
                                               configurations: ModelConfiguration(isStoredInMemoryOnly: true))
            } else {
                container = try ModelContainer(for: Occurrence.self, Attempt.self)
            }
            context = ModelContext(container)
            context?.autosaveEnabled = false
            try load()
            for attempt in items.flatMap(\.attempts) where attempt.outcome == "Claimed" {
                attempt.outcome = "Uncertain after restart"
            }
            try context?.save()
            status = "Store ready"
        } catch {
            context = nil
            status = "SwiftData unavailable (\((error as NSError).code)); existing data preserved"
        }
    }

    func note(_ message: String) {
        events.insert("\(now().formatted(date: .omitted, time: .standard))  \(message)", at: 0)
        if events.count > 50 { events.removeLast() }
    }

    private func load() throws {
        guard let context else { return }
        items = try context.fetch(FetchDescriptor<Occurrence>(
            sortBy: [SortDescriptor(\.scheduledAt)]
        ))
    }

    @discardableResult
    private func commit(_ change: (ModelContext) -> Void) -> Bool {
        guard let context else { return false }
        do {
            change(context)
            try context.save()
            try load()
            return true
        } catch {
            context.rollback()
            timer?.cancel()
            self.context = nil
            status = "SwiftData error (\((error as NSError).code)); delivery suspended until relaunch"
            note("Storage operation failed")
            return false
        }
    }

    func schedule(_ date: Date) {
        guard date > now() else { note("Choose a future deadline"); return }
        if commit({ $0.insert(Occurrence(title: "Coding practice", due: date)) }) {
            note("Test reminder saved")
            reconcile()
        }
    }

    func setPaused(_ value: Bool) {
        paused = value
        if value { items.forEach { invalidate?($0.id) } }
        note(value ? "Paused" : "Resumed")
        reconcile(recovery: !value)
    }

    func setSessionAvailable(_ available: Bool) {
        sessionAvailable = available
        if !available { items.forEach { invalidate?($0.id) } }
        note(available ? "Workspace session active" : "Workspace session inactive")
        reconcile(recovery: available)
    }

    func snooze(_ id: UUID, generation: Int, ordinal: Int) {
        guard let item = actionable(id, generation: generation, ordinal: ordinal) else { return }
        let due = DeliveryPolicy.snooze(now: now(), duration: 600)
        if commit({ _ in
            item.generation += 1
            item.ordinal = 0
            item.snoozedAt = due
            item.nextDeadline = due
            item.anchor = nil
            item.phase = "Snoozed"
        }) {
            invalidate?(id)
            note("Snoozed for 10 minutes")
            reconcile()
        }
    }

    func complete(_ id: UUID, generation: Int, ordinal: Int) {
        guard let item = actionable(id, generation: generation, ordinal: ordinal) else { return }
        if commit({ _ in
            item.completedAt = now()
            item.nextDeadline = nil
            item.phase = "Completed"
        }) {
            invalidate?(id)
            note("Completed; pending follow-ups cancelled")
            reconcile()
        }
    }

    func delete(_ id: UUID) {
        guard let item = items.first(where: { $0.id == id }) else { return }
        if commit({ $0.delete(item) }) {
            invalidate?(id)
            note("Local test reminder deleted")
            reconcile()
        }
    }

    private func actionable(_ id: UUID, generation: Int, ordinal: Int) -> Occurrence? {
        items.first {
            $0.id == id && $0.completedAt == nil && $0.generation == generation && $0.ordinal == ordinal
        }
    }

    func reconcile(recovery: Bool = false) {
        timer?.cancel()
        guard context != nil else { return }
        let instant = now()
        let pending = items.filter { $0.nextDeadline != nil }.sorted {
            ($0.nextDeadline ?? .distantFuture, $0.id.uuidString) <
            ($1.nextDeadline ?? .distantFuture, $1.id.uuidString)
        }
        var spoke = false
        for item in pending {
            let key = item.claimKey
            let alreadyClaimed = item.attempts.contains { $0.key == key }
            switch DeliveryPolicy.decide(
                now: instant, deadline: item.nextDeadline, catchUp: graceMinutes * 60,
                paused: paused || !sessionAvailable, finalized: item.completedAt != nil, alreadyClaimed: alreadyClaimed
            ) {
            case .expire:
                guard commit({ _ in
                    item.nextDeadline = nil
                    item.phase = item.lastDeliveryAt == nil || item.anchor == nil ? "Overdue" : "Follow-ups expired"
                }) else { return }
                note("Expired deadline retained in test list")
            case .claim:
                guard claim(item, key: key, time: instant, speak: !recovery || !spoke) else { return }
                spoke = true
            case .idle, .wait:
                continue
            }
        }
        guard !paused, sessionAvailable, let next = items.compactMap(\.nextDeadline).filter({ $0 > instant }).min() else { return }
        let delay = max(0, next.timeIntervalSince(now()))
        timer = Task { [weak self] in
            do {
                try await Task.sleep(for: .seconds(delay))
            } catch { return }
            guard let self else { return }
            self.reconcile(recovery: self.now().timeIntervalSince(next) > 2)
        }
    }

    private func claim(_ item: Occurrence, key: String, time: Date, speak: Bool) -> Bool {
        let attempt = Attempt(key: key, at: time)
        guard commit({ context in
            context.insert(attempt)
            item.attempts.append(attempt)
            if let anchor = item.anchor {
                item.retriesClaimed = max(item.retriesClaimed + 1, DeliveryPolicy.retryCount(anchor: anchor, through: time))
            } else {
                item.anchor = time
            }
            item.nextDeadline = DeliveryPolicy.followUp(
                anchor: item.anchor ?? time, retriesClaimed: item.retriesClaimed, now: time
            )
            item.ordinal += 1
            item.phase = "Awaiting response"
        }) else { return false }
        deliver?(item, speak)
        return commit({ _ in
            attempt.presentedAt = now()
            attempt.outcome = speak ? "Presented; speech requested" : "Presented silently during recovery"
            item.lastDeliveryAt = time
        })
    }
}
