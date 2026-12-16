//! Pinned entries: kept until you unpin them, whatever clipvault forgets. They are copies, not clipvault ids, in
//! ~/.local/state/hyprdots/clipboard/: pins.json lists them, newest first, and a pinned picture is a file beside it.

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
pub struct Pin {
    /// The text, for a text pin
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// The file it is kept in (beside pins.json), for a picture or other binary pin
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mime: Option<String>,
    /// What the list shows
    pub preview: String,
}

pub struct Pins {
    dir: PathBuf,
    pub list: Vec<Pin>,
}

pub fn dir() -> PathBuf {
    let state = std::env::var_os("XDG_STATE_HOME").filter(|s| !s.is_empty()).map(PathBuf::from);
    state.unwrap_or_else(|| hyprdots_common::paths::home().join(".local/state")).join("hyprdots/clipboard")
}

impl Pins {
    /// A missing or damaged file starts with no pins rather than stopping the window.
    pub fn load(dir: &Path) -> Pins {
        let list = fs::read_to_string(dir.join("pins.json"))
            .ok()
            .and_then(|t| serde_json::from_str::<Vec<Pin>>(&t).ok())
            .unwrap_or_default()
            .into_iter()
            .filter(|p| p.text.is_some() || p.file.as_deref().is_some_and(|f| dir.join(f).is_file()))
            .collect();
        Pins { dir: dir.to_path_buf(), list }
    }

    /// Written next to the file, then moved over it, so a crash never leaves half a file.
    pub fn save(&self) -> std::io::Result<()> {
        fs::create_dir_all(&self.dir)?;
        let tmp = self.dir.join("pins.json.new");
        fs::write(&tmp, serde_json::to_string_pretty(&self.list)? + "\n")?;
        fs::rename(tmp, self.dir.join("pins.json"))
    }

    /// The pin's content, exactly as copied.
    pub fn bytes(&self, pin: &Pin) -> Option<Vec<u8>> {
        match (&pin.text, &pin.file) {
            (Some(t), _) => Some(t.clone().into_bytes()),
            (None, Some(f)) => fs::read(self.dir.join(f)).ok(),
            _ => None,
        }
    }

    pub fn path_of(&self, pin: &Pin) -> Option<PathBuf> {
        pin.file.as_ref().map(|f| self.dir.join(f))
    }

    /// Pins `bytes`, or unpins it when it is already pinned. True when it is now pinned.
    pub fn toggle(&mut self, bytes: &[u8], mime: Option<&str>, preview: &str) -> std::io::Result<bool> {
        if let Some(i) = self.position(bytes, mime) {
            self.remove(i)?;
            return Ok(false);
        }
        let pin = match (mime, std::str::from_utf8(bytes)) {
            (None, Ok(text)) => Pin { text: Some(text.to_string()), file: None, mime: None, preview: preview.into() },
            _ => {
                fs::create_dir_all(&self.dir)?;
                let stamp = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_nanos());
                let name = format!("pin-{stamp}.{}", extension(mime));
                fs::write(self.dir.join(&name), bytes)?;
                Pin { text: None, file: Some(name), mime: mime.map(str::to_string), preview: preview.into() }
            }
        };
        self.list.insert(0, pin);
        self.save()?;
        Ok(true)
    }

    pub fn remove(&mut self, index: usize) -> std::io::Result<()> {
        if index >= self.list.len() {
            return Ok(());
        }
        let pin = self.list.remove(index);
        if let Some(path) = self.path_of(&pin) {
            let _ = fs::remove_file(path);
        }
        self.save()
    }

    /// Where these bytes are pinned, if they are.
    pub fn position(&self, bytes: &[u8], mime: Option<&str>) -> Option<usize> {
        self.list.iter().position(|p| p.mime.as_deref() == mime && self.bytes(p).is_some_and(|b| b == bytes))
    }
}

fn extension(mime: Option<&str>) -> &str {
    match mime {
        Some("image/png") => "png",
        Some("image/jpeg") => "jpg",
        Some("image/gif") => "gif",
        Some("image/webp") => "webp",
        Some("image/svg+xml") => "svg",
        _ => "bin",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("hyprdots-clipboard-test-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        d
    }

    #[test]
    fn pin_and_unpin_text() {
        let d = scratch("text");
        let mut pins = Pins::load(&d);
        assert!(pins.list.is_empty());
        assert!(pins.toggle(b"hello", None, "hello").unwrap());
        assert!(pins.toggle(b"second", None, "second").unwrap());
        let again = Pins::load(&d);
        assert_eq!(again.list.len(), 2);
        assert_eq!(again.list[0].text.as_deref(), Some("second"));
        assert_eq!(again.position(b"hello", None), Some(1));
        let mut again = again;
        assert!(!again.toggle(b"hello", None, "hello").unwrap());
        assert_eq!(Pins::load(&d).list.len(), 1);
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn pictures_are_files() {
        let d = scratch("image");
        let mut pins = Pins::load(&d);
        let png = b"\x89PNG\r\n\x1a\nxxxx";
        assert!(pins.toggle(png, Some("image/png"), "PNG image").unwrap());
        let file = pins.path_of(&pins.list[0]).unwrap();
        assert!(file.to_string_lossy().ends_with(".png"));
        assert_eq!(fs::read(&file).unwrap(), png);
        assert_eq!(Pins::load(&d).bytes(&pins.list[0]).unwrap(), png);
        pins.remove(0).unwrap();
        assert!(!file.exists());
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn a_pin_whose_file_went_is_dropped() {
        let d = scratch("gone");
        fs::create_dir_all(&d).unwrap();
        fs::write(
            d.join("pins.json"),
            r#"[{"file":"pin-1.png","mime":"image/png","preview":"x"},{"text":"ok","preview":"ok"}]"#,
        )
        .unwrap();
        assert_eq!(Pins::load(&d).list.len(), 1);
        fs::write(d.join("pins.json"), "not json").unwrap();
        assert!(Pins::load(&d).list.is_empty());
        let _ = fs::remove_dir_all(&d);
    }
}
