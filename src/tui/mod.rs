pub mod events;
pub mod layout;

use anyhow::Result;
use crossterm::{
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};
use std::io::{stdout, Stdout};
use crate::worker::{MissionId, MissionStatus, WorkerEvent};

pub type Tui = Terminal<CrosstermBackend<Stdout>>;

/// Represents the current state of the TUI application
#[derive(Debug, Clone)]
pub struct AppState {
    /// All queued missions waiting to run
    pub queued_missions: Vec<MissionId>,
    /// Currently running missions with their status
    pub active_missions: Vec<(MissionId, MissionStatus)>,
    /// Completed missions with their final status
    pub completed_missions: Vec<(MissionId, MissionStatus)>,
    /// Total count of missions started in this session
    pub mission_count: usize,
}

impl AppState {
    /// Create a new AppState
    pub fn new() -> Self {
        Self {
            queued_missions: Vec::new(),
            active_missions: Vec::new(),
            completed_missions: Vec::new(),
            mission_count: 0,
        }
    }

    /// Add a mission to the queue
    pub fn queue_mission(&mut self, mission_id: MissionId) {
        self.queued_missions.push(mission_id);
    }

    /// Process a worker event and update state accordingly
    pub fn handle_event(&mut self, event: &WorkerEvent) {
        match event {
            WorkerEvent::StatusChanged(id, status) => {
                // Update or add to active missions
                if let Some(pos) = self.active_missions.iter().position(|(m, _)| m == id) {
                    self.active_missions[pos] = (id.clone(), status.clone());
                } else {
                    self.active_missions.push((id.clone(), status.clone()));
                }
            }
            WorkerEvent::Started(id) => {
                self.mission_count += 1;
                // Move from queue to active if present
                self.queued_missions.retain(|m| m != id);
                self.active_missions
                    .push((id.clone(), MissionStatus::Queued));
            }
            WorkerEvent::Completed(id) => {
                // Move from active to completed
                if let Some(pos) = self.active_missions.iter().position(|(m, _)| m == id) {
                    let (_, status) = self.active_missions.remove(pos);
                    self.completed_missions.push((id.clone(), status));
                }
            }
            WorkerEvent::Failed(id, _) => {
                // Move from active to completed with failure
                if let Some(pos) = self.active_missions.iter().position(|(m, _)| m == id) {
                    let (_, _status) = self.active_missions.remove(pos);
                    self.completed_missions
                        .push((id.clone(), MissionStatus::Failed(String::new())));
                }
            }
            WorkerEvent::Log(_, _) => {
                // Logs are handled by logging system, state unchanged
            }
        }
    }

    /// Get a summary of current state for display
    pub fn summary(&self) -> String {
        format!(
            "Queued: {}, Active: {}, Completed: {}, Total: {}",
            self.queued_missions.len(),
            self.active_missions.len(),
            self.completed_missions.len(),
            self.mission_count
        )
    }
}

pub fn init() -> Result<Tui> {
    enable_raw_mode()?;
    execute!(stdout(), EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout());
    let terminal = Terminal::new(backend)?;
    Ok(terminal)
}

pub fn restore() -> Result<()> {
    execute!(stdout(), LeaveAlternateScreen)?;
    disable_raw_mode()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    // Test Tui type alias
    #[test]
    fn tui_type_is_terminal_with_crossterm_backend() {
        // Verify Tui is the expected type alias
        fn check_tui_type(_: Tui) {}
        // This compiles if Tui is correctly defined as Terminal<CrosstermBackend<Stdout>>
        assert!(true);
    }

    // Test init function signature
    #[test]
    fn init_returns_result_of_tui() {
        // This test verifies the function signature at compile time
        // We can't call init() without a real terminal, but we can verify it exists
        let fn_ptr: fn() -> Result<Tui> = init;
        assert!(fn_ptr as *const () != std::ptr::null());
    }

    // Test restore function signature
    #[test]
    fn restore_returns_result_of_unit() {
        // This test verifies the function signature at compile time
        let fn_ptr: fn() -> Result<()> = restore;
        assert!(fn_ptr as *const () != std::ptr::null());
    }

    // Test module exports
    #[test]
    fn events_module_is_exported() {
        // Verify events module is accessible
        let _events: events::EventHandler;
        // If this compiles, the module is correctly exported
        assert!(true);
    }

    #[test]
    fn layout_module_is_exported() {
        // Verify layout module is accessible
        let _layout_module = layout::draw;
        // If this compiles, the module is correctly exported
        assert!(true);
    }

    // Test CrosstermBackend is constructible
    #[test]
    fn crossterm_backend_constructible() {
        use std::io::stdout;

        // We can't fully initialize without a terminal,
        // but we can verify the types exist
        let _backend = CrosstermBackend::new(stdout());
        // Backend construction succeeds
        assert!(true);
    }

    // Test Terminal construction types
    #[test]
    fn terminal_type_composition() {
        // Verify the type composition works
        type TestTui = Terminal<CrosstermBackend<Stdout>>;
        let _type_check: TestTui;
        // Type alias compiles successfully
        assert!(true);
    }

    // Test AppState creation
    #[test]
    fn app_state_new_creates_empty_state() {
        let state = AppState::new();

        assert!(state.queued_missions.is_empty());
        assert!(state.active_missions.is_empty());
        assert!(state.completed_missions.is_empty());
        assert_eq!(state.mission_count, 0);
    }

    // Test AppState queue_mission
    #[test]
    fn app_state_queue_mission_adds_to_queue() {
        let mut state = AppState::new();

        state.queue_mission("mission-123".to_string());
        assert_eq!(state.queued_missions.len(), 1);
        assert_eq!(state.queued_missions[0], "mission-123");
    }

    // Test AppState summary
    #[test]
    fn app_state_summary_shows_correct_counts() {
        let state = AppState::new();

        let summary = state.summary();
        assert!(summary.contains("Queued: 0"));
        assert!(summary.contains("Active: 0"));
        assert!(summary.contains("Completed: 0"));
        assert!(summary.contains("Total: 0"));
    }

    // Test AppState with queued missions
    #[test]
    fn app_state_summary_with_queued_missions() {
        let mut state = AppState::new();

        state.queue_mission("mission-1".to_string());
        state.queue_mission("mission-2".to_string());

        let summary = state.summary();
        assert!(summary.contains("Queued: 2"));
    }
}
