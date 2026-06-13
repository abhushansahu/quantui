use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use ratatui::backend::CrosstermBackend;
use ratatui::layout::{Constraint, Direction, Layout};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, List, ListItem, ListState, Paragraph, Wrap};
use ratatui::Frame;
use std::io;
use std::time::{Duration, Instant};

use crate::adaptive;
use crate::analytics::{build_report, ProgressReport};
use crate::games::{GameAction, GameId, Session};
use crate::progress_ui::{self, TAB_COUNT};
use crate::storage::Store;

const TICK: Duration = Duration::from_millis(50);

pub enum Route {
    MainMenu,
    GamePicker,
    ModePicker { game: GameId },
    Playing { id: GameId, session: Session },
    Progress { tab: usize, scroll: u16 },
    Help,
}

pub struct App {
    pub route: Route,
    pub store: Store,
    pub menu_state: ListState,
    pub picker_state: ListState,
    pub mode_state: ListState,
    pub should_quit: bool,
    pub flash: String,
    dirty: bool,
    progress_report: Option<ProgressReport>,
    picker_items: Vec<String>,
}

impl App {
    pub fn new() -> Self {
        let mut menu_state = ListState::default();
        menu_state.select(Some(0));
        let mut picker_state = ListState::default();
        picker_state.select(Some(0));
        let mut mode_state = ListState::default();
        mode_state.select(Some(0));
        Self {
            route: Route::MainMenu,
            store: Store::load(),
            menu_state,
            picker_state,
            mode_state,
            should_quit: false,
            flash: String::new(),
            dirty: true,
            progress_report: None,
            picker_items: Vec::new(),
        }
    }

    fn needs_animation(&self) -> bool {
        matches!(
            &self.route,
            Route::Playing {
                session,
                ..
            } if session.needs_animation()
        )
    }

    fn mark_dirty(&mut self) {
        self.dirty = true;
    }

    fn refresh_picker_items(&mut self) {
        self.picker_items = GameId::ALL
            .iter()
            .map(|g| {
                let st = self.store.stats_for(*g);
                let diff = self.store.effective_difficulty(*g);
                let trend = adaptive::trend_label(&st.recent_accuracy);
                format!(
                    "{} — {} | {:.0}% | {} | best {}",
                    g.title(),
                    diff.label(),
                    st.accuracy_pct(),
                    trend,
                    st.best_score
                )
            })
            .collect();
    }

    fn refresh_progress_report(&mut self) {
        self.progress_report = Some(build_report(&self.store));
    }

    fn enter_game_picker(&mut self) {
        self.refresh_picker_items();
        self.route = Route::GamePicker;
        self.mark_dirty();
    }

    fn enter_progress(&mut self) {
        self.refresh_progress_report();
        self.route = Route::Progress { tab: 0, scroll: 0 };
        self.mark_dirty();
    }

    pub fn difficulty_label(&self) -> String {
        if self.store.settings.adaptive_enabled {
            "Adaptive".to_string()
        } else {
            self.store.manual_difficulty().label().to_string()
        }
    }

    pub fn cycle_manual_difficulty(&mut self) {
        if self.store.settings.adaptive_enabled {
            self.flash = "Disable adaptive (main menu) to set manual difficulty".into();
            self.mark_dirty();
            return;
        }
        self.store.settings.difficulty = (self.store.settings.difficulty + 1) % 3;
        self.store.save();
        self.flash = format!("Manual: {}", self.store.manual_difficulty().label());
        self.mark_dirty();
    }

    pub fn toggle_adaptive(&mut self) {
        let on = self.store.toggle_adaptive();
        self.flash = if on {
            "Adaptive difficulty ON — per-game tuning".into()
        } else {
            format!(
                "Adaptive OFF — fixed at {}",
                self.store.manual_difficulty().label()
            )
        };
        self.mark_dirty();
    }

    pub fn run(
        &mut self,
        terminal: &mut ratatui::Terminal<CrosstermBackend<io::Stdout>>,
    ) -> io::Result<()> {
        let mut last_tick = Instant::now();
        loop {
            if self.needs_animation() {
                terminal.draw(|f| self.draw(f))?;
                self.dirty = false;

                let timeout = TICK.saturating_sub(last_tick.elapsed());
                if event::poll(timeout)? {
                    if let Event::Key(key) = event::read()? {
                        if key.kind == KeyEventKind::Press {
                            self.on_key(key.code);
                        }
                    }
                }
                if last_tick.elapsed() >= TICK {
                    self.tick();
                    last_tick = Instant::now();
                    if !self.needs_animation() {
                        self.mark_dirty();
                    }
                }
            } else {
                if self.dirty {
                    terminal.draw(|f| self.draw(f))?;
                    self.dirty = false;
                }
                if event::poll(Duration::MAX)? {
                    if let Event::Key(key) = event::read()? {
                        if key.kind == KeyEventKind::Press {
                            self.on_key(key.code);
                        }
                    }
                }
            }
            if self.should_quit {
                break;
            }
        }
        Ok(())
    }

    fn tick(&mut self) {
        if let Route::Playing { session, .. } = &mut self.route {
            session.tick();
            if let Session::ReactionTime(s) = session {
                s.ensure_started();
            }
        }
    }

    fn on_key(&mut self, code: KeyCode) {
        if let Route::Playing { id, session } = &mut self.route {
            match session.on_key(code) {
                GameAction::Continue => {
                    self.mark_dirty();
                    return;
                }
                GameAction::Exit(result) => {
                    let level = self.store.effective_level(*id);
                    let acc_msg = self.store.record(
                        *id,
                        result.score,
                        result.correct,
                        result.attempts,
                        level,
                    );
                    let hint = adaptive::next_step_hint(
                        *id,
                        adaptive::accuracy_pct(result.correct, result.attempts),
                        self.store.effective_level(*id),
                    );
                    self.flash = format!("{} | {} | {}", result.summary, acc_msg, hint);
                    self.enter_game_picker();
                }
            }
            return;
        }

        if let Route::Progress { tab, scroll } = &mut self.route {
            match code {
                KeyCode::Left | KeyCode::Char('h') => {
                    *tab = tab.saturating_sub(1);
                    *scroll = 0;
                }
                KeyCode::Right | KeyCode::Char('l') => {
                    *tab = (*tab + 1).min(TAB_COUNT - 1);
                    *scroll = 0;
                }
                KeyCode::Up | KeyCode::Char('k') => *scroll = scroll.saturating_sub(1),
                KeyCode::Down | KeyCode::Char('j') => *scroll = scroll.saturating_add(1),
                KeyCode::Char('q') | KeyCode::Esc => self.route = Route::MainMenu,
                _ => {}
            }
            self.mark_dirty();
            return;
        }

        self.nav_key(code);
    }

    fn nav_key(&mut self, code: KeyCode) {
        match code {
            KeyCode::Char('q') | KeyCode::Esc => match &self.route {
                Route::MainMenu => self.should_quit = true,
                Route::Help => self.route = Route::MainMenu,
                Route::ModePicker { .. } => self.route = Route::GamePicker,
                Route::GamePicker => self.route = Route::MainMenu,
                Route::Progress { .. } => self.route = Route::MainMenu,
                Route::Playing { .. } => {}
            },
            KeyCode::Char('?') => self.route = Route::Help,
            KeyCode::Char('p') => self.enter_progress(),
            KeyCode::Char('a') => self.toggle_adaptive(),
            KeyCode::Char('d') => self.cycle_manual_difficulty(),
            KeyCode::Up | KeyCode::Char('k') => self.move_sel(-1),
            KeyCode::Down | KeyCode::Char('j') => self.move_sel(1),
            KeyCode::Enter => self.confirm(),
            _ => return,
        }
        self.mark_dirty();
    }

    fn move_sel(&mut self, delta: i8) {
        match &self.route {
            Route::MainMenu => Self::scroll_list(&mut self.menu_state, 5, delta),
            Route::GamePicker => {
                Self::scroll_list(&mut self.picker_state, GameId::ALL.len(), delta)
            }
            Route::ModePicker { .. } => Self::scroll_list(&mut self.mode_state, 5, delta),
            _ => {}
        }
    }

    fn scroll_list(state: &mut ListState, len: usize, delta: i8) {
        let i = state.selected().unwrap_or(0) as i8;
        let next = (i + delta).clamp(0, (len.saturating_sub(1)) as i8) as usize;
        state.select(Some(next));
    }

    fn confirm(&mut self) {
        match &self.route {
            Route::MainMenu => match self.menu_state.selected().unwrap_or(0) {
                0 => self.enter_game_picker(),
                1 => self.enter_progress(),
                2 => self.toggle_adaptive(),
                3 => self.cycle_manual_difficulty(),
                4 => self.should_quit = true,
                _ => return,
            },
            Route::GamePicker => {
                let idx = self.picker_state.selected().unwrap_or(0);
                let game = GameId::ALL[idx];
                if game.has_modes() {
                    self.route = Route::ModePicker { game };
                } else {
                    self.start_game(game, 0);
                }
            }
            Route::ModePicker { game } => {
                let mode = self.mode_state.selected().unwrap_or(0) as u8;
                self.start_game(*game, mode);
            }
            Route::Help => self.route = Route::MainMenu,
            Route::Progress { .. } | Route::Playing { .. } => return,
        }
        self.mark_dirty();
    }

    fn start_game(&mut self, game: GameId, sub_mode: u8) {
        let diff = self.store.effective_difficulty(game);
        let session = Session::new(game, diff, sub_mode);
        self.route = Route::Playing { id: game, session };
        self.flash = format!("{} @ {}", game.title(), diff.label());
        self.mark_dirty();
    }

    pub fn draw(&mut self, f: &mut Frame) {
        let size = f.area();
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(3),
                Constraint::Min(0),
                Constraint::Length(2),
            ])
            .split(size);

        let adaptive_flag = if self.store.settings.adaptive_enabled {
            "Adaptive ON"
        } else {
            "Adaptive OFF"
        };
        let title = Line::from(vec![
            Span::styled(
                " quanTUI ",
                Style::default()
                    .fg(Color::Black)
                    .bg(Color::Cyan)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw(format!(
                "  |  {adaptive_flag}  |  Train: {}",
                self.difficulty_label()
            )),
        ]);
        f.render_widget(Paragraph::new(title), chunks[0]);

        match &self.route {
            Route::Playing { session, .. } => {
                session.draw(f, chunks[1], &self.store);
            }
            Route::Help => self.draw_help(f, chunks[1]),
            Route::Progress { tab, scroll } => {
                let report = self
                    .progress_report
                    .get_or_insert_with(|| build_report(&self.store));
                progress_ui::draw_progress(f, chunks[1], report, &self.store, *tab, *scroll);
            }
            Route::ModePicker { .. } => self.draw_modes(f, chunks[1]),
            Route::GamePicker => self.draw_picker(f, chunks[1]),
            Route::MainMenu => self.draw_main(f, chunks[1]),
        }

        let footer = match &self.route {
            Route::Progress { .. } => {
                "←/→ tabs  ↑↓ scroll  Esc back".to_string()
            }
            _ => format!(
                "j/k move Enter select  a adaptive  d difficulty  p progress  ? help  q quit  |  {}",
                self.flash
            ),
        };
        f.render_widget(Paragraph::new(footer).wrap(Wrap { trim: true }), chunks[2]);
    }

    fn draw_main(&mut self, f: &mut Frame, area: ratatui::layout::Rect) {
        let adaptive = if self.store.settings.adaptive_enabled {
            "ON"
        } else {
            "OFF"
        };
        let items = vec![
            ListItem::new("Play assessments"),
            ListItem::new("Progress & analysis"),
            ListItem::new(format!("Toggle adaptive (currently {adaptive})")),
            ListItem::new(format!(
                "Manual difficulty: {} (when adaptive off)",
                self.store.manual_difficulty().label()
            )),
            ListItem::new("Quit"),
        ];
        let list = List::new(items)
            .block(Block::default().title("Main menu").borders(Borders::ALL))
            .highlight_style(Style::default().add_modifier(Modifier::REVERSED));
        f.render_stateful_widget(list, area, &mut self.menu_state);
    }

    fn draw_picker(&mut self, f: &mut Frame, area: ratatui::layout::Rect) {
        if self.picker_items.is_empty() {
            self.refresh_picker_items();
        }
        let list = List::new(
            self.picker_items
                .iter()
                .map(|label| ListItem::new(label.as_str())),
        )
        .block(
            Block::default()
                .title("13 assessments (difficulty = your adaptive level)")
                .borders(Borders::ALL),
        )
        .highlight_style(Style::default().add_modifier(Modifier::REVERSED));
        f.render_stateful_widget(list, area, &mut self.picker_state);
    }

    fn draw_modes(&mut self, f: &mut Frame, area: ratatui::layout::Rect) {
        let game = match &self.route {
            Route::ModePicker { game } => *game,
            _ => GameId::Arithmetic,
        };
        let modes = [
            "Practice",
            "Speed Drill",
            "Survival",
            "Perfect Streak",
            "Blitz",
        ];
        let items: Vec<ListItem> = modes.iter().map(|m| ListItem::new(*m)).collect();
        let list = List::new(items)
            .block(
                Block::default()
                    .title(format!("{} — mode", game.title()))
                    .borders(Borders::ALL),
            )
            .highlight_style(Style::default().add_modifier(Modifier::REVERSED));
        f.render_stateful_widget(list, area, &mut self.mode_state);
    }

    fn draw_help(&self, f: &mut Frame, area: ratatui::layout::Rect) {
        let text = "quanTUI — quant interview prep\n\n\
            ADAPTIVE DIFFICULTY (a):\n\
            Each game tracks your last 8 session accuracies.\n\
            ≥88% rolling → harder band | <50% → easier band.\n\
            Optimal challenge = faster improvement.\n\n\
            PROGRESS (main menu):\n\
            Overview, per-game stats, coaching tips, session history.\n\
            Use ←/→ to switch tabs, ↑↓ to scroll.\n\n\
            GOAL: 15–30 min/day. Watch trends, drill weak games.\n\n\
            Data: ~/.config/quantui/stats.json (offline).";
        f.render_widget(
            Paragraph::new(text)
                .block(Block::default().title("Help").borders(Borders::ALL))
                .wrap(Wrap { trim: true }),
            area,
        );
    }
}
