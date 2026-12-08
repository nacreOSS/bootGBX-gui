use std::{
    io,
    process::{Child, Command, ExitStatus, Stdio},
    time::Instant,
};

use anyhow::{Context, Result};

use crate::game_catalog::{Game, LaunchOption};

const PLAYTIME_CHECKPOINT_SECONDS: u64 = 30;

pub(crate) struct GameSession {
    child: Child,
    playtime: PlaytimeTracker,
}

pub(crate) enum GamePoll {
    Running {
        playtime_error: Option<String>,
    },
    Exited {
        status: ExitStatus,
        playtime_error: Option<String>,
    },
    ProcessError {
        error: String,
        playtime_error: Option<String>,
    },
}

struct PlaytimeTracker {
    game_path: std::path::PathBuf,
    metadata_dir: std::path::PathBuf,
    total_before_session: u64,
    started: Instant,
    saved_elapsed: u64,
}

impl GameSession {
    pub(crate) fn launch(emulator: &str, game: &Game, option: &LaunchOption) -> Result<Self> {
        if option.is_new {
            std::fs::create_dir_all(&option.save_dir)
                .with_context(|| format!("create save slot {}", option.save_dir.display()))?;
        }

        let mut command = Command::new(emulator);
        command
            .env("SDL_VIDEODRIVER", "wayland")
            .env("SDL_AUDIODRIVER", "alsa")
            .arg("-C")
            .arg(format!("savegamePath={}", option.save_dir.display()))
            .arg("-C")
            .arg(format!("savestatePath={}", option.save_dir.display()));
        if let Some(state_path) = &option.state_path {
            command.arg("-t").arg(state_path);
        }
        let child = command
            .arg("--fullscreen")
            .arg(&game.path)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .with_context(|| format!("could not start {emulator}"))?;

        Ok(Self {
            child,
            playtime: PlaytimeTracker {
                game_path: game.path.clone(),
                metadata_dir: game.save_dir.clone(),
                total_before_session: game.playtime_seconds,
                started: Instant::now(),
                saved_elapsed: 0,
            },
        })
    }

    pub(crate) fn poll(&mut self, games: &mut [Game]) -> GamePoll {
        match self.child.try_wait() {
            Ok(Some(status)) => GamePoll::Exited {
                status,
                playtime_error: self
                    .checkpoint_playtime(games, true)
                    .err()
                    .map(|error| error.to_string()),
            },
            Ok(None) => GamePoll::Running {
                playtime_error: self
                    .checkpoint_playtime(games, false)
                    .err()
                    .map(|error| error.to_string()),
            },
            Err(error) => GamePoll::ProcessError {
                error: error.to_string(),
                playtime_error: self
                    .checkpoint_playtime(games, true)
                    .err()
                    .map(|error| error.to_string()),
            },
        }
    }

    pub(crate) fn request_exit(&self) -> io::Result<()> {
        // SDL translates SIGTERM into SDL_QUIT, allowing mGBA to flush save data.
        let result = unsafe { libc::kill(self.child.id() as libc::pid_t, libc::SIGTERM) };
        if result == 0 {
            Ok(())
        } else {
            Err(io::Error::last_os_error())
        }
    }

    fn checkpoint_playtime(&mut self, games: &mut [Game], force: bool) -> Result<()> {
        let elapsed = self.playtime.started.elapsed().as_secs();
        if elapsed <= self.playtime.saved_elapsed
            || (!force && elapsed - self.playtime.saved_elapsed < PLAYTIME_CHECKPOINT_SECONDS)
        {
            return Ok(());
        }

        let total_seconds = self.playtime.total_before_session.saturating_add(elapsed);
        let path = self.playtime.metadata_dir.join(".playtime-seconds");
        let temp_path = self
            .playtime
            .metadata_dir
            .join(format!(".playtime-seconds.tmp-{}", std::process::id()));
        if let Err(error) = std::fs::write(&temp_path, format!("{total_seconds}\n"))
            .and_then(|()| std::fs::rename(&temp_path, &path))
        {
            let _ = std::fs::remove_file(&temp_path);
            return Err(error).context("write playtime checkpoint");
        }

        self.playtime.saved_elapsed = elapsed;
        if let Some(game) = games
            .iter_mut()
            .find(|game| game.path == self.playtime.game_path)
        {
            game.playtime_seconds = total_seconds;
        }
        Ok(())
    }
}
