use crossterm::event::KeyCode;
use rand::thread_rng;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph};
use ratatui::Frame;

use crate::games::{draw_help_line, next_decisecond, EventWait, GameAction, SessionResult};
use crate::math::{self, ApproximationProblem, Difficulty};
use crate::storage::Store;

const MODES: [&str; 5] = [
    "Practice",
    "Speed Drill",
    "Survival",
    "Perfect Streak",
    "Blitz",
];

pub struct State {
    diff: Difficulty,
    mode: u8,
    problem: ApproximationProblem,
    input: String,
    correct: u64,
    attempts: u64,
    score: i64,
    streak: u32,
    lives: u8,
    per_question_ms: u128,
    deadline_ms: u128,
    _started_ms: u128,
    message: String,
    finished: bool,
}

impl State {
    pub fn new(diff: Difficulty, mode: u8) -> Self {
        let mode = mode.min(4);
        let mut s = Self {
            diff,
            mode,
            problem: math::approximation(diff, &mut thread_rng()),
            input: String::new(),
            correct: 0,
            attempts: 0,
            score: 0,
            streak: 0,
            lives: 3,
            per_question_ms: match mode {
                1 => 10_000,
                4 => 5_000,
                _ => 0,
            },
            deadline_ms: 0,
            _started_ms: now_ms(),
            message: String::new(),
            finished: false,
        };
        s.reset_timer();
        s
    }

    pub fn title(&self) -> &'static str {
        "Approximation"
    }

    fn reset_timer(&mut self) {
        if self.per_question_ms > 0 {
            self.deadline_ms = now_ms() + self.per_question_ms;
        }
    }

    fn next_problem(&mut self) {
        self.problem = math::approximation(self.diff, &mut thread_rng());
        self.input.clear();
        self.reset_timer();
    }

    fn within_tolerance(&self, val: i64) -> bool {
        (val - self.problem.answer).abs() <= self.problem.tolerance
    }

    fn submit(&mut self) {
        if self.finished {
            return;
        }
        let Some(val) = math::parse_i64(&self.input) else {
            self.message = "Enter a number".into();
            return;
        };
        self.attempts += 1;
        let ok = self.within_tolerance(val);
        if ok {
            self.correct += 1;
            self.streak += 1;
            self.score += 10 + self.streak as i64;
            self.message = "Close enough!".into();
            self.next_problem();
        } else {
            self.streak = 0;
            self.message = format!(
                "Off — exact {} (±{})",
                self.problem.answer, self.problem.tolerance
            );
            match self.mode {
                2 => {
                    self.lives = self.lives.saturating_sub(1);
                    if self.lives == 0 {
                        self.finish();
                        return;
                    }
                }
                3 => {
                    self.finish();
                    return;
                }
                _ => {}
            }
            self.next_problem();
        }
    }

    fn finish(&mut self) {
        self.finished = true;
        self.message = format!(
            "Done — score {} ({}/{})",
            self.score, self.correct, self.attempts
        );
    }

    pub fn event_wait(&self) -> EventWait {
        if !self.finished && self.per_question_ms > 0 {
            EventWait::Until(next_decisecond(self.deadline_ms))
        } else {
            EventWait::Input
        }
    }

    pub fn tick(&mut self) {
        if self.finished || self.per_question_ms == 0 {
            return;
        }
        if now_ms() >= self.deadline_ms {
            self.attempts += 1;
            self.streak = 0;
            self.message = format!(
                "Time! {} (±{})",
                self.problem.answer, self.problem.tolerance
            );
            if self.mode == 2 {
                self.lives = self.lives.saturating_sub(1);
                if self.lives == 0 {
                    self.finish();
                    return;
                }
            } else if self.mode == 3 {
                self.finish();
                return;
            }
            self.next_problem();
        }
    }

    pub fn on_key(&mut self, code: KeyCode) -> GameAction {
        if self.finished {
            return GameAction::Exit(SessionResult {
                score: self.score,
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
                        score: self.score,
                        correct: self.correct,
                        attempts: self.attempts,
                        summary: self.message.clone(),
                    })
                } else {
                    GameAction::Continue
                }
            }
            KeyCode::Char('q') => GameAction::Exit(SessionResult {
                score: self.score,
                correct: self.correct,
                attempts: self.attempts,
                summary: "Quit early".into(),
            }),
            _ => GameAction::Continue,
        }
    }

    pub fn draw(&self, f: &mut Frame, area: Rect, store: &Store) {
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(3),
                Constraint::Min(6),
                Constraint::Length(3),
                Constraint::Length(1),
            ])
            .split(area);

        let header = format!(
            "{} — {} | score {} streak {} lives {}",
            self.title(),
            MODES[self.mode as usize],
            self.score,
            self.streak,
            self.lives
        );
        f.render_widget(
            Paragraph::new(header).block(Block::default().borders(Borders::ALL)),
            chunks[0],
        );

        let timer = if self.per_question_ms > 0 && !self.finished {
            let left = self.deadline_ms.saturating_sub(now_ms());
            format!("\nTime left: {:.1}s", left as f64 / 1000.0)
        } else {
            String::new()
        };

        let body = vec![
            Line::from(""),
            Line::from(vec![Span::styled(
                &self.problem.prompt,
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            )]),
            Line::from(""),
            Line::from(format!("≈ {}", self.input)),
            Line::from(format!(
                "Accept within ±{} of exact answer",
                self.problem.tolerance
            )),
            Line::from(timer),
            Line::from(""),
            Line::from(Span::styled(
                &self.message,
                Style::default().fg(Color::Green),
            )),
        ];
        f.render_widget(
            Paragraph::new(body).block(
                Block::default()
                    .title("Estimate answer, Enter to submit")
                    .borders(Borders::ALL),
            ),
            chunks[1],
        );

        let eff = store.effective_difficulty(crate::games::GameId::Approximation);
        let stats = format!(
            "Close {} / {} | mode: {} | train: {}",
            self.correct,
            self.attempts,
            self.diff.label(),
            eff.label()
        );
        f.render_widget(Paragraph::new(stats), chunks[2]);
        draw_help_line(f, chunks[3], "digits + Enter  |  q end session");
    }
}

fn now_ms() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0)
}
