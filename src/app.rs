use std::{
    env,
    path::PathBuf,
    time::{Duration, Instant},
};

use crate::game_catalog::{Game, LaunchOption, SaveKind, scan_games};
use crate::session::{GamePoll, GameSession};
use anyhow::{Context, Result};

pub(crate) const PAGE_SIZE: usize = 6;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum View {
    Library,
    Saves,
}

pub(crate) struct App {
    pub(crate) games_dir: PathBuf,
    pub(crate) saves_dir: PathBuf,
    pub(crate) emulator: String,
    pub(crate) games: Vec<Game>,
    pub(crate) ui_started: Instant,
    pub(crate) view: View,
    pub(crate) selection: usize,
    pub(crate) save_selection: usize,
    pub(crate) launch_options: Vec<LaunchOption>,
    pub(crate) launch_selection: usize,
    pub(crate) message: String,
    pub(crate) mouse: (i32, i32),
    pub(crate) hover_game: Option<usize>,
    pub(crate) hover_launch: Option<usize>,
    pub(crate) quit: bool,
    pub(crate) session: Option<GameSession>,
    pub(crate) start_held: bool,
    pub(crate) back_held: bool,
    pub(crate) left_trigger_pressed: bool,
    pub(crate) right_trigger_pressed: bool,
    pub(crate) exit_chord_since: Option<Instant>,
    pub(crate) exit_chord_sent: bool,
}

impl App {
    pub(crate) fn new() -> Result<Self> {
        let data_root = env::var_os("BOOTGBX_DATA_DIR")
            .map(PathBuf::from)
            .or_else(|| dirs::data_local_dir().map(|path| path.join("bootgbx")))
            .unwrap_or_else(|| PathBuf::from("./bootgbx-data"));
        let games_dir = env::var_os("BOOTGBX_GAMES_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|| data_root.join("games"));
        let saves_dir = env::var_os("BOOTGBX_SAVES_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|| data_root.join("saves"));
        std::fs::create_dir_all(&games_dir)
            .with_context(|| format!("create games directory {}", games_dir.display()))?;
        std::fs::create_dir_all(&saves_dir)
            .with_context(|| format!("create saves directory {}", saves_dir.display()))?;

        let mut app = Self {
            games_dir,
            saves_dir,
            emulator: env::var("BOOTGBX_EMULATOR").unwrap_or_else(|_| "mgba".into()),
            games: Vec::new(),
            ui_started: Instant::now(),
            view: View::Library,
            selection: 0,
            save_selection: 0,
            launch_options: Vec::new(),
            launch_selection: 0,
            message: "READY · INSERT GAMES INTO THE LIBRARY".into(),
            mouse: (-1, -1),
            hover_game: None,
            hover_launch: None,
            quit: false,
            session: None,
            start_held: false,
            back_held: false,
            left_trigger_pressed: false,
            right_trigger_pressed: false,
            exit_chord_since: None,
            exit_chord_sent: false,
        };
        app.refresh();
        Ok(app)
    }

    pub(crate) fn refresh(&mut self) {
        let selected = self.games.get(self.selection).map(|game| game.path.clone());
        self.games = scan_games(&self.games_dir, &self.saves_dir);
        self.selection = selected
            .and_then(|path| self.games.iter().position(|game| game.path == path))
            .unwrap_or_else(|| self.selection.min(self.games.len().saturating_sub(1)));
        self.save_selection = self
            .save_list()
            .len()
            .checked_sub(1)
            .map(|last| self.save_selection.min(last))
            .unwrap_or(0);
        self.message = format!("{} GAME(S) READY · F5 TO RESCAN", self.games.len());
    }

    pub(crate) fn save_list(&self) -> Vec<(usize, usize)> {
        self.games
            .iter()
            .enumerate()
            .flat_map(|(game_index, game)| {
                game.saves
                    .iter()
                    .enumerate()
                    .map(move |(save_index, _)| (game_index, save_index))
            })
            .collect()
    }

    pub(crate) fn begin_launch(&mut self, game_index: usize) {
        if game_index >= self.games.len() || self.session.is_some() {
            return;
        }
        self.selection = game_index;
        self.launch_options = self.build_launch_options(game_index);
        self.launch_selection = 0;
        self.hover_launch = None;
    }

    fn build_launch_options(&self, game_index: usize) -> Vec<LaunchOption> {
        let Some(game) = self.games.get(game_index) else {
            return Vec::new();
        };
        let mut slots: Vec<(String, PathBuf)> = Vec::new();
        for save in &game.saves {
            if !slots.iter().any(|(_, path)| path == &save.slot_dir) {
                slots.push((save.slot_name.clone(), save.slot_dir.clone()));
            }
        }
        slots.sort_by_key(|(name, _)| {
            name.strip_prefix("slot-")
                .and_then(|number| number.parse::<usize>().ok())
                .unwrap_or(usize::MAX)
        });

        let mut options = Vec::new();
        for (slot_name, slot_dir) in slots {
            let slot_saves: Vec<_> = game
                .saves
                .iter()
                .filter(|save| save.slot_dir == slot_dir)
                .collect();
            if slot_saves.iter().any(|save| save.kind == SaveKind::Battery) {
                options.push(LaunchOption {
                    label: format!("CONTINUE · {slot_name}"),
                    save_dir: slot_dir.clone(),
                    state_path: None,
                    is_new: false,
                });
            }
            for save in slot_saves
                .into_iter()
                .filter(|save| save.kind == SaveKind::State)
            {
                options.push(LaunchOption {
                    label: format!(
                        "LOAD {} · {}",
                        save.path.file_name().unwrap_or_default().to_string_lossy(),
                        slot_name
                    ),
                    save_dir: slot_dir.clone(),
                    state_path: Some(save.path.clone()),
                    is_new: false,
                });
            }
        }

        let next_slot = std::fs::read_dir(&game.save_dir)
            .into_iter()
            .flatten()
            .filter_map(|entry| entry.ok())
            .filter_map(|entry| {
                entry
                    .file_name()
                    .to_string_lossy()
                    .strip_prefix("slot-")
                    .and_then(|number| number.parse::<usize>().ok())
            })
            .max()
            .unwrap_or(0)
            + 1;
        options.push(LaunchOption {
            label: format!("START NEW · SLOT-{next_slot:02}"),
            save_dir: game.save_dir.join(format!("slot-{next_slot:02}")),
            state_path: None,
            is_new: true,
        });
        options
    }

    pub(crate) fn launch_selected(&mut self) {
        if self.session.is_some() {
            return;
        }
        let Some(game) = self.games.get(self.selection).cloned() else {
            return;
        };
        let Some(option) = self.launch_options.get(self.launch_selection).cloned() else {
            return;
        };
        match GameSession::launch(&self.emulator, &game, &option) {
            Ok(session) => {
                self.session = Some(session);
                self.message = format!("PLAYING · {}", self.games[self.selection].title);
                self.launch_options.clear();
            }
            Err(error) => self.message = error.to_string(),
        }
    }

    pub(crate) fn poll_game(&mut self) {
        let Some(session) = self.session.as_mut() else {
            return;
        };
        match session.poll(&mut self.games) {
            GamePoll::Running { playtime_error } => {
                if let Some(error) = playtime_error {
                    self.message = format!("COULD NOT SAVE PLAYTIME: {error}");
                }
            }
            GamePoll::Exited {
                status,
                playtime_error,
            } => {
                self.session = None;
                self.message = if status.success() {
                    "GAME CLOSED · BACK IN LIBRARY".into()
                } else {
                    format!("GAME EXITED · {status}")
                };
                self.refresh_saves_only();
                if let Some(error) = playtime_error {
                    self.message = format!("COULD NOT SAVE PLAYTIME: {error}");
                }
            }
            GamePoll::ProcessError {
                error,
                playtime_error,
            } => {
                self.session = None;
                self.message = format!("COULD NOT CHECK GAME PROCESS: {error}");
                if let Some(playtime_error) = playtime_error {
                    self.message
                        .push_str(&format!(" · PLAYTIME: {playtime_error}"));
                }
            }
        }
    }

    pub(crate) fn poll_exit_chord(&mut self) {
        if self.start_held && self.back_held {
            let started = self.exit_chord_since.get_or_insert_with(Instant::now);
            if !self.exit_chord_sent
                && started.elapsed() >= Duration::from_millis(650)
                && let Some(session) = &self.session
            {
                // SDL turns SIGTERM into an SDL_QUIT event so mGBA can flush saves.
                if session.request_exit().is_ok() {
                    self.exit_chord_sent = true;
                    self.message = "CLOSING GAME · SAVING".into();
                }
            }
        } else {
            self.exit_chord_since = None;
            self.exit_chord_sent = false;
        }
    }

    pub(crate) fn refresh_saves_only(&mut self) {
        self.games = scan_games(&self.games_dir, &self.saves_dir);
        self.save_selection = self
            .save_list()
            .len()
            .checked_sub(1)
            .map(|last| self.save_selection.min(last))
            .unwrap_or(0);
    }
}
