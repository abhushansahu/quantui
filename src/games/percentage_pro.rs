use crossterm::event::KeyCode;
use rand::thread_rng;
use ratatui::Frame;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::widgets::{Block, Borders, Paragraph};

use crate::games::{GameAction, SessionResult, draw_help_line};
use crate::math::{self, Difficulty, PercentProblem};

const ROUNDS: u32 = 15;

pub struct State {
    diff: Difficulty,
    problem: PercentProblem,
    input: String,
    round: u32,
    correct: u64,
    attempts: u64,
    message: String,
    finished: bool,
}

impl State {
    pub fn new(diff: Difficulty) -> Self {
        Self {
            diff,
            problem: math::percent(diff, &mut thread_rng()),
            input: String::new(),
            round: 0,
            correct: 0,
            attempts: 0,
            message: String::new(),
            finished: false,
        }
    }

    fn submit(&mut self) {
        let Some(val) = math::parse_i64(&self.input) else {
            self.message = "Enter integer answer".into();
            return;
        };
        self.attempts += 1;
        let diff = (val - self.problem.answer).abs();
        if diff <= self.problem.tolerance {
            self.correct += 1;
            self.message = "Correct!".into();
        } else {
            self.message = format!("Answer: {}", self.problem.answer);
        }
        self.round += 1;
        self.input.clear();
        if self.round >= ROUNDS {
            self.finished = true;
        } else {
            self.problem = math::percent(self.diff, &mut thread_rng());
        }
    }

    pub fn tick(&mut self) {
        if self.round > 0 && !self.finished {
            // 12s per question soft pressure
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
            KeyCode::Char(c) if c.is_ascii_digit() || c == '-' => {
                if self.input.len() < 12 {
                    self.input.push(c);
                }
                GameAction::Continue
            }
            KeyCode::Backspace => {
                self.input.pop();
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
            .constraints([Constraint::Min(5), Constraint::Length(1)])
            .split(area);
        let text = format!(
            "Percentage Pro {}/{}\n\n{}\n\n= {}\n\n{}",
            self.round + 1,
            ROUNDS,
            self.problem.prompt,
            self.input,
            self.message
        );
        f.render_widget(
            Paragraph::new(text).block(Block::default().borders(Borders::ALL)),
            chunks[0],
        );
        draw_help_line(f, chunks[1], "Enter  |  q quit");
    }
}
