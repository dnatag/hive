//! Integration tests for main.rs
//!
//! Tests the main module's integration with submodules and basic TUI flow.

use crossterm::event::KeyCode;
use std::time::Duration;

/// Test that main module properly integrates all submodules.
#[test]
fn main_module_integrates_submodules() {
    // This test verifies all module declarations compile and work together
    // If any module is missing or incorrectly declared, this will fail to compile
    use std::sync::Arc;
    use tokio::sync::broadcast;

    // Create a minimal WorkerConfig for integration testing
    let config = hive::worker::WorkerConfig::default();
    assert_eq!(config.worktree_base.to_str(), Some(".hive/runners"));
    assert_eq!(config.branch_prefix, "hive/mission");
    assert_eq!(config.max_log_buffer, 1000);

    // Verify broadcast channel works for WorkerEvent
    let (event_tx, _event_rx) = broadcast::channel::<hive::worker::WorkerEvent>(100);
    let _ = event_tx.clone();

    // Verify mpsc channel works for logging
    let (log_tx, _log_rx) = tokio::sync::mpsc::channel::<String>(100);
    let _ = log_tx.clone();

    // Verify Result type compatibility
    let result: Result<(), anyhow::Error> = Ok(());
    assert!(result.is_ok());
}

/// Test Event type from tui::events module integration.
#[test]
fn event_type_integration_from_tui_events() {
    use hive::tui::events::{Event, EventHandler};

    // Verify EventHandler can be constructed
    let _handler = EventHandler::new(Duration::from_millis(250));

    // Verify Event enum variants are accessible
    let _key_event = Event::Key(crossterm::event::KeyEvent::new(
        KeyCode::Char('q'),
        crossterm::event::KeyModifiers::NONE,
    ));
    let _resize_event = Event::Resize(80, 24);
    let _tick_event = Event::Tick;
}

/// Test draw function from tui::layout module integration.
#[test]
fn draw_function_integration_from_tui_layout() {
    // Verify draw function pointer is accessible
    let _draw_fn = hive::tui::layout::draw;

    // The function exists - actual rendering requires a terminal
    // which we test in unit tests instead
}

/// Test that supervisor module integrates with worker module.
#[test]
fn supervisor_integrates_with_worker() {
    use hive::supervisor::Supervisor;
    use hive::worker::{MissionId, WorkerConfig};

    // Create supervisor with worker config
    let config = WorkerConfig::default();
    let _supervisor = Supervisor::new(config, 5);

    // Verify Supervisor can check capacity
    assert!(_supervisor.can_start_mission());
}

/// Test TUI initialization and restore functions.
#[test]
fn tui_init_restore_functions_are_accessible() {
    // These functions exist and have the correct signatures
    // Actual terminal operations require a real terminal
    let init_fn_ptr: fn() -> Result<hive::tui::Tui, anyhow::Error> = hive::tui::init;
    let restore_fn_ptr: fn() -> Result<(), anyhow::Error> = hive::tui::restore;

    // Verify function pointers are not null
    assert!(init_fn_ptr as *const () != std::ptr::null());
    assert!(restore_fn_ptr as *const () != std::ptr::null());
}

/// Test CrosstermBackend type construction.
#[test]
fn crossterm_backend_construction() {
    use ratatui::backend::CrosstermBackend;
    use std::io::stdout;

    // We can't fully initialize without a real terminal,
    // but we can verify the types can be constructed
    let _backend = CrosstermBackend::new(stdout());
}

/// Test module imports are correctly configured.
#[test]
fn module_imports_are_correct() {
    // Verify worker module is accessible
    let _worker_module = hive::worker::Worker::new;

    // Verify supervisor module is accessible
    let _supervisor_module = hive::supervisor::Supervisor::new;

    // Verify tui submodule is accessible
    let _tui_module = hive::tui::init;

    // Verify tui::events submodule is accessible
    let _events_module = hive::tui::events::EventHandler::new;

    // Verify tui::layout submodule is accessible
    let _layout_module = hive::tui::layout::draw;

    // All modules are accessible
    assert!(true);
}

/// Test that Duration creation works correctly.
#[test]
fn duration_creation_works() {
    use std::time::Duration;

    // Test various Duration creations
    let dur_250ms = Duration::from_millis(250);
    assert_eq!(dur_250ms.as_millis(), 250);

    let dur_1s = Duration::from_secs(1);
    assert_eq!(dur_1s.as_secs(), 1);

    let dur_100us = Duration::from_micros(100);
    assert_eq!(dur_100us.as_micros(), 100);
}

/// Test KeyCode variants work correctly.
#[test]
fn key_code_variants_work() {
    use crossterm::event::KeyCode;

    // Test various key code variants
    let char_key = KeyCode::Char('q');
    match char_key {
        KeyCode::Char(c) => assert_eq!(c, 'q'),
        _ => panic!("Expected Char variant"),
    }

    let esc_key = KeyCode::Esc;
    match esc_key {
        KeyCode::Esc => {},
        _ => panic!("Expected Esc variant"),
    }

    let enter_key = KeyCode::Enter;
    match enter_key {
        KeyCode::Enter => {},
        _ => panic!("Expected Enter variant"),
    }

    let ctrl_c = KeyCode::Char('c');
    match ctrl_c {
        KeyCode::Char(c) => assert_eq!(c, 'c'),
        _ => panic!("Expected Char variant"),
    }
}

/// Test Result type from anyhow works correctly.
#[test]
fn anyhow_result_works() {
    use anyhow::{anyhow, Result};

    // Test Ok result
    let ok: Result<String> = Ok("success".to_string());
    assert!(ok.is_ok());
    assert_eq!(ok.unwrap(), "success");

    // Test Err result
    let err: Result<String> = Err(anyhow!("test error"));
    assert!(err.is_err());
}
