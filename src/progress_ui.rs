use ratatui::layout::Rect;
use ratatui::text::Line;
use ratatui::widgets::{Block, Borders, Paragraph, Wrap};
use ratatui::Frame;

use crate::analytics::ProgressReport;
use crate::storage::Store;

pub const TAB_COUNT: usize = 4;

pub fn tab_title(i: usize) -> &'static str {
    match i {
        0 => "Overview",
        1 => "By game",
        2 => "Coaching",
        3 => "History",
        _ => "?",
    }
}

pub fn draw_progress(
    f: &mut Frame,
    area: Rect,
    report: &ProgressReport,
    store: &Store,
    tab: usize,
    scroll: u16,
) {
    let lines = lines_for_tab(report, store, tab);
    let block = Block::default()
        .title(format!(
            "Progress — {} ({}/{}) | j/k tab  ↑↓ scroll",
            tab_title(tab),
            tab + 1,
            TAB_COUNT
        ))
        .borders(Borders::ALL);

    let text: Vec<Line> = lines
        .into_iter()
        .skip(scroll as usize)
        .map(Line::from)
        .collect();

    f.render_widget(
        Paragraph::new(text).block(block).wrap(Wrap { trim: false }),
        area,
    );
}

fn lines_for_tab(report: &ProgressReport, store: &Store, tab: usize) -> Vec<String> {
    match tab {
        0 => overview_lines(report, store),
        1 => by_game_lines(report),
        2 => coaching_lines(report),
        3 => history_lines(report),
        _ => vec!["Unknown tab".into()],
    }
}

fn overview_lines(report: &ProgressReport, store: &Store) -> Vec<String> {
    let adaptive = if store.settings.adaptive_enabled {
        "ON (per-game)"
    } else {
        "OFF (manual)"
    };
    vec![
        String::new(),
        "=== TRAINING SNAPSHOT ===".into(),
        format!("Total sessions: {}", report.total_sessions),
        format!("Last 7 days: {} sessions", report.sessions_7d),
        format!("Training streak: {} day(s)", report.training_streak_days),
        format!("Overall accuracy: {:.0}%", report.overall_accuracy),
        format!("Global trend: {}", report.global_trend),
        format!("Adaptive difficulty: {}", adaptive),
        String::new(),
        "=== STRONGEST AREAS ===".into(),
        join_or_placeholder(&report.strongest, "Play more games to rank strengths."),
        String::new(),
        "=== NEEDS WORK ===".into(),
        join_or_placeholder(&report.weakest, "No weak spots yet."),
    ]
}

fn by_game_lines(report: &ProgressReport) -> Vec<String> {
    let mut out = vec![String::new(), "=== PER-GAME BREAKDOWN ===".into()];
    if report.insights.is_empty() {
        out.push("No data yet — complete at least one session per game.".into());
        return out;
    }
    for i in &report.insights {
        out.push(format!("--- {}", i.id.title()));
        out.push(format!("  Sessions: {}", i.sessions));
        out.push(format!("  Lifetime accuracy: {:.0}%", i.accuracy));
        out.push(format!("  Recent trend: {}", i.trend));
        out.push(format!("  Train at: {}", i.adaptive_label));
        out.push(format!("  Best score: {}", i.best_score));
        out.push(String::new());
    }
    out
}

fn coaching_lines(report: &ProgressReport) -> Vec<String> {
    let mut out = vec![String::new(), "=== COACHING (how to improve) ===".into()];
    for r in &report.recommendations {
        out.push(format!("• {}", r));
    }
    out
}

fn history_lines(report: &ProgressReport) -> Vec<String> {
    let mut out = vec![
        String::new(),
        "=== RECENT SESSIONS (newest first) ===".into(),
    ];
    if report.recent_sessions.is_empty() {
        out.push("No sessions logged.".into());
    } else {
        for s in &report.recent_sessions {
            out.push(format!("• {}", s));
        }
    }
    out.push(String::new());
    out.push("Tip: compare accuracy over time; aim for upward trend per game.".into());
    out
}

fn join_or_placeholder(items: &[String], empty: &str) -> String {
    if items.is_empty() {
        empty.to_string()
    } else {
        items
            .iter()
            .map(|s| format!("• {}", s))
            .collect::<Vec<_>>()
            .join("\n")
    }
}
