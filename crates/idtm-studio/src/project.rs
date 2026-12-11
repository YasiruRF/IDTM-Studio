use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// Optional `idtm.toml` project manifest stored at the root of an IDTM workspace folder.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectManifest {
    pub name: String,
    #[serde(default = "default_entry")]
    pub entry: String,
    #[serde(default = "default_max_steps")]
    pub max_steps: u64,
}

fn default_entry() -> String {
    "main.idtm".to_string()
}

fn default_max_steps() -> u64 {
    250_000
}

impl ProjectManifest {
    pub fn load_from_dir(dir: &Path) -> Option<Self> {
        let manifest_path = dir.join("idtm.toml");
        let raw = fs::read_to_string(manifest_path).ok()?;
        toml::from_str(&raw).ok()
    }
}

impl Default for ProjectManifest {
    fn default() -> Self {
        Self {
            name: "idtm-project".to_string(),
            entry: default_entry(),
            max_steps: default_max_steps(),
        }
    }
}

/// Persisted list of recently opened `.idtm` files and project folders.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RecentProjectsStore {
    pub recent_files: Vec<PathBuf>,
    pub recent_folders: Vec<PathBuf>,
}

impl RecentProjectsStore {
    const MAX_ENTRIES: usize = 12;

    pub fn load() -> Self {
        let Some(path) = Self::config_file_path() else {
            return Self::default();
        };
        fs::read_to_string(path)
            .ok()
            .and_then(|raw| toml::from_str(&raw).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) {
        let Some(path) = Self::config_file_path() else {
            return;
        };
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(serialized) = toml::to_string_pretty(self) {
            let _ = fs::write(path, serialized);
        }
    }

    pub fn record_file(&mut self, path: PathBuf) {
        self.recent_files.retain(|p| p != &path);
        self.recent_files.insert(0, path);
        self.recent_files.truncate(Self::MAX_ENTRIES);
        self.save();
    }

    pub fn record_folder(&mut self, folder: PathBuf) {
        self.recent_folders.retain(|p| p != &folder);
        self.recent_folders.insert(0, folder);
        self.recent_folders.truncate(Self::MAX_ENTRIES);
        self.save();
    }

    fn config_file_path() -> Option<PathBuf> {
        dirs::config_dir().map(|dir| dir.join("idtm-studio").join("recent.toml"))
    }
}

/// Scans a workspace folder (up to 2 levels deep) for `.idtm` source files.
pub fn scan_workspace_idtm_files(root: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    collect_idtm_files(root, 0, 2, &mut found);
    found.sort();
    found
}

fn collect_idtm_files(dir: &Path, depth: usize, max_depth: usize, out: &mut Vec<PathBuf>) {
    if depth > max_depth {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            let name = path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or_default();
            if !name.starts_with('.') && name != "target" {
                collect_idtm_files(&path, depth + 1, max_depth, out);
            }
        } else if path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|ext| ext.eq_ignore_ascii_case("idtm"))
        {
            out.push(path);
        }
    }
}

/// Reads an `.idtm` file strictly as UTF-8, stripping any optional leading UTF-8 BOM while preserving all CSUR codepoints.
pub fn read_idtm_file(path: &Path) -> Result<String, String> {
    let raw = fs::read_to_string(path)
        .map_err(|err| format!("Failed to read '{}': {err}", path.display()))?;
    Ok(raw.strip_prefix('\u{FEFF}').unwrap_or(&raw).to_string())
}

/// Saves an `.idtm` file as BOM-free UTF-8 preserving exact CSUR Tengwar codepoints.
pub fn write_idtm_file(path: &Path, content: &str) -> Result<(), String> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)
            .map_err(|err| format!("Failed to create directory '{}': {err}", parent.display()))?;
    }
    fs::write(path, content.as_bytes())
        .map_err(|err| format!("Failed to write '{}': {err}", path.display()))
}
