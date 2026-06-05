use crossterm::event::KeyCode;
use ratatui::Frame;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::widgets::{Block, Borders, Paragraph};

use crate::games::{GameAction, SessionResult, draw_help_line};
use crate::math::Difficulty;

pub struct State {
    pegs: [Vec<u8>; 3],
    selected_peg: Option<usize>,
    moves: u32,
    min_moves: u32,
    disks: u8,
    message: String,
    won: bool,
}

impl State {
    pub fn new(diff: Difficulty) -> Self {
        let disks = match diff {
            Difficulty::Easy => 3,
            Difficulty::Medium => 4,
            Difficulty::Hard => 5,
        };
        let mut pegs: [Vec<u8>; 3] = [Vec::new(), Vec::new(), Vec::new()];
        for d in (1..=disks).rev() {
            pegs[0].push(d);
        }
        let min_moves = (1u32 << disks) - 1;
        Self {
            pegs,
            selected_peg: None,
            moves: 0,
            min_moves,
            disks,
            message: "Select peg 1-3, move disk to another peg".into(),
            won: false,
        }
    }

    fn try_move(&mut self, to: usize) {
        let Some(from) = self.selected_peg else {
            self.message = "Select source peg first".into();
            return;
        };
        if from == to {
            self.selected_peg = None;
            self.message = "Cancelled".into();
            return;
        }
        let Some(disk) = self.pegs[from].pop() else {
            self.message = "Empty peg".into();
            return;
        };
        if let Some(top) = self.pegs[to].last() {
            if disk > *top {
                self.pegs[from].push(disk);
                self.message = "Cannot place larger on smaller".into();
                return;
            }
        }
        self.pegs[to].push(disk);
        self.moves += 1;
        self.selected_peg = None;
        if self.pegs[2].len() == self.disks as usize {
            self.won = true;
            let eff = (self.min_moves as f32 / self.moves.max(1) as f32) * 100.0;
            self.message = format!(
                "Solved in {} moves (optimal {}) — efficiency {:.0}%",
                self.moves, self.min_moves, eff
            );
        } else {
            self.message = format!("Move {} — select next", self.moves);
        }
    }

    fn render_pegs(&self) -> String {
        let mut s = String::new();
        for p in 0..3 {
            let peg_num = p + 1;
            let mark = if self.selected_peg == Some(p) { '*' } else { ' ' };
            s.push_str(&format!(
                "{mark} Peg {peg_num}: {:?}\n",
                self.pegs[p]
            ));
        }
        s
    }

    pub fn on_key(&mut self, code: KeyCode) -> GameAction {
        if self.won {
            return GameAction::Exit(SessionResult {
                score: (self.min_moves as i64 * 100) / self.moves.max(1) as i64,
                correct: 1,
                attempts: self.moves as u64,
                summary: self.message.clone(),
            });
        }
        match code {
            KeyCode::Char(c @ '1'..='3') => {
                let peg = (c as u8 - b'1') as usize;
                if self.selected_peg.is_none() {
                    if self.pegs[peg].is_empty() {
                        self.message = "Empty peg".into();
                    } else {
                        self.selected_peg = Some(peg);
                        self.message = format!("Selected peg {}", peg + 1);
                    }
                } else {
                    self.try_move(peg);
                    if self.won {
                        return GameAction::Exit(SessionResult {
                            score: (self.min_moves as i64 * 100) / self.moves.max(1) as i64,
                            correct: 1,
                            attempts: self.moves as u64,
                            summary: self.message.clone(),
                        });
                    }
                }
                GameAction::Continue
            }
            KeyCode::Char('q') => GameAction::Exit(SessionResult {
                score: 0,
                correct: 0,
                attempts: self.moves as u64,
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
        let text = format!(
            "Tower of Hanoi ({} disks)\n\n{}\n{}",
            self.disks,
            self.render_pegs(),
            self.message
        );
        f.render_widget(
            Paragraph::new(text).block(Block::default().borders(Borders::ALL)),
            chunks[0],
        );
        draw_help_line(f, chunks[1], "1-3 select/move  |  q quit");
    }
}
