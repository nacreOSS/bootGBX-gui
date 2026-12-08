use std::{
    fs,
    hash::Hasher,
    path::{Path, PathBuf},
    time::SystemTime,
};

#[derive(Clone, Debug)]
pub(crate) struct Game {
    pub(crate) path: PathBuf,
    pub(crate) title: String,
    pub(crate) save_dir: PathBuf,
    pub(crate) saves: Vec<SaveFile>,
    pub(crate) playtime_seconds: u64,
}

#[derive(Clone, Debug)]
pub(crate) struct SaveFile {
    pub(crate) path: PathBuf,
    pub(crate) slot_name: String,
    pub(crate) slot_dir: PathBuf,
    pub(crate) kind: SaveKind,
    pub(crate) bytes: u64,
    pub(crate) modified: Option<SystemTime>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum SaveKind {
    Battery,
    State,
}

impl SaveKind {
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Battery => "BATTERY",
            Self::State => "STATE",
        }
    }
}

#[derive(Clone, Debug)]
pub(crate) struct LaunchOption {
    pub(crate) label: String,
    pub(crate) save_dir: PathBuf,
    pub(crate) state_path: Option<PathBuf>,
    pub(crate) is_new: bool,
}

pub(crate) fn scan_games(games_dir: &Path, saves_dir: &Path) -> Vec<Game> {
    let mut paths = match fs::read_dir(games_dir) {
        Ok(entries) => entries
            .filter_map(|entry| entry.ok().map(|entry| entry.path()))
            .filter(|path| {
                path.is_file()
                    && path
                        .extension()
                        .is_some_and(|extension| extension.eq_ignore_ascii_case("gba"))
            })
            .collect::<Vec<_>>(),
        Err(_) => Vec::new(),
    };
    paths.sort_by_key(|path| path.file_name().unwrap_or_default().to_ascii_lowercase());

    paths
        .into_iter()
        .map(|path| {
            let title = path
                .file_stem()
                .unwrap_or_default()
                .to_string_lossy()
                .replace(['_', '-'], " ");
            let save_dir = game_save_dir(saves_dir, &path);
            let _ = fs::create_dir_all(&save_dir);
            import_legacy_saves(&path, saves_dir, &save_dir);
            let saves = find_saves(&path, &save_dir);
            let playtime_seconds = fs::read_to_string(save_dir.join(".playtime-seconds"))
                .ok()
                .and_then(|value| value.trim().parse().ok())
                .unwrap_or(0);
            Game {
                path,
                title,
                save_dir,
                saves,
                playtime_seconds,
            }
        })
        .collect()
}

fn game_save_dir(saves_dir: &Path, game_path: &Path) -> PathBuf {
    let stem = game_path.file_stem().unwrap_or_default().to_string_lossy();
    let mut slug = String::new();
    for ch in stem.chars().flat_map(char::to_lowercase) {
        if ch.is_ascii_alphanumeric() {
            slug.push(ch);
        } else if !slug.ends_with('-') {
            slug.push('-');
        }
        if slug.len() >= 36 {
            break;
        }
    }
    let slug = slug.trim_matches('-');
    let slug = if slug.is_empty() { "game" } else { slug };
    let mut hash = FnvHasher::default();
    hash.write(game_path.to_string_lossy().as_bytes());
    saves_dir.join(format!("{slug}-{:016x}", hash.finish()))
}

fn import_legacy_saves(game_path: &Path, saves_dir: &Path, game_save_dir: &Path) {
    let marker = game_save_dir.join(".legacy-imported");
    if marker.exists() {
        return;
    }
    let legacy = find_legacy_saves(game_path, saves_dir);
    if legacy.is_empty() {
        return;
    }
    let slot_dir = game_save_dir.join("slot-01");
    if fs::create_dir_all(&slot_dir).is_err() {
        return;
    }
    let mut complete = true;
    for save in legacy {
        let target = if save.kind == SaveKind::Battery {
            save.path
                .with_extension("sav")
                .file_name()
                .map(|name| slot_dir.join(name))
        } else {
            save.path.file_name().map(|name| slot_dir.join(name))
        };
        let Some(target) = target else { continue };
        if !target.exists() && fs::copy(save.path, target).is_err() {
            complete = false;
        }
    }
    if complete {
        let _ = fs::write(marker, b"Imported legacy saves\n");
    }
}

fn find_legacy_saves(game_path: &Path, saves_dir: &Path) -> Vec<SaveFile> {
    let Some(stem) = game_path.file_stem() else {
        return Vec::new();
    };
    let stem = stem.to_string_lossy();
    let roots = [
        saves_dir,
        game_path.parent().unwrap_or_else(|| Path::new(".")),
    ];
    let mut saves = Vec::new();
    for directory in roots {
        let Ok(entries) = fs::read_dir(directory) else {
            continue;
        };
        let mut paths = entries
            .flatten()
            .map(|entry| entry.path())
            .collect::<Vec<_>>();
        paths.sort();
        for path in paths {
            if !path.is_file() || !matches_game_stem(&path, &stem) {
                continue;
            }
            let Some(kind) = save_kind(&path) else {
                continue;
            };
            if saves.iter().any(|save: &SaveFile| save.path == path) {
                continue;
            }
            if let Ok(metadata) = fs::metadata(&path) {
                saves.push(SaveFile {
                    slot_name: "legacy".into(),
                    slot_dir: directory.to_path_buf(),
                    path,
                    kind,
                    bytes: metadata.len(),
                    modified: metadata.modified().ok(),
                });
            }
        }
    }
    saves
}

fn find_saves(game_path: &Path, game_save_dir: &Path) -> Vec<SaveFile> {
    let Some(stem) = game_path.file_stem() else {
        return Vec::new();
    };
    let stem = stem.to_string_lossy();
    let Ok(slots) = fs::read_dir(game_save_dir) else {
        return Vec::new();
    };
    let mut saves = Vec::new();
    for slot in slots.flatten() {
        let slot_dir = slot.path();
        if !slot_dir.is_dir() || !slot.file_name().to_string_lossy().starts_with("slot-") {
            continue;
        }
        let Ok(entries) = fs::read_dir(&slot_dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_file() || !matches_game_stem(&path, &stem) {
                continue;
            }
            let Some(kind) = save_kind(&path) else {
                continue;
            };
            if let Ok(metadata) = entry.metadata() {
                saves.push(SaveFile {
                    path,
                    slot_name: slot.file_name().to_string_lossy().into_owned(),
                    slot_dir: slot_dir.clone(),
                    kind,
                    bytes: metadata.len(),
                    modified: metadata.modified().ok(),
                });
            }
        }
    }
    saves.sort_by(|a, b| {
        b.modified
            .cmp(&a.modified)
            .then_with(|| a.slot_name.cmp(&b.slot_name))
            .then_with(|| a.path.cmp(&b.path))
    });
    saves
}

fn matches_game_stem(path: &Path, stem: &str) -> bool {
    path.file_stem()
        .is_some_and(|save_stem| save_stem.to_string_lossy().eq_ignore_ascii_case(stem))
}

fn save_kind(path: &Path) -> Option<SaveKind> {
    let extension = path.extension()?.to_string_lossy().to_ascii_lowercase();
    if extension == "sav" || extension == "srm" {
        Some(SaveKind::Battery)
    } else if extension == "state"
        || extension.strip_prefix("ss").is_some_and(|suffix| {
            !suffix.is_empty() && suffix.chars().all(|ch| ch.is_ascii_digit())
        })
    {
        Some(SaveKind::State)
    } else {
        None
    }
}

#[derive(Default)]
struct FnvHasher(u64);

impl Hasher for FnvHasher {
    fn finish(&self) -> u64 {
        self.0
    }

    fn write(&mut self, bytes: &[u8]) {
        if self.0 == 0 {
            self.0 = 0xcbf29ce484222325;
        }
        for byte in bytes {
            self.0 ^= u64::from(*byte);
            self.0 = self.0.wrapping_mul(0x100000001b3);
        }
    }
}
