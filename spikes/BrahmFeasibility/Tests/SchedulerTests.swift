import Foundation
import SwiftData
import XCTest
@testable import BrahmFeasibility

final class SchedulerTests: XCTestCase {
    func testDueCatchUpAndDeduplication() {
        let due = Date(timeIntervalSince1970: 1_000)
        func decision(_ delta: TimeInterval, paused: Bool = false, claimed: Bool = false) -> DeliveryPolicy.Decision {
            DeliveryPolicy.decide(now: due.addingTimeInterval(delta), deadline: due,
                                  catchUp: 1_800, paused: paused, finalized: false, alreadyClaimed: claimed)
        }
        XCTAssertEqual(decision(-1), .wait(due))
        XCTAssertEqual(decision(0), .claim)
        XCTAssertEqual(decision(1_800), .claim)
        XCTAssertEqual(decision(1_801), .expire)
        XCTAssertEqual(decision(3, paused: true), .idle)
        XCTAssertEqual(decision(3, claimed: true), .idle)
        XCTAssertEqual(DeliveryPolicy.snooze(now: due, duration: 600), due.addingTimeInterval(600))
    }

    func testRetryOffsetsAreBoundedAndExpiredSlotsCoalesce() {
        let due = Date(timeIntervalSince1970: 1_000)
        XCTAssertEqual(DeliveryPolicy.followUp(anchor: due, retriesClaimed: 0, now: due), due.addingTimeInterval(10))
        XCTAssertEqual(DeliveryPolicy.retryCount(anchor: due, through: due.addingTimeInterval(25)), 2)
        XCTAssertEqual(DeliveryPolicy.followUp(anchor: due, retriesClaimed: 2, now: due.addingTimeInterval(25)),
                       due.addingTimeInterval(30))
        XCTAssertNil(DeliveryPolicy.followUp(anchor: due, retriesClaimed: 3, now: due))
    }

    @MainActor
    func testPersistedClaimCompletionAndRepeatedReconciliation() async throws {
        let config = ModelConfiguration(isStoredInMemoryOnly: true)
        let store = try ModelContainer(for: Occurrence.self, Attempt.self, configurations: config)
        var instant = Date(timeIntervalSince1970: 1_000)
        var delivered = 0
        let first = Scheduler(container: store, now: { instant })
        first.deliver = { _, _ in delivered += 1 }
        first.schedule(instant.addingTimeInterval(10))
        instant.addTimeInterval(10)
        first.reconcile()
        first.reconcile()
        XCTAssertEqual(delivered, 1)
        let reopened = Scheduler(container: store, now: { instant })
        reopened.deliver = { _, _ in delivered += 1 }
        reopened.reconcile(recovery: true)
        let item = try XCTUnwrap(reopened.items.first)
        XCTAssertEqual(item.attempts.count, 1)
        reopened.complete(item.id, generation: item.generation, ordinal: item.ordinal)
        instant.addTimeInterval(30)
        reopened.reconcile()
        XCTAssertEqual(delivered, 1)
        XCTAssertNotNil(reopened.items.first?.completedAt)
        XCTAssertNil(reopened.items.first?.nextDeadline)
    }

    @MainActor
    func testUncertainClaimIsNotReplayedAfterReopen() async throws {
        let store = try ModelContainer(for: Occurrence.self, Attempt.self,
                                       configurations: ModelConfiguration(isStoredInMemoryOnly: true))
        let instant = Date(timeIntervalSince1970: 1_000)
        let context = ModelContext(store)
        let item = Occurrence(title: "Sample", due: instant)
        let attempt = Attempt(key: item.claimKey, at: instant)
        context.insert(item)
        context.insert(attempt)
        item.attempts.append(attempt)
        try context.save()
        let reopened = Scheduler(container: store, now: { instant })
        var deliveries = 0
        reopened.deliver = { _, _ in deliveries += 1 }
        reopened.reconcile(recovery: true)
        XCTAssertEqual(deliveries, 0)
        XCTAssertEqual(reopened.items.first?.attempts.first?.outcome, "Uncertain after restart")
    }
}
