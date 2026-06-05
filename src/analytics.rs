use crate::adaptive::{self, trend_label};
use crate::games::GameId;
use crate::storage::{SessionRecord, Store};

#[derive(Clone, Debug)]
pub struct GameInsight {
    pub id: GameId,
    pub sessions: u32,
    pub accuracy: f32,
    pub trend: &'static str,
    pub adaptive_label: String,
    pub best_score: i64,
}

#[derive(Clone, Debug)]
pub struct ProgressReport {
    pub total_sessions: u32,
    pub sessions_7d: u32,
    pub overall_accuracy: f32,
    pub training_streak_days: u32,
    pub global_trend: &'static str,
    pub insights: Vec<GameInsight>,
    pub strongest: Vec<String>,
    pub weakest: Vec<String>,
    pub recommendations: Vec<String>,
    pub recent_sessions: Vec<String>,
}

pub fn build_report(store: &Store) -> ProgressReport {
    let mut insights = Vec::new();
    for g in GameId::ALL {
        let st = store.stats_for(g);
        if st.sessions == 0 {
            continue;
        }
        let acc = st.accuracy_pct();
        let level = store.effective_level(g);
        insights.push(GameInsight {
            id: g,
            sessions: st.sessions,
            accuracy: acc,
            trend: trend_label(&st.recent_accuracy),
            adaptive_label: format!(
                "{} ({:.0}%)",
                adaptive::level_to_difficulty(level).label(),
                level * 100.0
            ),
            best_score: st.best_score,
        });
    }
    insights.sort_by(|a, b| b.accuracy.partial_cmp(&a.accuracy).unwrap());

    let total_sessions = store.history.len() as u32;
    let week_ago = unix_now().saturating_sub(7 * 24 * 3600);
    let sessions_7d = store.history.iter().filter(|s| s.ts >= week_ago).count() as u32;

    let overall_accuracy = if store.history.is_empty() {
        0.0
    } else {
        store.history.iter().map(|s| s.accuracy as f32).sum::<f32>() / store.history.len() as f32
    };

    let global_trend = global_accuracy_trend(&store.history);
    let (strongest, weakest) = rank_strengths(store, &insights);
    let recommendations = coaching_lines(store, &insights);
    let recent_sessions = store
        .history
        .iter()
        .rev()
        .take(12)
        .map(format_session_line)
        .collect();

    ProgressReport {
        total_sessions,
        sessions_7d,
        overall_accuracy,
        training_streak_days: training_streak(&store.history),
        global_trend,
        insights,
        strongest,
        weakest,
        recommendations,
        recent_sessions,
    }
}

fn unix_now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn global_accuracy_trend(history: &[SessionRecord]) -> &'static str {
    if history.len() < 6 {
        return "building baseline";
    }
    let recent: Vec<u8> = history.iter().rev().take(12).map(|s| s.accuracy).collect();
    trend_label(&recent)
}

fn training_streak(history: &[SessionRecord]) -> u32 {
    if history.is_empty() {
        return 0;
    }
    let mut days: Vec<u64> = history.iter().map(|s| s.ts / 86_400).collect();
    days.sort_unstable();
    days.dedup();
    let today = unix_now() / 86_400;
    let mut streak = 0u32;
    let mut day = today;
    loop {
        if days.contains(&day) {
            streak += 1;
            day = day.saturating_sub(1);
        } else if streak == 0 && days.contains(&(today.saturating_sub(1))) {
            day = today.saturating_sub(1);
        } else {
            break;
        }
    }
    streak
}

fn rank_strengths(store: &Store, insights: &[GameInsight]) -> (Vec<String>, Vec<String>) {
    let played: Vec<&GameInsight> = insights.iter().filter(|i| i.sessions > 0).collect();
    let mut strong = Vec::new();
    let mut weak = Vec::new();
    for i in played.iter().take(3) {
        strong.push(format!(
            "{} — {:.0}% lifetime ({})",
            i.id.title(),
            i.accuracy,
            i.trend
        ));
    }
    let mut low: Vec<&GameInsight> = played
        .iter()
        .copied()
        .filter(|i| i.sessions >= 1 && i.accuracy < 72.0)
        .collect();
    low.sort_by(|a, b| a.accuracy.partial_cmp(&b.accuracy).unwrap());
    for i in low.iter().take(3) {
        let lvl = store.effective_level(i.id);
        weak.push(format!(
            "{} — {:.0}% → drill at {:?}",
            i.id.title(),
            i.accuracy,
            adaptive::level_to_difficulty(lvl)
        ));
    }
    if weak.is_empty() && !played.is_empty() {
        weak.push("All played games above 72% — increase difficulty or add 80-in-8".into());
    }
    (strong, weak)
}

fn coaching_lines(store: &Store, insights: &[GameInsight]) -> Vec<String> {
    let mut lines = Vec::new();

    if store.history.is_empty() {
        lines.push("Play 3–5 sessions to unlock personalized coaching.".into());
        lines.push("Goal: 15–30 min/day — mental math + one cognitive game.".into());
        return lines;
    }

    if store.settings.adaptive_enabled {
        lines.push("Adaptive ON: each game adjusts Easy/Med/Hard from your last 8 runs.".into());
    } else {
        lines.push("Adaptive OFF: turn on from main menu for optimal challenge.".into());
    }

    let week_ago = unix_now().saturating_sub(7 * 24 * 3600);
    let week = store.history.iter().filter(|s| s.ts >= week_ago).count();
    if week < 5 {
        lines.push(format!(
            "Consistency: {week} sessions this week — aim for 5+ to track improvement."
        ));
    }

    let mut low: Vec<&GameInsight> = insights
        .iter()
        .filter(|i| i.sessions >= 2 && i.accuracy < 70.0)
        .collect();
    low.sort_by(|a, b| a.accuracy.partial_cmp(&b.accuracy).unwrap());
    for i in low.iter().take(3) {
        lines.push(format!(
            "Priority: {} ({:.0}%, trend: {})",
            i.id.title(),
            i.accuracy,
            i.trend
        ));
    }

    let improving: Vec<&GameInsight> = insights.iter().filter(|i| i.trend == "improving").collect();
    if let Some(i) = improving.first() {
        lines.push(format!("Momentum: {} — keep daily reps.", i.id.title()));
    }

    if store.history.len() >= 10 {
        let early: f32 = store
            .history
            .iter()
            .take(5)
            .map(|s| s.accuracy as f32)
            .sum::<f32>()
            / 5.0;
        let late: f32 = store
            .history
            .iter()
            .rev()
            .take(5)
            .map(|s| s.accuracy as f32)
            .sum::<f32>()
            / 5.0;
        if late >= early + 5.0 {
            lines.push(format!(
                "You're improving: last 5 sessions {:.0}% vs first 5 at {:.0}%.",
                late, early
            ));
        } else if late + 5.0 < early {
            lines
                .push("Recent dip detected — take an easier day or drop manual difficulty.".into());
        }
    }

    lines.push(
        "Interview mix: Arithmetic + Approximation + 80-in-8 daily; Memory Grid + Arrow Storm 2×/week.".into(),
    );
    lines
}

fn format_session_line(s: &SessionRecord) -> String {
    let title = GameId::ALL
        .iter()
        .find(|g| g.key() == s.game)
        .map(|g| g.title())
        .unwrap_or("Unknown");
    format!(
        "{} | {} | {}% | score {}",
        format_ts(s.ts),
        title,
        s.accuracy,
        s.score
    )
}

fn format_ts(ts: u64) -> String {
    let now = unix_now();
    let ago = now.saturating_sub(ts);
    if ago < 3600 {
        format!("{}m ago", ago / 60)
    } else if ago < 86_400 {
        format!("{}h ago", ago / 3600)
    } else {
        format!("{}d ago", ago / 86_400)
    }
}
