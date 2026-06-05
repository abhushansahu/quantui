use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

use crate::adaptive::{self, DEFAULT_LEVEL};
use crate::games::GameId;
use crate::math::Difficulty;

const HISTORY_CAP: usize = 250;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SessionRecord {
    pub ts: u64,
    pub game: String,
    pub score: i64,
    pub correct: u64,
    pub attempts: u64,
    pub accuracy: u8,
    /// Adaptive level snapshot at session start (0..1).
    pub difficulty_level: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GameStats {
    pub sessions: u32,
    pub best_score: i64,
    pub last_score: i64,
    pub total_correct: u64,
    pub total_attempts: u64,
    #[serde(default = "default_adaptive_level")]
    pub adaptive_level: f32,
    #[serde(default)]
    pub recent_accuracy: Vec<u8>,
}

fn default_adaptive_level() -> f32 {
    DEFAULT_LEVEL
}

impl Default for GameStats {
    fn default() -> Self {
        Self {
            sessions: 0,
            best_score: 0,
            last_score: 0,
            total_correct: 0,
            total_attempts: 0,
            adaptive_level: DEFAULT_LEVEL,
            recent_accuracy: Vec::new(),
        }
    }
}

impl GameStats {
    pub fn accuracy_pct(&self) -> f32 {
        if self.total_attempts == 0 {
            return 0.0;
        }
        ((self.total_correct as f64 / self.total_attempts as f64) * 100.0) as f32
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Settings {
    pub difficulty: u8,
    pub sound_hints: bool,
    #[serde(default = "default_adaptive_on")]
    pub adaptive_enabled: bool,
}

fn default_adaptive_on() -> bool {
    true
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            difficulty: 1,
            sound_hints: false,
            adaptive_enabled: true,
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Store {
    pub settings: Settings,
    pub by_game: HashMap<String, GameStats>,
    #[serde(default)]
    pub history: Vec<SessionRecord>,
}

impl Store {
    pub fn load() -> Self {
        load_path()
            .and_then(|p| fs::read_to_string(p).ok())
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) {
        if let Some(path) = data_file("stats.json") {
            if let Some(parent) = path.parent() {
                let _ = fs::create_dir_all(parent);
            }
            if let Ok(json) = serde_json::to_string_pretty(self) {
                let _ = fs::write(path, json);
            }
        }
    }

    pub fn manual_difficulty(&self) -> Difficulty {
        match self.settings.difficulty {
            0 => Difficulty::Easy,
            2 => Difficulty::Hard,
            _ => Difficulty::Medium,
        }
    }

    pub fn effective_difficulty(&self, game: GameId) -> Difficulty {
        let level = adaptive::effective_level(
            self.by_game.get(game.key()),
            self.manual_difficulty(),
            self.settings.adaptive_enabled,
        );
        adaptive::level_to_difficulty(level)
    }

    pub fn effective_level(&self, game: GameId) -> f32 {
        adaptive::effective_level(
            self.by_game.get(game.key()),
            self.manual_difficulty(),
            self.settings.adaptive_enabled,
        )
    }

    pub fn record(
        &mut self,
        id: GameId,
        score: i64,
        correct: u64,
        attempts: u64,
        level_at_start: f32,
    ) -> String {
        let key = id.key().to_string();
        let accuracy = adaptive::accuracy_pct(correct, attempts);

        let e = self.by_game.entry(key.clone()).or_default();
        let prev_diff = adaptive::level_to_difficulty(e.adaptive_level);
        e.sessions += 1;
        e.last_score = score;
        if score > e.best_score {
            e.best_score = score;
        }
        e.total_correct += correct;
        e.total_attempts += attempts;

        if self.settings.adaptive_enabled {
            adaptive::apply_session(e, accuracy);
        }

        let new_diff = adaptive::level_to_difficulty(e.adaptive_level);
        let hint = if self.settings.adaptive_enabled && prev_diff != new_diff {
            format!(" | Next: {}", new_diff.label())
        } else {
            String::new()
        };

        self.history.push(SessionRecord {
            ts: unix_now(),
            game: key,
            score,
            correct,
            attempts,
            accuracy,
            difficulty_level: level_at_start,
        });
        if self.history.len() > HISTORY_CAP {
            let drop = self.history.len() - HISTORY_CAP;
            self.history.drain(0..drop);
        }

        format!("{}% accuracy{hint}", accuracy)
    }

    pub fn stats_for(&self, id: GameId) -> GameStats {
        self.by_game.get(id.key()).cloned().unwrap_or_default()
    }

    pub fn toggle_adaptive(&mut self) -> bool {
        self.settings.adaptive_enabled = !self.settings.adaptive_enabled;
        self.save();
        self.settings.adaptive_enabled
    }
}

fn unix_now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn project_dir() -> Option<PathBuf> {
    ProjectDirs::from("", "", "quantui").map(|d| d.config_dir().to_path_buf())
}

fn data_file(name: &str) -> Option<PathBuf> {
    project_dir().map(|d| d.join(name))
}

fn load_path() -> Option<PathBuf> {
    data_file("stats.json")
}
