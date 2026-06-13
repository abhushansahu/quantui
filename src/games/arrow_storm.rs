use crossterm::event::KeyCode;
use rand::thread_rng;
use rand::Rng;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::widgets::{Block, Borders, Paragraph};
use ratatui::Frame;

use crate::games::{draw_help_line, next_decisecond, EventWait, GameAction, SessionResult};
use crate::math::Difficulty;

const ROUNDS: u32 = 25;

pub struct State {
    diff: Difficulty,
    label: &'static str,
    direction: &'static str,
    congruent: bool,
    round: u32,
    correct: u64,
    attempts: u64,
    deadline_ms: u128,
    message: String,
    finished: bool,
}

impl State {
    pub fn new(diff: Difficulty) -> Self {
        let mut s = Self {
            diff,
            label: "LEFT",
            direction: "LEFT",
            congruent: true,
            round: 0,
            correct: 0,
            attempts: 0,
            deadline_ms: 0,
            message: "Respond to ARROW DIRECTION (←/→), ignore word".into(),
            finished: false,
        };
        s.new_trial();
        s
    }

    fn time_limit(&self) -> u128 {
        match self.diff {
            Difficulty::Easy => 2500,
            Difficulty::Medium => 1800,
            Difficulty::Hard => 1200,
        }
    }

    fn new_trial(&mut self) {
        let mut rng = thread_rng();
        let left_dir = rng.gen_bool(0.5);
        self.direction = if left_dir { "LEFT" } else { "RIGHT" };
        self.congruent = rng.gen_bool(0.55);
        self.label = if self.congruent {
            self.direction
        } else if left_dir {
            "RIGHT"
        } else {
            "LEFT"
        };
        self.deadline_ms = now_ms() + self.time_limit();
    }

    fn answer(&mut self, pick_left: bool) {
        if self.finished {
            return;
        }
        self.attempts += 1;
        let dir_left = self.direction == "LEFT";
        if pick_left == dir_left {
            self.correct += 1;
            self.message = "Good!".into();
        } else {
            self.message = format!("Direction was {}", self.direction);
        }
        self.round += 1;
        if self.round >= ROUNDS {
            self.finished = true;
        } else {
            self.new_trial();
        }
    }

    pub fn event_wait(&self) -> EventWait {
        if self.finished {
            EventWait::Input
        } else {
            EventWait::Until(next_decisecond(self.deadline_ms))
        }
    }

    pub fn tick(&mut self) {
        if self.finished {
            return;
        }
        if now_ms() >= self.deadline_ms {
            self.attempts += 1;
            self.message = "Too slow!".into();
            self.round += 1;
            if self.round >= ROUNDS {
                self.finished = true;
            } else {
                self.new_trial();
            }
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
        match code {
            KeyCode::Left | KeyCode::Char('h') => {
                self.answer(true);
                Self::fin(self)
            }
            KeyCode::Right | KeyCode::Char('l') => {
                self.answer(false);
                Self::fin(self)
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

    fn fin(s: &mut Self) -> GameAction {
        if s.finished {
            GameAction::Exit(SessionResult {
                score: s.correct as i64,
                correct: s.correct,
                attempts: s.attempts,
                summary: format!("{}/{}", s.correct, ROUNDS),
            })
        } else {
            GameAction::Continue
        }
    }

    pub fn draw(&self, f: &mut Frame, area: Rect) {
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Min(6), Constraint::Length(1)])
            .split(area);
        let arrow = if self.direction == "LEFT" {
            "←←←"
        } else {
            "→→→"
        };
        let left = self.deadline_ms.saturating_sub(now_ms());
        let text = format!(
            "Arrow Storm — {}/{}\n\nWord:  {}     Arrow: {}\n\n{}\n\n{:.1}s  |  {}",
            self.round + 1,
            ROUNDS,
            self.label,
            arrow,
            if self.congruent {
                "congruent"
            } else {
                "INCONGRUENT"
            },
            left as f64 / 1000.0,
            self.message
        );
        f.render_widget(
            Paragraph::new(text).block(Block::default().borders(Borders::ALL)),
            chunks[0],
        );
        draw_help_line(f, chunks[1], "← → by direction  |  q quit");
    }
}

fn now_ms() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0)
}
