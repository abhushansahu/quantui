use crossterm::event::KeyCode;
use rand::thread_rng;
use ratatui::Frame;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph};

use crate::games::{GameAction, SessionResult, draw_help_line};
use crate::math::{self, Difficulty, FermiProblem};

const ROUNDS: u32 = 10;

pub struct State {
    diff: Difficulty,
    problem: FermiProblem,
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
            problem: math::fermi(&mut thread_rng()),
            input: String::new(),
            round: 0,
            correct: 0,
            attempts: 0,
            message: "Estimate order of magnitude as integer x in 10^x".into(),
            finished: false,
        }
    }

    fn submit(&mut self) {
        let Some(val) = math::parse_order(&self.input) else {
            self.message = "Enter exponent (e.g. 5 for 10^5)".into();
            return;
        };
        self.attempts += 1;
        let diff = (val - self.problem.answer_order).abs();
        if diff <= self.problem.tolerance {
            self.correct += 1;
            self.message = format!("Close! (~10^{})", self.problem.answer_order);
        } else {
            self.message = format!("Answer ~10^{}", self.problem.answer_order);
        }
        self.round += 1;
        self.input.clear();
        if self.round >= ROUNDS {
            self.finished = true;
        } else {
            self.problem = math::fermi(&mut thread_rng());
        }
    }

    pub fn tick(&mut self) {}

    pub fn on_key(&mut self, code: KeyCode) -> GameAction {
        if self.finished {
            return GameAction::Exit(SessionResult {
                score: self.correct as i64,
                correct: self.correct,
                attempts: self.attempts,
                summary: format!("{}/{} within tolerance", self.correct, ROUNDS),
            });
        }
        match code {
            KeyCode::Char(c) if c.is_ascii_digit() || c == '-' => {
                if self.input.len() < 6 {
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
                        summary: format!("{}/{} good estimates", self.correct, ROUNDS),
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
            .constraints([Constraint::Min(6), Constraint::Length(1)])
            .split(area);
        let body = vec![
            Line::from(format!("Round {}/{} | {}", self.round + 1, ROUNDS, self.diff.label())),
            Line::from(""),
            Line::from(Span::styled(
                &self.problem.prompt,
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD),
            )),
            Line::from(format!("Your exponent (10^x): {}", self.input)),
            Line::from(self.message.as_str()),
        ];
        f.render_widget(
            Paragraph::new(body).block(
                Block::default()
                    .title("Number Sense")
                    .borders(Borders::ALL),
            ),
            chunks[0],
        );
        draw_help_line(f, chunks[1], "Enter exponent  |  q quit");
    }
}
