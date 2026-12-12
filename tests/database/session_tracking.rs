use focustime::{
    database::{SessionMode, SessionStatus},
    session::SessionTracker,
};

#[test]
fn pause_and_resume_count_only_active_time_in_one_session() {
    let mut tracker = SessionTracker::default();
    let initial = tracker
        .start(SessionMode::Pomodoro, 1500, 0.0, 1_700_000_000)
        .unwrap();
    assert_eq!(initial.active_seconds, 0);
    let paused = tracker.pause(10.5, 1_700_000_011).unwrap();
    assert_eq!(paused.active_seconds, 10);
    assert!(tracker.checkpoint(90.0, 1_700_000_090).is_none());
    assert!(
        tracker
            .start(SessionMode::Pomodoro, 1500, 90.0, 1_700_000_090)
            .is_none()
    );
    let resumed = tracker.checkpoint(94.7, 1_700_000_095).unwrap();
    assert_eq!(resumed.key, initial.key);
    assert_eq!(resumed.active_seconds, 15);
    let interrupted = tracker.interrupt(94.7, 1_700_000_095).unwrap();
    assert_eq!(interrupted.active_seconds, 15);
    assert_eq!(interrupted.status, SessionStatus::Interrupted);
    assert!(tracker.interrupt(95.0, 1_700_000_095).is_none());
}

#[test]
fn completion_is_unique_and_next_start_gets_a_new_key() {
    let mut tracker = SessionTracker::default();
    let first = tracker
        .start(SessionMode::ShortBreak, 300, 0.0, 1_700_000_000)
        .unwrap();
    let completed = tracker.complete(301.0, 1_700_000_301).unwrap();
    assert_eq!(completed.active_seconds, 300);
    assert_eq!(completed.status, SessionStatus::Completed);
    assert!(tracker.complete(302.0, 1_700_000_302).is_none());
    let next = tracker
        .start(SessionMode::ShortBreak, 300, 303.0, 1_700_000_303)
        .unwrap();
    assert_ne!(first.key, next.key);
}

#[test]
fn zero_elapsed_interruption_is_marked_for_discard() {
    let mut tracker = SessionTracker::default();
    tracker.start(SessionMode::Pomodoro, 1500, 10.0, 1_700_000_000);
    let interrupted = tracker.interrupt(10.5, 1_700_000_001).unwrap();
    assert_eq!(interrupted.active_seconds, 0);
    assert!(!tracker.has_session());
}
