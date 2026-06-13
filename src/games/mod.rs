pub mod approximation;
pub mod arithmetic;
pub mod arrow_storm;
pub mod balloon_risk;
pub mod eighty_in_eight;
pub mod fraction_wars;
pub mod memory_grid;
pub mod mental_rotation;
pub mod number_sense;
pub mod percentage_pro;
pub mod reaction_time;
pub mod spot_switch;
pub mod tower_hanoi;

use std::time::{Duration, Instant};

use crossterm::event::KeyCode;
use ratatui::layout::Rect;
use ratatui::Frame;

use crate::math::Difficulty;
use crate::storage::Store;

/// How the main loop should wait for the next frame or input.
#[derive(Clone, Copy, Debug)]
pub enum EventWait {
    /// Block until keyboard input; no periodic wake-ups.
    Input,
    /// Sleep until this instant, then run `tick()` (display may change at deadline).
    Until(Instant),
}

pub(crate) fn instant_at_ms(ms: u128) -> Instant {
    let left = ms.saturating_sub(now_ms());
    Instant::now() + Duration::from_millis(left.min(u128::from(u64::MAX)) as u64)
}

/// Next wake-up when a `{:.1}s` timer display would change.
pub(crate) fn next_decisecond(deadline_ms: u128) -> Instant {
    let left = deadline_ms.saturating_sub(now_ms());
    if left == 0 {
        return Instant::now();
    }
    let rem = left % 100;
    let wait_ms = if rem == 0 { 100 } else { rem };
    Instant::now() + Duration::from_millis(wait_ms as u64)
}

/// Next wake-up when a `{:.0}s` timer display would change.
pub(crate) fn next_whole_second(deadline_ms: u128) -> Instant {
    let left = deadline_ms.saturating_sub(now_ms());
    if left == 0 {
        return Instant::now();
    }
    let rem = left % 1000;
    let wait_ms = if rem == 0 { 1000 } else { rem };
    Instant::now() + Duration::from_millis(wait_ms.min(left) as u64)
}

pub(crate) fn now_ms() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameId {
    Arithmetic,
    NumberSense,
    MentalRotation,
    MemoryGrid,
    SpotSwitch,
    ReactionTime,
    TowerHanoi,
    ArrowStorm,
    BalloonRisk,
    FractionWars,
    PercentagePro,
    EightyInEight,
    Approximation,
}

impl GameId {
    pub const ALL: [GameId; 13] = [
        Self::Arithmetic,
        Self::NumberSense,
        Self::MentalRotation,
        Self::MemoryGrid,
        Self::SpotSwitch,
        Self::ReactionTime,
        Self::TowerHanoi,
        Self::ArrowStorm,
        Self::BalloonRisk,
        Self::FractionWars,
        Self::PercentagePro,
        Self::EightyInEight,
        Self::Approximation,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Self::Arithmetic => "Arithmetic Master",
            Self::NumberSense => "Number Sense",
            Self::MentalRotation => "3D Mental Rotation",
            Self::MemoryGrid => "Memory Grid",
            Self::SpotSwitch => "Spot the Switch",
            Self::ReactionTime => "Reaction Time",
            Self::TowerHanoi => "Tower of Hanoi",
            Self::ArrowStorm => "Arrow Storm",
            Self::BalloonRisk => "Balloon Risk",
            Self::FractionWars => "Fraction Wars",
            Self::PercentagePro => "Percentage Pro",
            Self::EightyInEight => "80 in 8",
            Self::Approximation => "Approximation",
        }
    }

    pub fn subtitle(self) -> &'static str {
        match self {
            Self::Arithmetic => "5 modes: Practice, Speed, Survival, Streak, Blitz",
            Self::NumberSense => "Fermi estimation & magnitude",
            Self::MentalRotation => "Match rotated block layouts",
            Self::MemoryGrid => "Memorize & reproduce patterns",
            Self::SpotSwitch => "Find the changed cell",
            Self::ReactionTime => "Visual & choice RT (ms)",
            Self::TowerHanoi => "Strategic disk puzzle",
            Self::ArrowStorm => "Stroop direction vs label",
            Self::BalloonRisk => "Pump or cash out",
            Self::FractionWars => "Which fraction is larger?",
            Self::PercentagePro => "Percent & reverse percent",
            Self::EightyInEight => "80 questions in 8 minutes",
            Self::Approximation => "5 modes: estimate answers within tolerance",
        }
    }

    pub fn has_modes(self) -> bool {
        matches!(self, Self::Arithmetic | Self::Approximation)
    }

    pub fn key(self) -> &'static str {
        match self {
            Self::Arithmetic => "arithmetic",
            Self::NumberSense => "number_sense",
            Self::MentalRotation => "mental_rotation",
            Self::MemoryGrid => "memory_grid",
            Self::SpotSwitch => "spot_switch",
            Self::ReactionTime => "reaction_time",
            Self::TowerHanoi => "tower_hanoi",
            Self::ArrowStorm => "arrow_storm",
            Self::BalloonRisk => "balloon_risk",
            Self::FractionWars => "fraction_wars",
            Self::PercentagePro => "percentage_pro",
            Self::EightyInEight => "eighty_in_eight",
            Self::Approximation => "approximation",
        }
    }
}

#[derive(Clone, Debug)]
pub struct SessionResult {
    pub score: i64,
    pub correct: u64,
    pub attempts: u64,
    pub summary: String,
}

pub enum GameAction {
    Continue,
    Exit(SessionResult),
}

pub enum Session {
    Arithmetic(arithmetic::State),
    NumberSense(number_sense::State),
    MentalRotation(mental_rotation::State),
    MemoryGrid(memory_grid::State),
    SpotSwitch(spot_switch::State),
    ReactionTime(reaction_time::State),
    TowerHanoi(tower_hanoi::State),
    ArrowStorm(arrow_storm::State),
    BalloonRisk(balloon_risk::State),
    FractionWars(fraction_wars::State),
    PercentagePro(percentage_pro::State),
    EightyInEight(eighty_in_eight::State),
    Approximation(approximation::State),
}

impl Session {
    pub fn new(id: GameId, diff: Difficulty, sub_mode: u8) -> Self {
        match id {
            GameId::Arithmetic => Self::Arithmetic(arithmetic::State::new(diff, sub_mode)),
            GameId::NumberSense => Self::NumberSense(number_sense::State::new(diff)),
            GameId::MentalRotation => Self::MentalRotation(mental_rotation::State::new()),
            GameId::MemoryGrid => Self::MemoryGrid(memory_grid::State::new(diff)),
            GameId::SpotSwitch => Self::SpotSwitch(spot_switch::State::new(diff)),
            GameId::ReactionTime => Self::ReactionTime(reaction_time::State::new()),
            GameId::TowerHanoi => Self::TowerHanoi(tower_hanoi::State::new(diff)),
            GameId::ArrowStorm => Self::ArrowStorm(arrow_storm::State::new(diff)),
            GameId::BalloonRisk => Self::BalloonRisk(balloon_risk::State::new()),
            GameId::FractionWars => Self::FractionWars(fraction_wars::State::new(diff)),
            GameId::PercentagePro => Self::PercentagePro(percentage_pro::State::new(diff)),
            GameId::EightyInEight => Self::EightyInEight(eighty_in_eight::State::new(diff)),
            GameId::Approximation => Self::Approximation(approximation::State::new(diff, sub_mode)),
        }
    }

    pub fn title(&self) -> &'static str {
        match self {
            Self::Arithmetic(s) => s.title(),
            Self::NumberSense(_) => GameId::NumberSense.title(),
            Self::MentalRotation(_) => GameId::MentalRotation.title(),
            Self::MemoryGrid(_) => GameId::MemoryGrid.title(),
            Self::SpotSwitch(_) => GameId::SpotSwitch.title(),
            Self::ReactionTime(_) => GameId::ReactionTime.title(),
            Self::TowerHanoi(_) => GameId::TowerHanoi.title(),
            Self::ArrowStorm(_) => GameId::ArrowStorm.title(),
            Self::BalloonRisk(_) => GameId::BalloonRisk.title(),
            Self::FractionWars(_) => GameId::FractionWars.title(),
            Self::PercentagePro(_) => GameId::PercentagePro.title(),
            Self::EightyInEight(_) => GameId::EightyInEight.title(),
            Self::Approximation(s) => s.title(),
        }
    }

    pub fn on_key(&mut self, code: KeyCode) -> GameAction {
        match self {
            Self::Arithmetic(s) => s.on_key(code),
            Self::NumberSense(s) => s.on_key(code),
            Self::MentalRotation(s) => s.on_key(code),
            Self::MemoryGrid(s) => s.on_key(code),
            Self::SpotSwitch(s) => s.on_key(code),
            Self::ReactionTime(s) => s.on_key(code),
            Self::TowerHanoi(s) => s.on_key(code),
            Self::ArrowStorm(s) => s.on_key(code),
            Self::BalloonRisk(s) => s.on_key(code),
            Self::FractionWars(s) => s.on_key(code),
            Self::PercentagePro(s) => s.on_key(code),
            Self::EightyInEight(s) => s.on_key(code),
            Self::Approximation(s) => s.on_key(code),
        }
    }

    pub fn event_wait(&self) -> EventWait {
        match self {
            Self::Arithmetic(s) => s.event_wait(),
            Self::Approximation(s) => s.event_wait(),
            Self::EightyInEight(s) => s.event_wait(),
            Self::ArrowStorm(s) => s.event_wait(),
            Self::ReactionTime(s) => s.event_wait(),
            Self::MemoryGrid(s) => s.event_wait(),
            Self::SpotSwitch(s) => s.event_wait(),
            _ => EventWait::Input,
        }
    }

    pub fn tick(&mut self) {
        match self {
            Self::Arithmetic(s) => s.tick(),
            Self::NumberSense(s) => s.tick(),
            Self::MentalRotation(_) => {}
            Self::MemoryGrid(s) => s.tick(),
            Self::SpotSwitch(s) => s.tick(),
            Self::ReactionTime(s) => s.tick(),
            Self::TowerHanoi(_) => {}
            Self::ArrowStorm(s) => s.tick(),
            Self::BalloonRisk(_) => {}
            Self::FractionWars(s) => s.tick(),
            Self::PercentagePro(s) => s.tick(),
            Self::EightyInEight(s) => s.tick(),
            Self::Approximation(s) => s.tick(),
        }
    }

    pub fn draw(&self, f: &mut Frame, area: Rect, store: &Store) {
        match self {
            Self::Arithmetic(s) => s.draw(f, area, store),
            Self::NumberSense(s) => s.draw(f, area),
            Self::MentalRotation(s) => s.draw(f, area),
            Self::MemoryGrid(s) => s.draw(f, area),
            Self::SpotSwitch(s) => s.draw(f, area),
            Self::ReactionTime(s) => s.draw(f, area),
            Self::TowerHanoi(s) => s.draw(f, area),
            Self::ArrowStorm(s) => s.draw(f, area),
            Self::BalloonRisk(s) => s.draw(f, area),
            Self::FractionWars(s) => s.draw(f, area),
            Self::PercentagePro(s) => s.draw(f, area),
            Self::EightyInEight(s) => s.draw(f, area),
            Self::Approximation(s) => s.draw(f, area, store),
        }
    }
}

pub fn draw_help_line(f: &mut Frame, area: Rect, text: &str) {
    use ratatui::style::{Color, Modifier, Style};
    use ratatui::text::{Line, Span};
    use ratatui::widgets::Paragraph;
    let line = Line::from(vec![
        Span::styled(
            " Esc ",
            Style::default()
                .fg(Color::Black)
                .bg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        ),
        Span::raw(" back  "),
        Span::raw(text),
    ]);
    f.render_widget(Paragraph::new(line), area);
}
