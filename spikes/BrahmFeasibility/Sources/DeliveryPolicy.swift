import Foundation

enum DeliveryPolicy {
    static let offsets: [TimeInterval] = [10, 20, 30]

    enum Decision: Equatable {
        case wait(Date), claim, expire, idle
    }

    static func decide(
        now: Date, deadline: Date?, catchUp: TimeInterval,
        paused: Bool, finalized: Bool, alreadyClaimed: Bool
    ) -> Decision {
        guard !finalized, !alreadyClaimed, let deadline else { return .idle }
        if deadline > now { return .wait(deadline) }
        if now.timeIntervalSince(deadline) > catchUp { return .expire }
        return paused ? .idle : .claim
    }

    static func snooze(now: Date, duration: TimeInterval) -> Date {
        now.addingTimeInterval(duration)
    }

    static func followUp(anchor: Date, retriesClaimed: Int, now: Date) -> Date? {
        guard offsets.indices.contains(retriesClaimed) else { return nil }
        // Coalesce elapsed offsets into a single next deadline.
        return offsets.dropFirst(retriesClaimed)
            .map { anchor.addingTimeInterval($0) }
            .first { $0 >= now }
    }

    static func retryCount(anchor: Date, through now: Date) -> Int {
        offsets.filter { anchor.addingTimeInterval($0) <= now }.count
    }
}
