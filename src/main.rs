mod git_ops;
mod supervisor;
mod tui;
mod worker;

use anyhow::Result;
use crossterm::event::KeyCode;
use std::time::Duration;
use supervisor::Supervisor;
use tui::{events::{Event, EventHandler, AppEvent}, layout::draw, AppState};
use worker::WorkerConfig;

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize Supervisor with worker configuration
    let config = WorkerConfig::default();
    let max_concurrent = 3; // Maximum concurrent missions
    let mut supervisor = Supervisor::new(config, max_concurrent);

    // Create AppState for TUI
    let mut app_state = AppState::new();

    // Initialize TUI
    let mut terminal = tui::init()?;

    // Initialize Event Handler
    let mut events = EventHandler::new(Duration::from_millis(250));

    // Main Run Loop
    loop {
        // Draw TUI with current state
        terminal.draw(|f| draw(f, &app_state))?;

        // Check for supervisor events
        if let Ok(event) = supervisor.event_rx.try_recv() {
            app_state.handle_event(&event);
        }

        match events.next().await {
            Some(Event::Key(key)) => {
                if let KeyCode::Char('q') = key.code {
                    break;
                }
            }
            Some(Event::App(AppEvent::AddMission)) => {
                // TODO: Add mission - generate ID and queue it
                let mission_id = format!("mission-{}", chrono::Utc::now().timestamp());
                app_state.queue_mission(mission_id);
            }
            Some(Event::App(AppEvent::Refresh)) => {
                // Force a redraw, state already updates on each tick
            }
            Some(Event::App(AppEvent::ShowStatus)) => {
                // Status is always shown in footer
            }
            Some(Event::App(AppEvent::CancelMission)) => {
                // TODO: Cancel selected mission
            }
            Some(_) => {}
            None => break,
        }
    }

    // Restore terminal
    tui::restore()?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    // Test main module compiles with all submodules
    #[test]
    fn main_module_compiles_with_submodules() {
        // If this compiles, all modules are properly linked
        assert!(true);
    }

    // Test submodule imports
    #[test]
    fn submodule_imports_are_correct() {
        // Verify worker module is accessible
        let _worker_module = worker::Worker::new;
        // Verify supervisor module is accessible
        let _supervisor_module = supervisor::Supervisor::new;
        // Verify tui submodule is accessible
        let _tui_module = tui::init;
        assert!(true);
    }

    // Test Event type from tui::events
    #[test]
    fn event_type_is_accessible() {
        // Verify Event enum is accessible via tui::events
        let _event: tui::events::Event;
        assert!(true);
    }

    // Test EventHandler type from tui::events
    #[test]
    fn event_handler_type_is_accessible() {
        // Verify EventHandler is accessible via tui::events
        let _handler: tui::events::EventHandler;
        assert!(true);
    }

    // Test draw function from tui::layout
    #[test]
    fn draw_function_is_accessible() {
        // Verify draw function is accessible via tui::layout
        // We can't test the exact function signature without a Frame,
        // but we can verify the function exists
        let _draw_fn = tui::layout::draw;
        assert!(true);
    }

    // Test Duration creation
    #[test]
    fn duration_from_millis_works() {
        let dur = Duration::from_millis(250);
        assert_eq!(dur.as_millis(), 250);
    }

    #[test]
    fn duration_from_secs_works() {
        let dur = Duration::from_secs(1);
        assert_eq!(dur.as_secs(), 1);
    }

    // Test KeyCode variant access
    #[test]
    fn key_code_char_variant() {
        let code = KeyCode::Char('q');
        match code {
            KeyCode::Char(c) => assert_eq!(c, 'q'),
            _ => panic!("Expected Char variant"),
        }
    }

    // Test that all module declarations exist
    #[test]
    fn all_modules_are_declared() {
        // This test ensures all module declarations compile
        // If any module is missing, this will fail to compile
        let _worker_supervisor: supervisor::Supervisor;
        let _worker_worker: worker::Worker;
        assert!(true);
    }

    // Test Result type compatibility
    #[test]
    fn result_type_compatibility() {
        // Test that Result<(), anyhow::Error> works
        let result: Result<()> = Ok(());
        assert!(result.is_ok());
    }
}
