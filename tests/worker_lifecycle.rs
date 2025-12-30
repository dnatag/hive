//! Integration tests for Worker lifecycle state transitions.
//!
//! Tests verify the Worker transitions through all lifecycle states:
//! Queued → Provisioning → Planning → Applying → ReviewNeeded → Completing → Done
//! including error handling and cleanup scenarios.

use hive::worker::{MissionStatus, Worker, WorkerConfig};
use std::path::PathBuf;
use tokio::sync::broadcast;

/// Test that Worker starts in Queued state.
#[tokio::test]
async fn worker_starts_in_queued_state() {
    let (event_tx, _) = broadcast::channel(100);
    let config = WorkerConfig::default();

    let worker = Worker::new("test-mission".to_string(), config, event_tx);

    assert_eq!(*worker.status(), MissionStatus::Queued);
    assert_eq!(worker.id(), "test-mission");
    assert!(worker.worktree_path().is_none());
}

/// Test that status transitions from Provisioning to Planning.
#[tokio::test]
async fn status_transitions_from_provisioning_to_planning() {
    let (event_tx, _) = broadcast::channel(100);
    let config = WorkerConfig::default();

    let mut worker = Worker::new("test-mission".to_string(), config, event_tx.clone());

    // Verify initial state
    assert_eq!(*worker.status(), MissionStatus::Queued);

    // Simulate state transitions by calling methods directly
    worker.set_status(MissionStatus::Provisioning).await;
    assert_eq!(*worker.status(), MissionStatus::Provisioning);

    worker.set_status(MissionStatus::Planning).await;
    assert_eq!(*worker.status(), MissionStatus::Planning);
}

/// Test full successful lifecycle state sequence.
#[tokio::test]
async fn successful_lifecycle_state_sequence() {
    let (event_tx, _) = broadcast::channel(100);
    let config = WorkerConfig::default();

    let mut worker = Worker::new("test-mission".to_string(), config, event_tx.clone());

    // Simulate successful lifecycle state transitions
    worker.set_status(MissionStatus::Provisioning).await;
    assert_eq!(*worker.status(), MissionStatus::Provisioning);

    worker.set_status(MissionStatus::Planning).await;
    assert_eq!(*worker.status(), MissionStatus::Planning);

    worker.set_status(MissionStatus::Applying).await;
    assert_eq!(*worker.status(), MissionStatus::Applying);

    worker.set_status(MissionStatus::ReviewNeeded).await;
    assert_eq!(*worker.status(), MissionStatus::ReviewNeeded);

    worker.set_status(MissionStatus::Completing).await;
    assert_eq!(*worker.status(), MissionStatus::Completing);

    worker.set_status(MissionStatus::Done).await;
    assert_eq!(*worker.status(), MissionStatus::Done);
}

/// Test all mission status variants exist and can be compared.
#[test]
fn all_mission_status_variants_exist() {
    // Verify all variants exist
    let _ = MissionStatus::Queued;
    let _ = MissionStatus::Provisioning;
    let _ = MissionStatus::Planning;
    let _ = MissionStatus::Applying;
    let _ = MissionStatus::ReviewNeeded;
    let _ = MissionStatus::UnderReview;
    let _ = MissionStatus::Completing;
    let _ = MissionStatus::Done;
    let _ = MissionStatus::Failed("test error".to_string());

    // Verify equality works
    assert_eq!(MissionStatus::Queued, MissionStatus::Queued);
    assert_eq!(MissionStatus::Provisioning, MissionStatus::Provisioning);
    assert_eq!(MissionStatus::Planning, MissionStatus::Planning);
    assert_eq!(MissionStatus::Applying, MissionStatus::Applying);
    assert_eq!(MissionStatus::ReviewNeeded, MissionStatus::ReviewNeeded);
    assert_eq!(MissionStatus::UnderReview, MissionStatus::UnderReview);
    assert_eq!(MissionStatus::Completing, MissionStatus::Completing);
    assert_eq!(MissionStatus::Done, MissionStatus::Done);

    // Verify Failed contains message
    let failed = MissionStatus::Failed("error".to_string());
    assert!(matches!(failed, MissionStatus::Failed(msg) if msg == "error"));
}

/// Test WorkerEvent variants can be constructed.
#[test]
fn worker_event_variants_are_constructible() {
    use hive::worker::WorkerEvent;

    let _ = WorkerEvent::StatusChanged("id".to_string(), MissionStatus::Queued);
    let _ = WorkerEvent::Log("id".to_string(), "message".to_string());
    let _ = WorkerEvent::Started("id".to_string());
    let _ = WorkerEvent::Completed("id".to_string());
    let _ = WorkerEvent::Failed("id".to_string(), "reason".to_string());
}

/// Test worker new factory method creates valid worker.
#[tokio::test]
async fn worker_new_factory_creates_valid_worker() {
    let (event_tx, _) = broadcast::channel(100);
    let config = WorkerConfig::default();

    let worker = Worker::new("factory-test".to_string(), config, event_tx);

    assert_eq!(worker.id(), "factory-test");
    assert_eq!(*worker.status(), MissionStatus::Queued);
    assert!(worker.worktree_path().is_none());
}

/// Test status transition through all lifecycle phases.
#[tokio::test]
async fn full_status_transition_sequence() {
    let (event_tx, _) = broadcast::channel(100);
    let config = WorkerConfig::default();

    let mut worker = Worker::new("full-sequence-test".to_string(), config, event_tx);

    // Execute full transition sequence
    let states = [
        MissionStatus::Provisioning,
        MissionStatus::Planning,
        MissionStatus::Applying,
        MissionStatus::ReviewNeeded,
        MissionStatus::Completing,
        MissionStatus::Done,
    ];

    for expected_state in &states {
        worker.set_status(expected_state.clone()).await;
        assert_eq!(*worker.status(), *expected_state);
    }
}

/// Test that failed status contains error message.
#[tokio::test]
async fn failed_status_contains_message() {
    let (event_tx, _) = broadcast::channel(100);
    let config = WorkerConfig::default();

    let mut worker = Worker::new("failed-test".to_string(), config, event_tx);

    let error_msg = "Test failure message".to_string();
    worker.set_status(MissionStatus::Failed(error_msg.clone())).await;

    match &worker.status() {
        MissionStatus::Failed(msg) => {
            assert_eq!(msg.clone(), error_msg);
        }
        _ => panic!("Expected Failed status"),
    }
}

/// Test worker log method exists and can be called.
#[tokio::test]
async fn worker_log_method_exists() {
    let (event_tx, _) = broadcast::channel(100);
    let config = WorkerConfig::default();

    let worker = Worker::new("log-test".to_string(), config, event_tx);

    // Verify the log method exists and can be called (doesn't panic)
    let log_message = "Test log message".to_string();
    worker.log(log_message).await;
}

/// Test worker id accessor returns correct value.
#[tokio::test]
async fn worker_id_accessors_returns_correct_value() {
    let (event_tx, _) = broadcast::channel(100);
    let config = WorkerConfig::default();

    let worker = Worker::new("unique-id-123".to_string(), config, event_tx);

    assert_eq!(worker.id(), "unique-id-123");
}

/// Test worker status accessor returns reference.
#[tokio::test]
async fn worker_status_accessors_returns_reference() {
    let (event_tx, _) = broadcast::channel(100);
    let config = WorkerConfig::default();

    let worker = Worker::new("status-test".to_string(), config, event_tx);

    let status_ref = worker.status();
    assert_eq!(*status_ref, MissionStatus::Queued);
}

/// Test WorkerConfig default values.
#[test]
fn worker_config_default_values() {
    let config = WorkerConfig::default();
    assert_eq!(config.worktree_base, PathBuf::from(".hive/runners"));
    assert_eq!(config.branch_prefix, "hive/mission");
    assert_eq!(config.max_log_buffer, 1000);
}

/// Test multiple workers can be created with different IDs.
#[tokio::test]
async fn multiple_workers_with_different_ids() {
    let (event_tx1, _) = broadcast::channel(100);
    let (event_tx2, _) = broadcast::channel(100);
    let config = WorkerConfig::default();

    let worker1 = Worker::new("mission-1".to_string(), config.clone(), event_tx1);
    let worker2 = Worker::new("mission-2".to_string(), config.clone(), event_tx2);

    assert_eq!(worker1.id(), "mission-1");
    assert_eq!(worker2.id(), "mission-2");
    assert_ne!(worker1.id(), worker2.id());
}

/// Test UnderReview status state.
#[tokio::test]
async fn under_review_status_is_valid_state() {
    let (event_tx, _) = broadcast::channel(100);
    let config = WorkerConfig::default();

    let mut worker = Worker::new("review-test".to_string(), config, event_tx);

    // Transition to UnderReview state
    worker.set_status(MissionStatus::ReviewNeeded).await;
    assert_eq!(*worker.status(), MissionStatus::ReviewNeeded);

    // Manually set to UnderReview (simulating human review mode)
    worker.set_status(MissionStatus::UnderReview).await;
    assert_eq!(*worker.status(), MissionStatus::UnderReview);
}

/// Test that status transitions preserve state machine invariants.
#[tokio::test]
async fn status_transitions_preserve_state_invariants() {
    let (event_tx, _) = broadcast::channel(100);
    let config = WorkerConfig::default();

    let mut worker = Worker::new("invariant-test".to_string(), config, event_tx);

    // Verify initial state
    assert_eq!(*worker.status(), MissionStatus::Queued);

    // After any set_status, status should match
    worker.set_status(MissionStatus::Provisioning).await;
    assert!(matches!(*worker.status(), MissionStatus::Provisioning));

    worker.set_status(MissionStatus::Planning).await;
    assert!(matches!(*worker.status(), MissionStatus::Planning));

    worker.set_status(MissionStatus::Applying).await;
    assert!(matches!(*worker.status(), MissionStatus::Applying));

    worker.set_status(MissionStatus::ReviewNeeded).await;
    assert!(matches!(*worker.status(), MissionStatus::ReviewNeeded));

    worker.set_status(MissionStatus::Completing).await;
    assert!(matches!(*worker.status(), MissionStatus::Completing));

    worker.set_status(MissionStatus::Done).await;
    assert!(matches!(*worker.status(), MissionStatus::Done));
}
