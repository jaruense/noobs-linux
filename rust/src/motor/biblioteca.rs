//! As gravações da pasta: a lista, a duração e a miniatura (pelo ffprobe/ffmpeg, com a
//! miniatura guardada em `~/.cache/noobs-linux/miniaturas`), e a exclusão pela lixeira.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::SystemTime;

#[derive(Clone, Debug)]
pub struct Item {
    pub caminho: PathBuf,
    pub nome: String,
    pub modificado: SystemTime,
    pub tamanho: u64,
}

const EXTENSOES: [&str; 4] = ["mkv", "mp4", "webm", "mov"];

/// As gravações da pasta, as mais novas primeiro.
pub fn listar(pasta: &Path) -> Vec<Item> {
    let Ok(rd) = std::fs::read_dir(pasta) else { return vec![] };
    let mut v: Vec<Item> = rd
        .filter_map(|e| e.ok())
        .filter_map(|e| {
            let p = e.path();
            let ext = p.extension()?.to_str()?.to_ascii_lowercase();
            if !EXTENSOES.contains(&ext.as_str()) {
                return None;
            }
            let m = e.metadata().ok()?;
            if !m.is_file() {
                return None;
            }
            Some(Item { nome: p.file_stem()?.to_string_lossy().into_owned(), caminho: p, modificado: m.modified().unwrap_or(SystemTime::UNIX_EPOCH), tamanho: m.len() })
        })
        .collect();
    v.sort_by(|a, b| b.modificado.cmp(&a.modificado));
    v
}

/// A duração em segundos (ffprobe).
pub fn duracao(caminho: &Path) -> Option<f64> {
    let out = Command::new("ffprobe").args(["-v", "error", "-show_entries", "format=duration", "-of", "default=nw=1:nk=1"]).arg(caminho).output().ok()?;
    String::from_utf8_lossy(&out.stdout).trim().parse().ok()
}

fn pasta_cache() -> PathBuf {
    let base = std::env::var_os("XDG_CACHE_HOME").map(PathBuf::from).unwrap_or_else(|| home().join(".cache"));
    base.join("noobs-linux").join("miniaturas")
}

pub fn home() -> PathBuf {
    std::env::var_os("HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("/tmp"))
}

/// A miniatura (JPEG, 480 px de largura), criada na primeira vez.
pub fn miniatura(item: &Item) -> Option<PathBuf> {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    item.caminho.hash(&mut h);
    item.tamanho.hash(&mut h);
    item.modificado.hash(&mut h);
    let dir = pasta_cache();
    let destino = dir.join(format!("{:016x}.jpg", h.finish()));
    if destino.exists() {
        return Some(destino);
    }
    std::fs::create_dir_all(&dir).ok()?;
    let ok = Command::new("ffmpeg")
        .args(["-hide_banner", "-loglevel", "error", "-y", "-ss", "1", "-i"])
        .arg(&item.caminho)
        .args(["-frames:v", "1", "-vf", "scale=480:-2", "-q:v", "4"])
        .arg(&destino)
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    // Gravação com menos de 1 s: o primeiro quadro.
    let ok = ok && destino.exists()
        || Command::new("ffmpeg")
            .args(["-hide_banner", "-loglevel", "error", "-y", "-i"])
            .arg(&item.caminho)
            .args(["-frames:v", "1", "-vf", "scale=480:-2", "-q:v", "4"])
            .arg(&destino)
            .status()
            .map(|s| s.success())
            .unwrap_or(false);
    (ok && destino.exists()).then_some(destino)
}

/// Manda para a lixeira do usuário (a da especificação freedesktop, a mesma do gerenciador
/// de arquivos): o arquivo vai para `~/.local/share/Trash/files` com o `.trashinfo` ao lado.
pub fn para_lixeira(caminho: &Path) -> Result<(), String> {
    // O `gio trash` acerta também lixeiras de outros discos; sem ele, a lixeira da casa.
    if Command::new("gio").arg("trash").arg(caminho).status().map(|s| s.success()).unwrap_or(false) {
        return Ok(());
    }
    let base = std::env::var_os("XDG_DATA_HOME").map(PathBuf::from).unwrap_or_else(|| home().join(".local/share")).join("Trash");
    let (files, info) = (base.join("files"), base.join("info"));
    std::fs::create_dir_all(&files).map_err(|e| e.to_string())?;
    std::fs::create_dir_all(&info).map_err(|e| e.to_string())?;
    let nome = caminho.file_name().ok_or("caminho sem nome")?.to_string_lossy().into_owned();
    let mut alvo = nome.clone();
    let mut i = 2;
    while files.join(&alvo).exists() || info.join(format!("{alvo}.trashinfo")).exists() {
        alvo = format!("{i}.{nome}");
        i += 1;
    }
    let abs = std::fs::canonicalize(caminho).map_err(|e| e.to_string())?;
    let data = chrono::Local::now().format("%Y-%m-%dT%H:%M:%S");
    let texto = format!("[Trash Info]\nPath={}\nDeletionDate={data}\n", codificar(&abs.to_string_lossy()));
    std::fs::write(info.join(format!("{alvo}.trashinfo")), texto).map_err(|e| e.to_string())?;
    std::fs::rename(&abs, files.join(&alvo)).map_err(|e| {
        let _ = std::fs::remove_file(info.join(format!("{alvo}.trashinfo")));
        format!("Não deu para mover para a lixeira: {e}")
    })
}

/// O caminho em URL (o `Path=` do `.trashinfo`).
fn codificar(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"/-_.~".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// "1,2 GB", "350 MB"...
pub fn tamanho_texto(b: u64) -> String {
    let b = b as f64;
    let (v, u) = if b >= 1e9 {
        (b / 1e9, "GB")
    } else if b >= 1e6 {
        (b / 1e6, "MB")
    } else {
        (b / 1e3, "KB")
    };
    let s = if v < 10.0 { format!("{v:.1}") } else { format!("{v:.0}") };
    format!("{} {u}", s.replace('.', ","))
}

/// "1:02:03" ou "2:03".
pub fn duracao_texto(seg: f64) -> String {
    let s = seg.max(0.0).round() as u64;
    let (h, m, s) = (s / 3600, s / 60 % 60, s % 60);
    if h > 0 { format!("{h}:{m:02}:{s:02}") } else { format!("{m}:{s:02}") }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn textos() {
        assert_eq!(tamanho_texto(1_234_000_000), "1,2 GB");
        assert_eq!(tamanho_texto(350_000_000), "350 MB");
        assert_eq!(duracao_texto(3723.0), "1:02:03");
        assert_eq!(duracao_texto(123.4), "2:03");
        assert_eq!(codificar("/home/a b/ç.mkv"), "/home/a%20b/%C3%A7.mkv");
    }
}
