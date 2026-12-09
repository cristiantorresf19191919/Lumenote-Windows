use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeSet,
    io::Read,
    path::{Path, PathBuf},
};
#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub schema: u32,
    pub root: PathBuf,
    pub recent: Option<PathBuf>,
    pub theme: String,
    pub font_size: f32,
    pub mode: String,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            schema: 1,
            root: directories::UserDirs::new()
                .map(|d| d.document_dir().unwrap_or(d.home_dir()).to_owned())
                .unwrap_or_else(|| PathBuf::from("."))
                .join("Lumenote"),
            recent: None,
            theme: "Dark".into(),
            font_size: 18.,
            mode: "Pages".into(),
        }
    }
}
pub fn config_path() -> PathBuf {
    directories::ProjectDirs::from("com", "CristianScript", "LumenoteWindows")
        .map(|d| d.config_dir().join("settings.json"))
        .unwrap_or_else(|| PathBuf::from("lumenote-settings.json"))
}
pub fn atomic_write(path: &Path, data: &[u8]) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let temp = path.with_extension(format!("tmp-{}", std::process::id()));
    std::fs::write(&temp, data).map_err(|e| e.to_string())?;
    #[cfg(windows)]
    {
        crate::platform::replace_file(&temp, path)?;
    }
    #[cfg(not(windows))]
    {
        std::fs::rename(temp, path).map_err(|e| e.to_string())?;
    }
    Ok(())
}
impl Settings {
    pub fn load() -> Result<Self, String> {
        let path = config_path();
        if !path.exists() {
            return Ok(Self::default());
        }
        let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
        let mut s: Self = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
        if s.schema > 1 {
            return Err("Settings need a newer Lumenote".into());
        }
        s.font_size = s.font_size.clamp(12., 32.);
        Ok(s)
    }
    pub fn save(&self) -> Result<(), String> {
        atomic_write(
            &config_path(),
            &serde_json::to_vec_pretty(self).map_err(|e| e.to_string())?,
        )
    }
}
pub struct Vault {
    pub root: PathBuf,
}
fn hash(path: &Path) -> String {
    let mut hash = 14695981039346656037u64;
    for b in path.to_string_lossy().bytes() {
        hash ^= b as u64;
        hash = hash.wrapping_mul(1099511628211);
    }
    format!("{hash:016x}")
}
impl Vault {
    pub fn open(path: &Path) -> Result<Self, String> {
        std::fs::create_dir_all(path).map_err(|e| e.to_string())?;
        Ok(Self {
            root: path.canonicalize().map_err(|e| e.to_string())?,
        })
    }
    pub fn contained(&self, path: &Path) -> bool {
        if path.exists() {
            path.canonicalize().is_ok_and(|p| p.starts_with(&self.root))
        } else {
            path.parent()
                .and_then(|p| p.canonicalize().ok())
                .is_some_and(|p| p.starts_with(&self.root))
        }
    }
    pub fn notes(&self) -> Result<Vec<PathBuf>, String> {
        let mut pending = vec![self.root.clone()];
        let mut visited = BTreeSet::new();
        let mut notes = vec![];
        while let Some(folder) = pending.pop() {
            let canonical = folder.canonicalize().map_err(|e| e.to_string())?;
            if !canonical.starts_with(&self.root) || !visited.insert(canonical) {
                continue;
            }
            if visited.len() > 1000 {
                return Err("Vault has too many folders".into());
            }
            for entry in std::fs::read_dir(folder).map_err(|e| e.to_string())? {
                let path = entry.map_err(|e| e.to_string())?.path();
                let name = path.file_name().unwrap_or_default().to_string_lossy();
                if name.starts_with('.') || name == "attachments" {
                    continue;
                }
                if path.is_dir() {
                    pending.push(path);
                } else if path
                    .extension()
                    .is_some_and(|e| e.eq_ignore_ascii_case("md"))
                    && self.contained(&path)
                {
                    notes.push(path);
                }
                if notes.len() > 10000 {
                    return Err("Vault exceeds 10,000 notes".into());
                }
            }
        }
        notes.sort();
        Ok(notes)
    }
    pub fn read(&self, path: &Path) -> Result<String, String> {
        if !self.contained(path) {
            return Err("Note is outside the vault".into());
        }
        let mut text = String::new();
        std::fs::File::open(path)
            .map_err(|e| e.to_string())?
            .take(16 * 1024 * 1024 + 1)
            .read_to_string(&mut text)
            .map_err(|e| e.to_string())?;
        if text.len() > 16 * 1024 * 1024 {
            return Err("Note exceeds 16 MiB".into());
        }
        Ok(text)
    }
    pub fn create(&self, title: &str) -> Result<PathBuf, String> {
        validate_name(title)?;
        let path = self.root.join(format!("{}.md", title.trim()));
        if path.exists() {
            return Err("A note with that name already exists".into());
        }
        atomic_write(&path, b"")?;
        Ok(path)
    }
    pub fn rename(&self, path: &Path, title: &str) -> Result<PathBuf, String> {
        if !self.contained(path) {
            return Err("Note is outside the vault".into());
        }
        validate_name(title)?;
        let out = path.with_file_name(format!("{}.md", title.trim()));
        if out == path {
            return Ok(out);
        }
        if out.exists() {
            return Err("A note with that name already exists".into());
        }
        std::fs::rename(path, &out).map_err(|e| e.to_string())?;
        Ok(out)
    }
    pub fn save(&self, path: &Path, text: &str) -> Result<(), String> {
        if !self.contained(path) {
            return Err("Note is outside the vault".into());
        }
        if text.len() > 16 * 1024 * 1024 {
            return Err("Note exceeds 16 MiB".into());
        }
        if path.exists() {
            let previous = self.read(path)?;
            if previous == text {
                return Ok(());
            }
            let history = self.root.join(".history").join(hash(path));
            std::fs::create_dir_all(&history).map_err(|e| e.to_string())?;
            let stamp = chrono::Utc::now().timestamp_nanos_opt().unwrap_or_default();
            atomic_write(&history.join(format!("{stamp}.md")), previous.as_bytes())?;
        }
        atomic_write(path, text.as_bytes())
    }
    pub fn trash(&self, path: &Path) -> Result<PathBuf, String> {
        if !self.contained(path) {
            return Err("Note is outside the vault".into());
        }
        let dir = self.root.join(".trash");
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let out = dir.join(format!(
            "{}-{}",
            chrono::Utc::now().timestamp_millis(),
            path.file_name().unwrap_or_default().to_string_lossy()
        ));
        std::fs::rename(path, &out).map_err(|e| e.to_string())?;
        Ok(out)
    }
    pub fn history(&self, path: &Path) -> Vec<PathBuf> {
        let dir = self.root.join(".history").join(hash(path));
        let mut values: Vec<_> = std::fs::read_dir(dir)
            .into_iter()
            .flatten()
            .filter_map(Result::ok)
            .map(|e| e.path())
            .collect();
        values.sort();
        values.reverse();
        values.truncate(50);
        values
    }
    pub fn paste_image(&self) -> Result<String, String> {
        let mut clipboard = arboard::Clipboard::new().map_err(|e| e.to_string())?;
        let image=clipboard.get_image().map_err(|_|"No image in the clipboard. Copy a screenshot first (Ctrl+Print Screen or Win+Shift+S), then paste.".to_owned())?;
        if image.width == 0
            || image.height == 0
            || image.width.saturating_mul(image.height) > 32_000_000
        {
            return Err("Screenshot exceeds 32 megapixels".into());
        }
        let dir = self.root.join("attachments");
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let name = format!(
            "Screenshot-{}.png",
            chrono::Utc::now().timestamp_nanos_opt().unwrap_or_default()
        );
        let path = dir.join(&name);
        image::save_buffer_with_format(
            path,
            &image.bytes,
            image.width as u32,
            image.height as u32,
            image::ColorType::Rgba8,
            image::ImageFormat::Png,
        )
        .map_err(|e| e.to_string())?;
        Ok(format!("attachments/{name}"))
    }
}
pub fn validate_name(name: &str) -> Result<(), String> {
    let name = name.trim();
    if name.is_empty()
        || name.len() > 180
        || name.ends_with('.')
        || name.chars().any(|c| c < ' ' || "<>:\"/\\|?*".contains(c))
    {
        return Err("Use a short page name without Windows filename characters".into());
    }
    let stem = name.split('.').next().unwrap_or("").to_uppercase();
    if ["CON", "PRN", "AUX", "NUL"].contains(&stem.as_str())
        || ((stem.starts_with("COM") || stem.starts_with("LPT"))
            && stem.len() == 4
            && stem.as_bytes()[3].is_ascii_digit())
    {
        return Err("That name is reserved by Windows".into());
    }
    Ok(())
}
