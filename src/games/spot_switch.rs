use crossterm::event::KeyCode;
use rand::thread_rng;
use rand::Rng;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::widgets::{Block, Borders, Paragraph};
use ratatui::Frame;

use crate::games::{draw_help_line, instant_at_ms, EventWait, GameAction, SessionResult};
use crate::math::Difficulty;

const SIZE: usize = 6;
const ROUNDS: u32 = 12;

#[derive(Debug)]
enum Phase {
    Preview,
    Changed,
}

pub struct State {
    diff: Difficulty,
    base: [u8; 36],
    switched: usize,
    phase: Phase,
    preview_until: u128,
    round: u32,
    correct: u64,
    attempts: u64,
    cursor: usize,
    message: String,
    finished: bool,
}

impl State {
    pub fn new(diff: Difficulty) -> Self {
        let mut s = Self {
            diff,
            base: [0; 36],
            switched: 0,
            phase: Phase::Preview,
            preview_until: 0,
            round: 0,
            correct: 0,
            attempts: 0,
            cursor: 18,
            message: String::new(),
            finished: false,
        };
        s.new_round();
        s
    }

    fn preview_ms(&self) -> u128 {
        match self.diff {
            Difficulty::Easy => 2000,
            Difficulty::Medium => 1200,
            Difficulty::Hard => 700,
        }
    }

    fn new_round(&mut self) {
        let mut rng = thread_rng();
        for c in &mut self.base {
            *c = rng.gen_range(0..=9);
        }
        self.switched = rng.gen_range(0..36);
        self.phase = Phase::Preview;
        self.preview_until = now_ms() + self.preview_ms();
        self.message = "Memorize the grid".into();
    }

    fn display(&self) -> [u8; 36] {
        let mut g = self.base;
        if matches!(self.phase, Phase::Changed) {
            g[self.switched] = (g[self.switched] + 1) % 10;
        }
        g
    }

    fn render(grid: &[u8; 36], cur: usize) -> String {
        let mut s = String::new();
        for r in 0..SIZE {
            for c in 0..SIZE {
                let i = r * SIZE + c;
                if i == cur {
                    s.push_str(&format!("[{}]", grid[i]));
                } else {
                    s.push_str(&format!(" {} ", grid[i]));
                }
            }
            s.push('\n');
        }
        s
    }

    fn submit(&mut self) {
        self.attempts += 1;
        if self.cursor == self.switched {
            self.correct += 1;
            self.message = "Found it!".into();
        } else {
            self.message = format!(
                "Wrong — cell ({}, {})",
                self.switched / SIZE,
                self.switched % SIZE
            );
        }
        self.round += 1;
        if self.round >= ROUNDS {
            self.finished = true;
        } else {
            self.new_round();
        }
    }

    pub fn event_wait(&self) -> EventWait {
        if !self.finished && matches!(self.phase, Phase::Preview) {
            EventWait::Until(instant_at_ms(self.preview_until))
        } else {
            EventWait::Input
        }
    }

    pub fn tick(&mut self) {
        if self.finished {
            return;
        }
        if matches!(self.phase, Phase::Preview) && now_ms() >= self.preview_until {
            self.phase = Phase::Changed;
            self.message = "One digit changed — find it (Enter)".into();
        }
    }

    pub fn on_key(&mut self, code: KeyCode) -> GameAction {
        if self.finished {
            return GameAction::Exit(SessionResult {
                score: self.correct as i64,
                correct: self.correct,
                attempts: self.attempts,
                summary: format!("{}/{}", self.correct, ROUNDS),
            });
        }
        if matches!(self.phase, Phase::Preview) {
            return GameAction::Continue;
        }
        match code {
            KeyCode::Up | KeyCode::Char('k') if self.cursor >= SIZE => {
                self.cursor -= SIZE;
                GameAction::Continue
            }
            KeyCode::Down | KeyCode::Char('j') if self.cursor + SIZE < 36 => {
                self.cursor += SIZE;
                GameAction::Continue
            }
            KeyCode::Left | KeyCode::Char('h') if self.cursor % SIZE > 0 => {
                self.cursor -= 1;
                GameAction::Continue
            }
            KeyCode::Right | KeyCode::Char('l') if self.cursor % SIZE < SIZE - 1 => {
                self.cursor += 1;
                GameAction::Continue
            }
            KeyCode::Enter => {
                self.submit();
                if self.finished {
                    GameAction::Exit(SessionResult {
                        score: self.correct as i64,
                        correct: self.correct,
                        attempts: self.attempts,
                        summary: format!("{}/{}", self.correct, ROUNDS),
                    })
                } else {
                    GameAction::Continue
                }
            }
            KeyCode::Char('q') => GameAction::Exit(SessionResult {
                score: self.correct as i64,
                correct: self.correct,
                attempts: self.attempts,
                summary: "Quit".into(),
            }),
            _ => GameAction::Continue,
        }
    }

    pub fn draw(&self, f: &mut Frame, area: Rect) {
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Min(8), Constraint::Length(1)])
            .split(area);
        let g = self.display();
        let text = format!(
            "Spot the Switch — {}/{}\n\n{}\n{}",
            self.round + 1,
            ROUNDS,
            Self::render(&g, self.cursor),
            self.message
        );
        f.render_widget(
            Paragraph::new(text).block(Block::default().borders(Borders::ALL)),
            chunks[0],
        );
        draw_help_line(f, chunks[1], "arrows + Enter  |  q quit");
    }
}

fn now_ms() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0)
}
