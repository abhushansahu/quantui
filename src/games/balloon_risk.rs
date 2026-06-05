use crossterm::event::KeyCode;
use rand::thread_rng;
use rand::Rng;
use ratatui::Frame;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::widgets::{Block, Borders, Paragraph};

use crate::games::{GameAction, SessionResult, draw_help_line};

const BALLOONS: u32 = 10;

pub struct State {
    balloon: u32,
    pumps: u32,
    pop_at: u32,
    banked: i64,
    current_value: i64,
    message: String,
    finished: bool,
}

impl State {
    pub fn new() -> Self {
        let mut s = Self {
            balloon: 0,
            pumps: 0,
            pop_at: 0,
            banked: 0,
            current_value: 0,
            message: "p pump  c cash out — 10 balloons".into(),
            finished: false,
        };
        s.start_balloon();
        s
    }

    fn start_balloon(&mut self) {
        let mut rng = thread_rng();
        self.pop_at = rng.gen_range(3..=12);
        self.pumps = 0;
        self.current_value = 0;
        self.message = format!("Balloon {}/{} — pump or cash out", self.balloon + 1, BALLOONS);
    }

    fn pump(&mut self) {
        self.pumps += 1;
        self.current_value += (5 + self.pumps) as i64;
        if self.pumps >= self.pop_at {
            self.message = "POP! Lost this balloon's value".into();
            self.current_value = 0;
            self.next_balloon();
        } else {
            self.message = format!("Value {} — pump again?", self.current_value);
        }
    }

    fn cash_out(&mut self) {
        self.banked += self.current_value;
        self.message = format!("Banked {} (total {})", self.current_value, self.banked);
        self.next_balloon();
    }

    fn next_balloon(&mut self) {
        self.balloon += 1;
        if self.balloon >= BALLOONS {
            self.finished = true;
            self.message = format!("Session over — total banked {}", self.banked);
        } else {
            self.start_balloon();
        }
    }

    pub fn on_key(&mut self, code: KeyCode) -> GameAction {
        if self.finished {
            return GameAction::Exit(SessionResult {
                score: self.banked,
                correct: self.banked as u64,
                attempts: BALLOONS as u64,
                summary: self.message.clone(),
            });
        }
        match code {
            KeyCode::Char('p') => {
                self.pump();
                if self.finished {
                    GameAction::Exit(SessionResult {
                        score: self.banked,
                        correct: self.banked as u64,
                        attempts: BALLOONS as u64,
                        summary: self.message.clone(),
                    })
                } else {
                    GameAction::Continue
                }
            }
            KeyCode::Char('c') => {
                self.cash_out();
                if self.finished {
                    GameAction::Exit(SessionResult {
                        score: self.banked,
                        correct: self.banked as u64,
                        attempts: BALLOONS as u64,
                        summary: self.message.clone(),
                    })
                } else {
                    GameAction::Continue
                }
            }
            KeyCode::Char('q') => GameAction::Exit(SessionResult {
                score: self.banked,
                correct: self.banked as u64,
                attempts: self.balloon as u64,
                summary: "Quit".into(),
            }),
            _ => GameAction::Continue,
        }
    }

    pub fn draw(&self, f: &mut Frame, area: Rect) {
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Min(6), Constraint::Length(1)])
            .split(area);
        let size = self.pumps.min(20);
        let balloon_art = format!("{:^width$}", "●", width = size as usize + 1);
        let text = format!(
            "Balloon Risk\n\n{}\nPumps: {}  Value: {}  Banked: {}\n\n{}",
            balloon_art, self.pumps, self.current_value, self.banked, self.message
        );
        f.render_widget(
            Paragraph::new(text).block(Block::default().borders(Borders::ALL)),
            chunks[0],
        );
        draw_help_line(f, chunks[1], "p pump  c cash  |  q quit");
    }
}
