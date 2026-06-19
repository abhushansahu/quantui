use crossterm::event::KeyCode;
use rand::thread_rng;
use rand::Rng;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::widgets::{Block, Borders, Paragraph};
use ratatui::Frame;

use crate::games::{draw_help_line, instant_at_ms, EventWait, GameAction, SessionResult};
use crate::math::Difficulty;

const SIZE: usize = 5;
const ROUNDS: u32 = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Show,
    Recall,
}

pub struct State {
    diff: Difficulty,
    pattern: [bool; 25],
    selected: [bool; 25],
    phase: Phase,
    show_until: u128,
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
            pattern: [false; 25],
            selected: [false; 25],
            phase: Phase::Show,
            show_until: 0,
            round: 0,
            correct: 0,
            attempts: 0,
            cursor: 12,
            message: String::new(),
            finished: false,
        };
        s.new_round();
        s
    }

    fn cell_count(&self) -> usize {
        match self.diff {
            Difficulty::Easy => 3,
            Difficulty::Medium => 5,
            Difficulty::Hard => 7,
        }
    }

    fn show_ms(&self) -> u128 {
        match self.diff {
            Difficulty::Easy => 2500,
            Difficulty::Medium => 1800,
            Difficulty::Hard => 1200,
        }
    }

    fn new_round(&mut self) {
        let mut rng = thread_rng();
        self.pattern = [false; 25];
        self.selected = [false; 25];
        let n = self.cell_count();
        let mut idx: Vec<usize> = (0..25).collect();
        for i in 0..n {
            let j = rng.gen_range(i..25);
            idx.swap(i, j);
        }
        for &i in idx.iter().take(n) {
            self.pattern[i] = true;
        }
        self.phase = Phase::Show;
        self.show_until = now_ms() + self.show_ms();
        self.message = "Memorize highlighted cells (█)".into();
    }

    fn grid_line(highlight: &[bool; 25], sel: &[bool; 25], cur: usize) -> String {
        let mut s = String::new();
        for r in 0..SIZE {
            for c in 0..SIZE {
                let i = r * SIZE + c;
                let ch = if i == cur && sel != highlight {
                    '◉'
                } else if sel[i] {
                    '▣'
                } else if highlight[i] {
                    '█'
                } else {
                    '·'
                };
                s.push(ch);
                s.push(' ');
            }
            s.push('\n');
        }
        s
    }

    fn submit_recall(&mut self) {
        self.attempts += 1;
        let ok = self.pattern == self.selected;
        if ok {
            self.correct += 1;
            self.message = "Perfect recall!".into();
        } else {
            self.message = "Mismatch — study pattern".into();
        }
        self.round += 1;
        if self.round >= ROUNDS {
            self.finished = true;
        } else {
            self.new_round();
        }
    }

    pub fn event_wait(&self) -> EventWait {
        if !self.finished && self.phase == Phase::Show {
            EventWait::Until(instant_at_ms(self.show_until))
        } else {
            EventWait::Input
        }
    }

    pub fn tick(&mut self) {
        if self.finished {
            return;
        }
        if self.phase == Phase::Show && now_ms() >= self.show_until {
            self.phase = Phase::Recall;
            self.message = "Space toggle cell, Enter submit".into();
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
        if self.phase == Phase::Show {
            return GameAction::Continue;
        }
        match code {
            KeyCode::Up | KeyCode::Char('k') => {
                if self.cursor >= SIZE {
                    self.cursor -= SIZE;
                }
                GameAction::Continue
            }
            KeyCode::Down | KeyCode::Char('j') => {
                if self.cursor + SIZE < 25 {
                    self.cursor += SIZE;
                }
                GameAction::Continue
            }
            KeyCode::Left | KeyCode::Char('h') => {
                if self.cursor % SIZE > 0 {
                    self.cursor -= 1;
                }
                GameAction::Continue
            }
            KeyCode::Right | KeyCode::Char('l') => {
                if self.cursor % SIZE < SIZE - 1 {
                    self.cursor += 1;
                }
                GameAction::Continue
            }
            KeyCode::Char(' ') => {
                self.selected[self.cursor] = !self.selected[self.cursor];
                GameAction::Continue
            }
            KeyCode::Enter => {
                self.submit_recall();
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
        let (pat, sel) = match self.phase {
            Phase::Show => (&self.pattern, &[false; 25]),
            Phase::Recall => (&[false; 25], &self.selected),
        };
        let text = format!(
            "Memory Grid — {}/{}\nPhase: {:?}\n\n{}\n{}",
            self.round + 1,
            ROUNDS,
            self.phase,
            Self::grid_line(pat, sel, self.cursor),
            self.message
        );
        f.render_widget(
            Paragraph::new(text).block(Block::default().borders(Borders::ALL)),
            chunks[0],
        );
        draw_help_line(f, chunks[1], "arrows move  space toggle  Enter submit");
    }
}

fn now_ms() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0)
}
