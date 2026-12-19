//! As opções, em `~/.config/noobs-linux/config.json`.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::motor::biblioteca::home;
use crate::motor::gravador::Qualidade;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    /// A pasta das gravações.
    pub pasta: PathBuf,
    pub fps: u32,
    /// `alta`, `media` ou `economica`.
    pub qualidade: String,
    /// Os dispositivos de áudio ligados (pelo id). `None`: os padrões do sistema.
    pub ligados: Option<Vec<String>>,
    /// `escuro` ou `claro`.
    pub tema: String,
    /// Os monitores que ficam fora da gravação (pelo nome do RandR, como `HDMI-1`).
    pub telas_desligadas: Vec<String>,
}

impl Default for Config {
    fn default() -> Self {
        Config { pasta: pasta_videos().join("NoOBS"), fps: 30, qualidade: "media".into(), ligados: None, tema: "escuro".into(), telas_desligadas: Vec::new() }
    }
}

impl Config {
    pub fn qualidade(&self) -> Qualidade {
        Qualidade::de_texto(&self.qualidade)
    }
}

/// A pasta de vídeos do usuário (`xdg-user-dir VIDEOS`), senão `~/Vídeos` ou `~/Videos`.
fn pasta_videos() -> PathBuf {
    if let Ok(out) = std::process::Command::new("xdg-user-dir").arg("VIDEOS").output() {
        let p = PathBuf::from(String::from_utf8_lossy(&out.stdout).trim());
        if out.status.success() && p.is_absolute() && p != home() {
            return p;
        }
    }
    let h = home();
    ["Vídeos", "Videos"].iter().map(|n| h.join(n)).find(|p| p.is_dir()).unwrap_or_else(|| h.join("Vídeos"))
}

fn arquivo() -> PathBuf {
    let base = std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from).unwrap_or_else(|| home().join(".config"));
    base.join("noobs-linux").join("config.json")
}

pub fn carregar() -> Config {
    std::fs::read_to_string(arquivo()).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

pub fn salvar(c: &Config) {
    let p = arquivo();
    if let Some(dir) = p.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if let Ok(t) = serde_json::to_string_pretty(c) {
        let tmp = p.with_extension("json.tmp");
        if std::fs::write(&tmp, t).is_ok() {
            let _ = std::fs::rename(tmp, p);
        }
    }
}
