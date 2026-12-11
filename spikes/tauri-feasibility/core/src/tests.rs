use super::*;
use std::{cell::Cell, rc::Rc};

#[derive(Clone)]
struct Time(Rc<Cell<i64>>);
impl Time {
    fn new() -> Self {
        Self(Rc::new(Cell::new(1000)))
    }

    fn at(&self, timestamp: i64) {
        self.0.set(timestamp);
    }
}
impl Clock for Time {
    fn now(&self) -> i64 {
        self.0.get()
    }
}

#[test]
fn deadlines_and_followups_are_bounded_and_deduplicated() {
    let time = Time::new();
    let mut store = Store::open(":memory:", time.clone()).unwrap();
    store.create("Sample", 10).unwrap();
    assert!(store.reconcile().unwrap().is_empty());
    for (retries, timestamp) in [1010, 1310, 1910, 2810].into_iter().enumerate() {
        time.at(timestamp);
        let claims = store.reconcile().unwrap();
        assert_eq!(claims.len(), 1);
        assert_eq!(claims[0].retries, retries);
        assert!(store.reconcile().unwrap().is_empty());
    }
    time.at(3000);
    assert!(store.reconcile().unwrap().is_empty());
    assert_eq!(store.next_wait_seconds().unwrap(), 60);
}

#[test]
fn snooze_and_completion_reject_stale_actions() {
    let time = Time::new();
    let mut store = Store::open(":memory:", time.clone()).unwrap();
    let id = store.create("Sample", 10).unwrap();
    time.at(1010);
    let first = store.reconcile().unwrap().pop().unwrap();
    store.snooze(id, first.revision).unwrap();
    assert!(matches!(
        store.complete(id, first.revision),
        Err(Error::StaleRevision)
    ));
    time.at(1310);
    assert!(store.reconcile().unwrap().is_empty());
    time.at(1610);
    let snoozed = store.reconcile().unwrap().pop().unwrap();
    store.complete(id, snoozed.revision).unwrap();
    assert!(store.awaiting(id, snoozed.revision).unwrap().is_none());
    time.at(1910);
    assert!(store.reconcile().unwrap().is_empty());
}

#[test]
fn simulated_resume_coalesces_and_expires() {
    let time = Time::new();
    let mut store = Store::open(":memory:", time.clone()).unwrap();
    store.create("Catch up", 10).unwrap();
    time.at(1010);
    store.reconcile().unwrap();
    store.create("Expired", 2).unwrap();
    time.at(2010);
    let claims = store.reconcile().unwrap();
    assert_eq!(claims.len(), 2);
    assert_eq!(claims[0].title, "Expired");
    assert_eq!(claims[1].retries, 2);
    store.create("Older", 2).unwrap();
    time.at(4000);
    assert!(store.reconcile().unwrap().is_empty());
    assert!(store
        .list()
        .unwrap()
        .iter()
        .all(|reminder| reminder.state == "overdue"));
}

#[test]
fn sqlite_reopen_preserves_claim_and_deadline() {
    let time = Time::new();
    let folder = std::env::temp_dir().join(format!(
        "brahm-core-test-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir(&folder).unwrap();
    let path = folder.join("probe.sqlite");
    {
        let mut store = Store::open(&path, time.clone()).unwrap();
        let id = store.create("Persisted", 10).unwrap();
        time.at(1010);
        assert_eq!(store.reconcile().unwrap()[0].id, id);
    }
    {
        let mut reopened = Store::open(&path, time).unwrap();
        assert!(reopened.reconcile().unwrap().is_empty());
        assert_eq!(reopened.list().unwrap()[0].next_at, Some(1310));
    }
    std::fs::remove_dir_all(folder).unwrap();
}

#[test]
fn mock_speech_is_cancellable_without_producing_audio() {
    #[derive(Default)]
    struct Mock(Option<String>);
    impl SpeechService for Mock {
        type Error = ();
        fn voices(&self) -> std::result::Result<Vec<Voice>, ()> {
            Ok(vec![Voice {
                id: "mock".into(),
                language: "en".into(),
            }])
        }
        fn speak(&mut self, utterance: Utterance<'_>) -> std::result::Result<(), ()> {
            self.0 = Some(utterance.text.into());
            Ok(())
        }
        fn cancel(&mut self) -> std::result::Result<(), ()> {
            self.0 = None;
            Ok(())
        }
        fn status(&self) -> SpeechStatus {
            if self.0.is_some() {
                SpeechStatus::Speaking
            } else {
                SpeechStatus::Idle
            }
        }
    }
    let mut speech = Mock::default();
    assert_eq!(speech.voices().unwrap()[0].id, "mock");
    speech
        .speak(Utterance {
            text: "Sample",
            voice: None,
            rate: 1.,
            volume: 1.,
        })
        .unwrap();
    assert_eq!(speech.status(), SpeechStatus::Speaking);
    speech.cancel().unwrap();
    assert_eq!(speech.status(), SpeechStatus::Idle);
}

#[test]
fn simultaneous_deadlines_are_claimed_once_in_order() {
    // A 30-second interval across the US spring clock change uses elapsed Unix time.
    let time = Time::new();
    time.at(1_772_953_185);
    let mut store = Store::open(":memory:", time.clone()).unwrap();
    let first = store.create("First", 30).unwrap();
    let second = store.create("Second", 30).unwrap();
    time.at(1_772_953_214);
    assert!(store.reconcile().unwrap().is_empty());
    time.at(1_772_953_215);
    let claims = store.reconcile().unwrap();
    assert_eq!(
        claims.iter().map(|item| item.id).collect::<Vec<_>>(),
        [first, second]
    );
    assert!(store.reconcile().unwrap().is_empty());

    store.complete(first, claims[0].revision).unwrap();
    time.at(1_772_953_515);
    let followups = store.reconcile().unwrap();
    assert_eq!(followups.len(), 1);
    assert_eq!(followups[0].id, second);
}

#[test]
fn voice_delay_replaces_followup_and_rejects_replayed_revision() {
    let time = Time::new();
    let mut store = Store::open(":memory:", time.clone()).unwrap();
    let id = store.create("Voice test", 30).unwrap();
    time.at(1030);
    let claim = store.reconcile().unwrap().pop().unwrap();
    assert!(matches!(
        store.postpone(id, claim.revision, 0),
        Err(Error::InvalidInput)
    ));
    store.postpone(id, claim.revision, 30).unwrap();
    assert!(matches!(
        store.postpone(id, claim.revision, 30),
        Err(Error::StaleRevision)
    ));
    assert_eq!(store.list().unwrap()[0].next_at, Some(2830));
    time.at(1330);
    assert!(store.reconcile().unwrap().is_empty());
    time.at(2830);
    let next = store.reconcile().unwrap().pop().unwrap();
    assert_eq!(next.due, 2830);
    store.skip(id, next.revision).unwrap();
    let item = store.list().unwrap().pop().unwrap();
    assert_eq!(item.state, "skipped");
    assert_eq!(item.next_at, None);
}

#[test]
fn upgrades_legacy_database_before_voice_actions() {
    let time = Time::new();
    let path = std::env::temp_dir().join(format!("brahm-legacy-{}.sqlite", std::process::id()));
    {
        let db = Connection::open(&path).unwrap();
        db.execute_batch(include_str!("migration.sql")).unwrap();
        db.execute(
            "INSERT INTO reminder (title, due, next_at) VALUES ('Legacy', 1000, 1000)",
            [],
        )
        .unwrap();
    }
    {
        let mut store = Store::open(&path, time.clone()).unwrap();
        let claim = store.reconcile().unwrap().pop().unwrap();
        store.acknowledge(claim.id, claim.revision).unwrap();
    }
    let mut reopened = Store::open(&path, time).unwrap();
    let item = &reopened.list().unwrap()[0];
    assert_eq!(item.next_at, None);
    assert_eq!(item.state, "acknowledged");
    assert!(reopened.reconcile().unwrap().is_empty());
    drop(reopened);
    std::fs::remove_file(path).unwrap();
}
