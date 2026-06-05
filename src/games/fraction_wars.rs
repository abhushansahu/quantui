use crossterm::event::KeyCode;
use rand::thread_rng;
use ratatui::Frame;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::widgets::{Block, Borders, Paragraph};

use crate::games::{GameAction, SessionResult, draw_help_line};
use crate::math::{self, Difficulty, FractionProblem};

const ROUNDS: u32 = 20;

pub struct State {
    _diff: Difficulty,
    problem: FractionProblem,
    round: u32,
    correct: u64,
    attempts: u64,
    message: String,
    finished: bool,
}

impl State {
    pub fn new(diff: Difficulty) -> Self {
        Self {
            _diff: diff,
            problem: math::fraction(&mut thread_rng()),
            round: 0,
            correct: 0,
            attempts: 0,
            message: "Larger fraction?  ← left   → right   = equal".into(),
            finished: false,
        }
    }

    fn answer(&mut self, left_larger: bool, equal: bool) {
        self.attempts += 1;
        let l = self.problem.left_num * self.problem.right_den;
        let r = self.problem.right_num * self.problem.left_den;
        let ok = if equal {
            l == r
        } else if left_larger {
            l > r
        } else {
            l < r
        };
        if ok {
            self.correct += 1;
            self.message = "Correct!".into();
        } else {
            self.message = format!(
                "{} {} {}",
                self.problem.left,
                if l == r { "=" } else if l > r { ">" } else { "<" },
                self.problem.right
            );
        }
        self.round += 1;
        if self.round >= ROUNDS {
            self.finished = true;
        } else {
            self.problem = math::fraction(&mut thread_rng());
        }
    }

    pub fn tick(&mut self) {}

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
                self.answer(true, false);
                Self::end_or_cont(self)
            }
            KeyCode::Right | KeyCode::Char('l') => {
                self.answer(false, false);
                Self::end_or_cont(self)
            }
            KeyCode::Char('=') | KeyCode::Char('e') => {
                self.answer(false, true);
                Self::end_or_cont(self)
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

    fn end_or_cont(s: &mut Self) -> GameAction {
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
        let text = format!(
            "Fraction Wars ({}) — {}/{}\n\n   {}          vs          {}\n\n{}",
            self._diff.label(),
            self.round + 1,
            ROUNDS,
            self.problem.left,
            self.problem.right,
            self.message
        );
        f.render_widget(
            Paragraph::new(text).block(Block::default().borders(Borders::ALL)),
            chunks[0],
        );
        draw_help_line(f, chunks[1], "← left  → right  = equal  |  q quit");
    }
}
