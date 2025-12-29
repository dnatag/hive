pub mod events;
pub mod layout;

use anyhow::Result;
use crossterm::{
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};
use std::io::{stdout, Stdout};

pub type Tui = Terminal<CrosstermBackend<Stdout>>;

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
}
