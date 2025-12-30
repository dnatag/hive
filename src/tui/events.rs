use crossterm::event::{self, Event as CrosstermEvent, KeyEvent, KeyCode};
use std::time::{Duration, Instant};
use tokio::sync::mpsc;

/// Application-specific events that can be triggered by user input
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AppEvent {
    /// User pressed 'a' to add a new mission
    AddMission,
    /// User pressed 'r' to refresh/refresh display
    Refresh,
    /// User pressed 's' to show status
    ShowStatus,
    /// User pressed 'c' to cancel current selection
    CancelMission,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Event {
    Key(KeyEvent),
    Resize(u16, u16),
    Tick,
    App(AppEvent),
}

pub struct EventHandler {
    receiver: mpsc::UnboundedReceiver<Event>,
}

impl EventHandler {
    pub fn new(tick_rate: Duration) -> Self {
        let (sender, receiver) = mpsc::unbounded_channel();

        std::thread::spawn(move || {
            let mut last_tick = Instant::now();
            loop {
                let timeout = tick_rate
                    .checked_sub(last_tick.elapsed())
                    .unwrap_or_else(|| Duration::from_secs(0));

                if event::poll(timeout).expect("failed to poll events") {
                    match event::read().expect("failed to read events") {
                        CrosstermEvent::Key(key) => {
                            // Map mission control keys to AppEvents
                            let event = match key.code {
                                KeyCode::Char('a') => Event::App(AppEvent::AddMission),
                                KeyCode::Char('r') => Event::App(AppEvent::Refresh),
                                KeyCode::Char('s') => Event::App(AppEvent::ShowStatus),
                                KeyCode::Char('c') => Event::App(AppEvent::CancelMission),
                                _ => Event::Key(key),
                            };
                            if sender.send(event).is_err() {
                                break;
                            }
                        }
                        CrosstermEvent::Resize(w, h) => {
                            if sender.send(Event::Resize(w, h)).is_err() {
                                break;
                            }
                        }
                        _ => {}
                    }
                }

                if last_tick.elapsed() >= tick_rate {
                    if sender.send(Event::Tick).is_err() {
                        break;
                    }
                    last_tick = Instant::now();
                }
            }
        });

        Self { receiver }
    }

    pub async fn next(&mut self) -> Option<Event> {
        self.receiver.recv().await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crossterm::event::KeyModifiers;

    // Test Event enum variants
    #[test]
    fn event_key_variant() {
        let key_event = KeyEvent::new(KeyCode::Char('a'), KeyModifiers::NONE);
        let event = Event::Key(key_event);
        assert!(matches!(event, Event::Key(_)));
    }

    #[test]
    fn event_resize_variant() {
        let event = Event::Resize(80, 24);
        match event {
            Event::Resize(w, h) => {
                assert_eq!(w, 80);
                assert_eq!(h, 24);
            }
            _ => panic!("Expected Resize variant"),
        }
    }

    #[test]
    fn event_tick_variant() {
        let event = Event::Tick;
        assert!(matches!(event, Event::Tick));
    }

    #[test]
    fn event_debug_format() {
        let key_event = KeyEvent::new(KeyCode::Char('q'), KeyModifiers::NONE);
        let event = Event::Key(key_event);
        let debug_str = format!("{:?}", event);
        assert!(debug_str.contains("Key"));
    }

    #[test]
    fn event_resize_debug_format() {
        let event = Event::Resize(1920, 1080);
        let debug_str = format!("{:?}", event);
        assert!(debug_str.contains("Resize"));
        assert!(debug_str.contains("1920"));
        assert!(debug_str.contains("1080"));
    }

    #[test]
    fn event_tick_debug_format() {
        let event = Event::Tick;
        let debug_str = format!("{:?}", event);
        assert!(debug_str.contains("Tick"));
    }

    #[test]
    fn event_clone() {
        let event = Event::Resize(1024, 768);
        let cloned = event;
        match cloned {
            Event::Resize(w, h) => {
                assert_eq!(w, 1024);
                assert_eq!(h, 768);
            }
            _ => panic!("Expected Resize variant"),
        }
    }

    #[test]
    fn event_equality() {
        let event1 = Event::Resize(800, 600);
        let event2 = Event::Resize(800, 600);
        assert_eq!(event1, event2);
    }

    #[test]
    fn event_inequality() {
        let event1 = Event::Resize(800, 600);
        let event2 = Event::Resize(1024, 768);
        assert_ne!(event1, event2);
    }

    // Test EventHandler timing
    #[test]
    fn event_handler_tick_rate_calculation() {
        let tick_rate = Duration::from_millis(250);
        let _handler = EventHandler::new(tick_rate);
        // Handler should be created successfully without panic
        assert!(true);
    }

    #[test]
    fn event_handler_different_tick_rates() {
        let _handler1 = EventHandler::new(Duration::from_millis(100));
        let _handler2 = EventHandler::new(Duration::from_secs(1));
        let _handler3 = EventHandler::new(Duration::from_millis(500));
        // Just verify different tick rates can be specified
    }

    #[test]
    fn key_code_char_detection() {
        let key = KeyEvent::new(KeyCode::Char('x'), KeyModifiers::NONE);
        match key.code {
            KeyCode::Char(c) => assert_eq!(c, 'x'),
            _ => panic!("Expected Char key code"),
        }
    }

    #[test]
    fn key_code_escape() {
        let key = KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE);
        match key.code {
            KeyCode::Esc => {},
            _ => panic!("Expected Esc key code"),
        }
    }

    #[test]
    fn key_modifiers_none() {
        let key = KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE);
        assert_eq!(key.modifiers, KeyModifiers::NONE);
    }

    #[test]
    fn key_modifiers_shift() {
        let key = KeyEvent::new(KeyCode::Char('A'), KeyModifiers::SHIFT);
        assert!(key.modifiers.contains(KeyModifiers::SHIFT));
    }

    #[test]
    fn key_modifiers_ctrl() {
        let key = KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL);
        assert!(key.modifiers.contains(KeyModifiers::CONTROL));
    }

    // Test AppEvent enum variants
    #[test]
    fn app_event_add_mission_variant() {
        let event = Event::App(AppEvent::AddMission);
        assert!(matches!(event, Event::App(AppEvent::AddMission)));
    }

    #[test]
    fn app_event_refresh_variant() {
        let event = Event::App(AppEvent::Refresh);
        assert!(matches!(event, Event::App(AppEvent::Refresh)));
    }

    #[test]
    fn app_event_show_status_variant() {
        let event = Event::App(AppEvent::ShowStatus);
        assert!(matches!(event, Event::App(AppEvent::ShowStatus)));
    }

    #[test]
    fn app_event_cancel_mission_variant() {
        let event = Event::App(AppEvent::CancelMission);
        assert!(matches!(event, Event::App(AppEvent::CancelMission)));
    }

    #[test]
    fn app_event_debug_format() {
        let event = Event::App(AppEvent::AddMission);
        let debug_str = format!("{:?}", event);
        assert!(debug_str.contains("AddMission"));
    }

    #[test]
    fn app_event_equality() {
        let event1 = Event::App(AppEvent::Refresh);
        let event2 = Event::App(AppEvent::Refresh);
        assert_eq!(event1, event2);
    }

    #[test]
    fn app_event_inequality() {
        let event1 = Event::App(AppEvent::AddMission);
        let event2 = Event::App(AppEvent::Refresh);
        assert_ne!(event1, event2);
    }
}
