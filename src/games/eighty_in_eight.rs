use crossterm::event::KeyCode;
use rand::thread_rng;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph};
use ratatui::Frame;

use crate::games::{draw_help_line, next_whole_second, EventWait, GameAction, SessionResult};
use crate::math::{self, ArithmeticProblem, Difficulty};

const TOTAL: u32 = 80;
const LIMIT_MS: u128 = 8 * 60 * 1000;

pub struct State {
    diff: Difficulty,
    problem: ArithmeticProblem,
    input: String,
    index: u32,
    correct: u64,
    attempts: u64,
    end_ms: u128,
    message: String,
    finished: bool,
}

impl State {
    pub fn new(diff: Difficulty) -> Self {
        Self {
            diff,
            problem: math::arithmetic(diff, &mut thread_rng()),
            input: String::new(),
            index: 0,
            correct: 0,
            attempts: 0,
            end_ms: now_ms() + LIMIT_MS,
            message: "80 questions — 8 minutes".into(),
            finished: false,
        }
    }

    fn submit(&mut self) {
        let Some(val) = math::parse_i64(&self.input) else {
            self.message = "Enter a number".into();
            return;
        };
        self.attempts += 1;
        if val == self.problem.answer {
            self.correct += 1;
        }
        self.index += 1;
        self.input.clear();
        if self.index >= TOTAL {
            self.finished = true;
            self.message = format!(
                "Finished! {}/{} correct in 8 min",
                self.correct, self.attempts
            );
        } else {
            self.problem = math::arithmetic(self.diff, &mut thread_rng());
        }
    }

    pub fn event_wait(&self) -> EventWait {
        if self.finished {
            EventWait::Input
        } else {
            EventWait::Until(next_whole_second(self.end_ms))
        }
    }

    pub fn tick(&mut self) {
        if !self.finished && now_ms() >= self.end_ms {
            self.finished = true;
            self.message = format!(
                "Time! {}/{} on {} answered",
                self.correct, self.attempts, self.index
            );
        }
    }

    pub fn on_key(&mut self, code: KeyCode) -> GameAction {
        if self.finished {
            return GameAction::Exit(SessionResult {
                score: self.correct as i64,
                correct: self.correct,
                attempts: self.attempts,
                summary: self.message.clone(),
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
                        summary: self.message.clone(),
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
            .constraints([
                Constraint::Length(3),
                Constraint::Min(5),
                Constraint::Length(1),
            ])
            .split(area);
        let left = self.end_ms.saturating_sub(now_ms());
        let hdr = format!(
            "80 in 8 | Q {}/{} | correct {} | {:.0}s left",
            self.index + 1,
            TOTAL,
            self.correct,
            left as f64 / 1000.0
        );
        f.render_widget(
            Paragraph::new(hdr).block(Block::default().borders(Borders::ALL)),
            chunks[0],
        );
        let body = vec![
            Line::from(Span::styled(
                &self.problem.prompt,
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            )),
            Line::from(format!("= {}", self.input)),
            Line::from(self.message.as_str()),
        ];
        f.render_widget(
            Paragraph::new(body).block(Block::default().borders(Borders::ALL)),
            chunks[1],
        );
        draw_help_line(f, chunks[2], "Enter submit  |  q quit");
    }
}

fn now_ms() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0)
}
