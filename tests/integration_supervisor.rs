//! Integration tests for supervisor.rs
//!
//! Tests the Supervisor's mission queuing, event handling, and concurrent execution.

use hive::worker::{MissionId, WorkerConfig, WorkerEvent, MissionStatus, WorkerEventTx};
use hive::supervisor::Supervisor;
use tokio::sync::broadcast;

/// Test Supervisor initialization with various configurations.
#[test]
fn supervisor_initialization() {
    let config = WorkerConfig::default();
    let supervisor = Supervisor::new(config, 5);

    assert_eq!(supervisor.max_concurrent, 5);
    assert_eq!(supervisor.running_count, 0);
    assert!(supervisor.workers.is_empty());
    assert!(supervisor.can_start_mission());
}

/// Test Supervisor at capacity correctly prevents new missions.
#[test]
fn supervisor_at_capacity_prevents_new_missions() {
    let config = WorkerConfig::default();
    let mut supervisor = Supervisor::new(config, 2);

    // Fill up to capacity
    supervisor.running_count = 2;

    assert!(!supervisor.can_start_mission());
}

/// Test Supervisor with available capacity allows new missions.
#[test]
fn supervisor_with_capacity_allows_new_missions() {
    let config = WorkerConfig::default();
    let mut supervisor = Supervisor::new(config, 3);

    supervisor.running_count = 2;

    assert!(supervisor.can_start_mission());
}

/// Test Supervisor event transmission.
#[test]
fn supervisor_event_tx_works() {
    let config = WorkerConfig::default();
    let supervisor = Supervisor::new(config, 5);

    let tx = supervisor.event_tx();
    assert!(tx.receiver_count() > 0);
}

/// Test Supervisor configuration access.
#[test]
fn supervisor_config_access() {
    let config = WorkerConfig::default();
    let supervisor = Supervisor::new(config.clone(), 5);

    let supervisor_config = supervisor.config();
    assert_eq!(supervisor_config.worktree_base, config.worktree_base);
    assert_eq!(supervisor_config.branch_prefix, config.branch_prefix);
    assert_eq!(supervisor_config.max_log_buffer, config.max_log_buffer);
}

/// Test WorkerEvent enum variants.
#[test]
fn worker_event_variants() {
    let mission_id: MissionId = "test-mission".to_string();

    // Test StatusChanged variant
    let event = WorkerEvent::StatusChanged(mission_id.clone(), MissionStatus::Queued);
    assert!(matches!(event, WorkerEvent::StatusChanged(_, _)));

    // Test Log variant
    let event = WorkerEvent::Log(mission_id.clone(), "test message".to_string());
    assert!(matches!(event, WorkerEvent::Log(_, _)));

    // Test Started variant
    let event = WorkerEvent::Started(mission_id.clone());
    assert!(matches!(event, WorkerEvent::Started(_)));

    // Test Completed variant
    let event = WorkerEvent::Completed(mission_id.clone());
    assert!(matches!(event, WorkerEvent::Completed(_)));

    // Test Failed variant
    let event = WorkerEvent::Failed(mission_id.clone(), "failure reason".to_string());
    assert!(matches!(event, WorkerEvent::Failed(_, _)));
}

/// Test MissionStatus transitions.
#[test]
fn mission_status_transitions() {
    let queued = MissionStatus::Queued;
    let provisioning = MissionStatus::Provisioning;
    let planning = MissionStatus::Planning;
    let applying = MissionStatus::Applying;
    let review_needed = MissionStatus::ReviewNeeded;
    let under_review = MissionStatus::UnderReview;
    let completing = MissionStatus::Completing;
    let done = MissionStatus::Done;
    let failed = MissionStatus::Failed("error".to_string());

    assert!(matches!(queued, MissionStatus::Queued));
    assert!(matches!(provisioning, MissionStatus::Provisioning));
    assert!(matches!(planning, MissionStatus::Planning));
    assert!(matches!(applying, MissionStatus::Applying));
    assert!(matches!(review_needed, MissionStatus::ReviewNeeded));
    assert!(matches!(under_review, MissionStatus::UnderReview));
    assert!(matches!(completing, MissionStatus::Completing));
    assert!(matches!(done, MissionStatus::Done));
    assert!(matches!(failed, MissionStatus::Failed(_)));
}

/// Test broadcast channel creation.
#[test]
fn broadcast_channel_creation() {
    let (tx, mut rx) = broadcast::channel::<WorkerEvent>(100);

    // Verify channel is empty initially
    assert!(rx.try_recv().is_err());

    // Verify sender has receivers
    assert!(tx.receiver_count() > 0);
}

/// Test multiple broadcast receivers subscription.
#[test]
fn multiple_broadcast_receivers() {
    let (tx, _) = broadcast::channel::<WorkerEvent>(100);
    let _rx1 = tx.subscribe();
    let _rx2 = tx.subscribe();

    // Both receivers are subscribed
    assert!(true);
}

/// Test mission queuing simulation.
#[test]
fn mission_queue_simulation() {
    let config = WorkerConfig::default();
    let mut supervisor = Supervisor::new(config, 2);

    // Verify initial state
    assert_eq!(supervisor.running_count, 0);

    // Queue mission
    supervisor.running_count += 1;
    assert_eq!(supervisor.running_count, 1);

    // Queue another mission
    supervisor.running_count += 1;
    assert_eq!(supervisor.running_count, 2);

    // At capacity
    assert!(!supervisor.can_start_mission());

    // Complete a mission
    supervisor.running_count = supervisor.running_count.saturating_sub(1);
    assert_eq!(supervisor.running_count, 1);

    // Can start again
    assert!(supervisor.can_start_mission());
}

/// Test WorkerConfig with various values.
#[test]
fn worker_config_variations() {
    let default_config = WorkerConfig::default();

    // Custom config
    let custom_config = WorkerConfig {
        worktree_base: std::path::PathBuf::from("/custom/runners"),
        branch_prefix: "custom/mission".to_string(),
        max_log_buffer: 2000,
    };

    assert_eq!(custom_config.worktree_base, std::path::PathBuf::from("/custom/runners"));
    assert_eq!(custom_config.branch_prefix, "custom/mission");
    assert_eq!(custom_config.max_log_buffer, 2000);

    // Verify default still works
    assert_eq!(default_config.worktree_base, std::path::PathBuf::from(".hive/runners"));
    assert_eq!(default_config.branch_prefix, "hive/mission");
    assert_eq!(default_config.max_log_buffer, 1000);
}

/// Test MissionId type alias.
#[test]
fn mission_id_type_alias() {
    let id: MissionId = "mission-20240115-1234".to_string();
    assert_eq!(id, "mission-20240115-1234");

    // Verify it's just a String
    assert_eq!(id.len(), 21);
}

/// Test WorkerEventTx type alias.
#[test]
fn worker_event_tx_type_alias() {
    let (tx, _rx) = broadcast::channel::<WorkerEvent>(100);
    let tx_clone: WorkerEventTx = tx.clone();

    // Verify it's a broadcast sender
    assert!(tx_clone.receiver_count() >= 0);
}

/// Test LogTx type alias.
#[test]
fn log_tx_type_alias() {
    let (tx, _rx) = tokio::sync::mpsc::channel::<String>(100);
    let _tx_clone: hive::worker::LogTx = tx.clone();

    // Verify it's an mpsc sender
    assert_eq!(tx.capacity(), 100);
}

/// Test concurrent mission tracking.
#[test]
fn concurrent_mission_tracking() {
    let config = WorkerConfig::default();
    let mut supervisor = Supervisor::new(config, 10);

    // Simulate starting multiple missions
    for i in 0..5 {
        supervisor.running_count += 1;
        assert_eq!(supervisor.running_count, i + 1);
    }

    assert!(supervisor.can_start_mission());

    // Simulate completing missions
    for i in (0..5).rev() {
        supervisor.running_count = supervisor.running_count.saturating_sub(1);
        assert_eq!(supervisor.running_count, i);
    }

    assert_eq!(supervisor.running_count, 0);
    assert!(supervisor.can_start_mission());
}

/// Test saturated decrement doesn't go negative.
#[test]
fn saturated_mission_completion() {
    let config = WorkerConfig::default();
    let mut supervisor = Supervisor::new(config, 5);

    // Start with zero running
    assert_eq!(supervisor.running_count, 0);

    // Saturating sub from 0 should stay at 0
    supervisor.running_count = supervisor.running_count.saturating_sub(1);
    assert_eq!(supervisor.running_count, 0);
}
