use crate::games::GameId;
use crate::math::Difficulty;
use crate::storage::GameStats;

/// Per-game skill rating in [0.0, 1.0] (0 = easy band, 1 = hard band).
pub const DEFAULT_LEVEL: f32 = 0.5;
const RECENT_CAP: usize = 8;

pub fn level_to_difficulty(level: f32) -> Difficulty {
    let l = level.clamp(0.0, 1.0);
    if l < 0.34 {
        Difficulty::Easy
    } else if l < 0.67 {
        Difficulty::Medium
    } else {
        Difficulty::Hard
    }
}

pub fn difficulty_to_level(d: Difficulty) -> f32 {
    match d {
        Difficulty::Easy => 0.2,
        Difficulty::Medium => 0.5,
        Difficulty::Hard => 0.8,
    }
}

pub fn accuracy_pct(correct: u64, attempts: u64) -> u8 {
    if attempts == 0 {
        return 0;
    }
    ((correct as f64 / attempts as f64) * 100.0).round() as u8
}

/// Update adaptive rating from latest session accuracy (rolling window).
pub fn apply_session(stats: &mut GameStats, accuracy: u8) {
    stats.recent_accuracy.push(accuracy);
    if stats.recent_accuracy.len() > RECENT_CAP {
        let drop = stats.recent_accuracy.len() - RECENT_CAP;
        stats.recent_accuracy.drain(0..drop);
    }

    let n = stats.recent_accuracy.len();
    if n < 2 {
        return;
    }

    let rolling: f32 =
        stats.recent_accuracy.iter().map(|&a| a as f32).sum::<f32>() / n as f32;

    // Hysteresis: need sustained performance before shifting bands.
    let delta = if rolling >= 88.0 {
        0.12
    } else if rolling >= 75.0 {
        0.05
    } else if rolling < 50.0 {
        -0.14
    } else if rolling < 62.0 {
        -0.06
    } else {
        0.0
    };

    stats.adaptive_level = (stats.adaptive_level + delta).clamp(0.0, 1.0);
}

pub fn effective_level(stats: Option<&GameStats>, manual: Difficulty, adaptive_on: bool) -> f32 {
    if !adaptive_on {
        return difficulty_to_level(manual);
    }
    stats.map(|s| s.adaptive_level).unwrap_or(DEFAULT_LEVEL)
}

pub fn trend_label(recent: &[u8]) -> &'static str {
    if recent.len() < 3 {
        return "building baseline";
    }
    let third = recent.len() / 3;
    let early: f32 = recent[..third].iter().map(|&x| x as f32).sum::<f32>() / third as f32;
    let late: f32 = recent[recent.len() - third..]
        .iter()
        .map(|&x| x as f32)
        .sum::<f32>()
        / third as f32;
    let diff = late - early;
    if diff >= 8.0 {
        "improving"
    } else if diff <= -8.0 {
        "needs focus"
    } else {
        "stable"
    }
}

pub fn next_step_hint(game: GameId, accuracy: u8, level: f32) -> String {
    let diff = level_to_difficulty(level);
    if accuracy >= 85 {
        format!(
            "{}: strong at {:?} — next session may bump difficulty",
            game.title(),
            diff
        )
    } else if accuracy < 55 {
        format!(
            "{}: drill more at {:?} — accuracy below target",
            game.title(),
            diff
        )
    } else {
        format!(
            "{}: keep daily reps at {:?} until 80%+ consistently",
            game.title(),
            diff
        )
    }
}
