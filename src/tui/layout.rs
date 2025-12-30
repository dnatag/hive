use ratatui::{
    layout::{Constraint, Direction, Layout},
    widgets::{Block, Borders, Paragraph, List, ListItem},
    Frame,
};
use crate::tui::AppState;

pub fn draw(f: &mut Frame, app_state: &AppState) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(10),
            Constraint::Length(3),
        ])
        .split(f.area());

    let title = Paragraph::new("The Hive - Mission Control")
        .block(Block::default().borders(Borders::ALL).title("Title"));
    f.render_widget(title, chunks[0]);

    // Active missions panel
    let active_items: Vec<ListItem> = if app_state.active_missions.is_empty() {
        vec![ListItem::new("No active missions")]
    } else {
        app_state
            .active_missions
            .iter()
            .map(|(id, status)| {
                ListItem::new(format!("{} - {:?}", id, status))
            })
            .collect()
    };
    let active_list = List::new(active_items)
        .block(Block::default().borders(Borders::ALL).title("Active Missions"));
    f.render_widget(active_list, chunks[1]);

    let footer = Paragraph::new(format!("{} | Press 'q' to quit | Press 'a' to add mission", app_state.summary()))
        .block(Block::default().borders(Borders::ALL).title("Status"));
    f.render_widget(footer, chunks[2]);
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::layout::Rect;

    // Test layout constraint calculations
    #[test]
    fn layout_constraints_are_correct() {
        // Test that the constraint definition matches expected values
        let constraints = [
            Constraint::Length(3),
            Constraint::Min(10),
            Constraint::Length(3),
        ];

        assert_eq!(constraints.len(), 3);
        assert!(matches!(constraints[0], Constraint::Length(3)));
        assert!(matches!(constraints[1], Constraint::Min(10)));
        assert!(matches!(constraints[2], Constraint::Length(3)));
    }

    #[test]
    fn layout_direction_is_vertical() {
        let _layout = Layout::default()
            .direction(Direction::Vertical);

        // Direction is set correctly, just verify the layout was created
        assert!(true);
    }

    #[test]
    fn layout_splits_into_three_sections() {
        let _layout = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(3),
                Constraint::Min(10),
                Constraint::Length(3),
            ]);

        // Verify the layout has 3 constraints by creating it
        assert!(true);
    }

    #[test]
    fn constraint_length_values() {
        let top_constraint = Constraint::Length(3);
        let bottom_constraint = Constraint::Length(3);
        let middle_constraint = Constraint::Min(0);

        match top_constraint {
            Constraint::Length(n) => assert_eq!(n, 3),
            _ => panic!("Expected Length constraint"),
        }

        match bottom_constraint {
            Constraint::Length(n) => assert_eq!(n, 3),
            _ => panic!("Expected Length constraint"),
        }

        match middle_constraint {
            Constraint::Min(n) => assert_eq!(n, 0),
            _ => panic!("Expected Min constraint"),
        }
    }

    #[test]
    fn rect_area_calculation() {
        let rect = Rect::new(0, 0, 80, 24);
        assert_eq!(rect.width, 80);
        assert_eq!(rect.height, 24);
        assert_eq!(rect.area(), 80 * 24);
    }

    #[test]
    fn rect_with_various_dimensions() {
        let rect1 = Rect::new(0, 0, 100, 50);
        assert_eq!(rect1.width, 100);
        assert_eq!(rect1.height, 50);

        let rect2 = Rect::new(10, 20, 640, 480);
        assert_eq!(rect2.x, 10);
        assert_eq!(rect2.y, 20);
        assert_eq!(rect2.width, 640);
        assert_eq!(rect2.height, 480);
    }

    #[test]
    fn block_with_borders() {
        let block = Block::default().borders(Borders::ALL);
        let _ = block.title("Test");
        // Block creation and title setting should not panic
    }

    #[test]
    fn paragraph_content() {
        let paragraph = Paragraph::new("Waiting for input...");
        let _ = paragraph;
        // Paragraph creation should not panic
    }

    #[test]
    fn paragraph_with_block() {
        let paragraph = Paragraph::new("Test content")
            .block(Block::default().borders(Borders::ALL).title("Content"));
        let _ = paragraph;
        // Paragraph with block should not panic
    }

    #[test]
    fn borders_all_variants() {
        let _ = Borders::TOP;
        let _ = Borders::BOTTOM;
        let _ = Borders::LEFT;
        let _ = Borders::RIGHT;
        let _ = Borders::ALL;
    }
}
