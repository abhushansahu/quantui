use crossterm::event::KeyCode;
use rand::seq::SliceRandom;
use rand::thread_rng;
use ratatui::Frame;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::widgets::{Block, Borders, Paragraph};

use crate::games::{GameAction, SessionResult, draw_help_line};
use crate::math::BlockShape;

const ROUNDS: u32 = 8;

pub struct State {
    target: BlockShape,
    options: [BlockShape; 4],
    correct_idx: u8,
    round: u32,
    correct: u64,
    attempts: u64,
    message: String,
    finished: bool,
}

impl State {
    pub fn new() -> Self {
        let mut s = Self {
            target: BlockShape::random(&mut thread_rng()),
            options: [
                BlockShape { cells: [false; 16] },
                BlockShape { cells: [false; 16] },
                BlockShape { cells: [false; 16] },
                BlockShape { cells: [false; 16] },
            ],
            correct_idx: 0,
            round: 0,
            correct: 0,
            attempts: 0,
            message: String::new(),
            finished: false,
        };
        s.new_round();
        s
    }

    fn new_round(&mut self) {
        let mut rng = thread_rng();
        self.target = BlockShape::random(&mut rng);
        let rot = self.target.rotate90();
        let rot2 = rot.rotate90();
        let mirror = self.target.mirror();
        let mut opts = vec![rot.clone(), rot2, mirror, BlockShape::random(&mut rng)];
        opts.shuffle(&mut rng);
        self.correct_idx = opts
            .iter()
            .position(|o| o.same_as(&rot))
            .unwrap_or(0) as u8;
        for (i, o) in opts.iter().enumerate().take(4) {
            self.options[i] = o.clone();
        }
        self.message = "Pick the matching rotation (1-4)".into();
    }

    fn pick(&mut self, idx: u8) {
        if self.finished {
            return;
        }
        self.attempts += 1;
        if idx == self.correct_idx {
            self.correct += 1;
            self.message = "Correct!".into();
        } else {
            self.message = format!("Wrong — was option {}", self.correct_idx + 1);
        }
        self.round += 1;
        if self.round >= ROUNDS {
            self.finished = true;
        } else {
            self.new_round();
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
            KeyCode::Char(c @ '1'..='4') => {
                self.pick((c as u8 - b'1') as u8);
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
            .constraints([Constraint::Min(10), Constraint::Length(1)])
            .split(area);
        let mut text = format!(
            "3D Mental Rotation — {}/{}\n\nTARGET:\n{}\n\nOPTIONS:\n",
            self.round + 1,
            ROUNDS,
            self.target.render()
        );
        for (i, o) in self.options.iter().enumerate() {
            text.push_str(&format!("\n[{}]\n{}\n", i + 1, o.render()));
        }
        text.push_str(&format!("\n{}", self.message));
        f.render_widget(
            Paragraph::new(text).block(Block::default().borders(Borders::ALL)),
            chunks[0],
        );
        draw_help_line(f, chunks[1], "1-4 choose  |  q quit");
    }
}
