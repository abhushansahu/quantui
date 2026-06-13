use crossterm::event::KeyCode;
use rand::thread_rng;
use rand::Rng;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::widgets::{Block, Borders, Paragraph};
use ratatui::Frame;

use crate::games::{draw_help_line, instant_at_ms, EventWait, GameAction, SessionResult};

const TRIALS: u32 = 10;

enum Phase {
    Wait,
    Go,
    TooEarly,
    Done,
}

pub struct State {
    phase: Phase,
    go_at: u128,
    pressed_at: u128,
    trials_done: u32,
    samples_ms: Vec<u128>,
    message: String,
    finished: bool,
}

impl State {
    pub fn new() -> Self {
        Self {
            phase: Phase::Wait,
            go_at: 0,
            pressed_at: 0,
            trials_done: 0,
            samples_ms: Vec::with_capacity(TRIALS as usize),
            message: "Wait for GREEN — press Space".into(),
            finished: false,
        }
    }

    fn schedule(&mut self) {
        let mut rng = thread_rng();
        let delay = rng.gen_range(800..3500);
        self.go_at = now_ms() + delay;
        self.phase = Phase::Wait;
        self.message = "Wait...".into();
    }

    fn median_ms(&self) -> u128 {
        if self.samples_ms.is_empty() {
            return 0;
        }
        let mut v = self.samples_ms.clone();
        v.sort_unstable();
        v[v.len() / 2]
    }

    pub fn event_wait(&self) -> EventWait {
        if !self.finished && matches!(self.phase, Phase::Wait) && self.go_at > 0 {
            EventWait::Until(instant_at_ms(self.go_at))
        } else {
            EventWait::Input
        }
    }

    pub fn tick(&mut self) {
        if self.finished {
            return;
        }
        if matches!(self.phase, Phase::Wait) && now_ms() >= self.go_at {
            self.phase = Phase::Go;
            self.message = "GO! Press Space".into();
        }
    }

    pub fn on_key(&mut self, code: KeyCode) -> GameAction {
        if self.finished {
            let med = self.median_ms();
            return GameAction::Exit(SessionResult {
                score: med as i64,
                correct: self.trials_done as u64,
                attempts: TRIALS as u64,
                summary: format!("Median RT: {} ms", med),
            });
        }
        match code {
            KeyCode::Char(' ') => match self.phase {
                Phase::Wait => {
                    self.phase = Phase::TooEarly;
                    self.message = "Too early! Press Enter to retry trial".into();
                    GameAction::Continue
                }
                Phase::Go => {
                    self.pressed_at = now_ms();
                    let rt = self.pressed_at.saturating_sub(self.go_at);
                    self.samples_ms.push(rt);
                    self.trials_done += 1;
                    if self.trials_done >= TRIALS {
                        self.phase = Phase::Done;
                        self.finished = true;
                        self.message = format!("Median: {} ms", self.median_ms());
                    } else {
                        self.message = format!("{} ms — trial {}/{}", rt, self.trials_done, TRIALS);
                        self.schedule();
                    }
                    if self.finished {
                        GameAction::Exit(SessionResult {
                            score: self.median_ms() as i64,
                            correct: self.trials_done as u64,
                            attempts: TRIALS as u64,
                            summary: self.message.clone(),
                        })
                    } else {
                        GameAction::Continue
                    }
                }
                Phase::TooEarly => GameAction::Continue,
                Phase::Done => GameAction::Continue,
            },
            KeyCode::Enter if matches!(self.phase, Phase::TooEarly) => {
                self.schedule();
                GameAction::Continue
            }
            KeyCode::Char('q') => GameAction::Exit(SessionResult {
                score: self.median_ms() as i64,
                correct: self.trials_done as u64,
                attempts: self.trials_done as u64,
                summary: "Quit".into(),
            }),
            _ => {
                if matches!(self.phase, Phase::Wait | Phase::TooEarly) && self.go_at == 0 {
                    self.schedule();
                }
                GameAction::Continue
            }
        }
    }

    pub fn draw(&self, f: &mut Frame, area: Rect) {
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Min(6), Constraint::Length(1)])
            .split(area);
        let indicator = match self.phase {
            Phase::Go => "*** GO ***",
            Phase::Wait => "... wait ...",
            Phase::TooEarly => "!! EARLY !!",
            Phase::Done => "DONE",
        };
        let text = format!(
            "Reaction Time — trial {}/{}\n\n{}\n\n{}\n\nSamples: {:?}",
            self.trials_done + 1,
            TRIALS,
            indicator,
            self.message,
            self.samples_ms
        );
        f.render_widget(
            Paragraph::new(text).block(Block::default().borders(Borders::ALL)),
            chunks[0],
        );
        draw_help_line(f, chunks[1], "Space on green  |  q quit");
    }
}

impl State {
    pub fn ensure_started(&mut self) {
        if self.go_at == 0 {
            self.schedule();
        }
    }
}

fn now_ms() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0)
}
