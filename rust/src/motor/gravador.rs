//! O gravador: o ffmpeg captura a tela (x11grab) e cada dispositivo de áudio (pulse),
//! codifica e escreve MKV.
//!
//! - **Faixas**: com dois ou mais dispositivos, a faixa 1 é a mistura de todos e as outras
//!   ficam isoladas, uma por dispositivo, com o nome dele. Com um só, uma faixa.
//! - **Pausa**: cada trecho é um arquivo (`parte-001.mkv`, `parte-002.mkv`...) numa pasta
//!   escondida ao lado das gravações. Pausar fecha o trecho; retomar abre o próximo; parar
//!   emenda tudo sem reencodar (`-c copy`) num arquivo só, sem o tempo pausado.
//! - **Queda**: o MKV é legível até o último quadro escrito. Se o app cair, os trechos
//!   ficam na pasta, e [`recuperar_pendentes`] os junta na próxima abertura.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::time::{Duration, Instant};

use super::dispositivos::Dispositivo;
use super::telas::Area;

/// A pasta escondida dos trechos, dentro da pasta das gravações.
pub const PASTA_PARTES: &str = ".noobs-partes";

/// A qualidade: o CRF do x264 (grava por qualidade, não por taxa fixa: tela parada quase
/// não ocupa nada).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Qualidade {
    Alta,
    Media,
    Economica,
}

impl Qualidade {
    pub fn crf(self) -> u32 {
        match self {
            Qualidade::Alta => 18,
            Qualidade::Media => 23,
            Qualidade::Economica => 28,
        }
    }

    pub fn de_texto(s: &str) -> Self {
        match s {
            "alta" => Qualidade::Alta,
            "economica" => Qualidade::Economica,
            _ => Qualidade::Media,
        }
    }

    pub fn texto(self) -> &'static str {
        match self {
            Qualidade::Alta => "alta",
            Qualidade::Media => "media",
            Qualidade::Economica => "economica",
        }
    }
}

/// O que gravar e onde.
#[derive(Clone, Debug)]
pub struct Config {
    pub pasta: PathBuf,
    pub area: Area,
    pub audios: Vec<Dispositivo>,
    pub fps: u32,
    pub qualidade: Qualidade,
    /// O ffmpeg a usar (`ffmpeg` do PATH por padrão).
    pub ffmpeg: String,
}

/// Os nomes das faixas de áudio, na ordem do arquivo.
pub fn titulos_das_faixas(audios: &[Dispositivo]) -> Vec<String> {
    match audios.len() {
        0 => vec![],
        1 => vec![audios[0].nome.clone()],
        _ => std::iter::once("Mix (todos)".to_owned()).chain(audios.iter().map(|d| d.nome.clone())).collect(),
    }
}

/// Os argumentos do ffmpeg de um trecho (sem o executável).
pub fn argumentos(cfg: &Config, saida: &Path) -> Vec<String> {
    let mut a: Vec<String> = Vec::new();
    let mut push = |v: &[&str]| a.extend(v.iter().map(|s| (*s).to_owned()));
    push(&["-hide_banner", "-nostats", "-loglevel", "warning", "-y"]);
    let (x, y, w, h) = cfg.area.caixa();
    let fps = cfg.fps.to_string();
    let tamanho = format!("{w}x{h}");
    let origem = format!("{}+{x},{y}", cfg.area.display);
    push(&["-thread_queue_size", "1024", "-f", "x11grab", "-framerate", &fps, "-video_size", &tamanho, "-draw_mouse", "1", "-i", &origem]);
    for d in &cfg.audios {
        push(&["-thread_queue_size", "1024", "-f", "pulse", "-sample_rate", "48000", "-channels", "2", "-i", &d.id]);
    }
    let n = cfg.audios.len();
    if n >= 2 {
        let entradas: String = (1..=n).map(|i| format!("[{i}:a]")).collect();
        let mix = format!("{entradas}amix=inputs={n}:normalize=0:dropout_transition=0[mix]");
        push(&["-filter_complex", &mix]);
    }
    push(&["-map", "0:v"]);
    if n >= 2 {
        push(&["-map", "[mix]"]);
    }
    for i in 1..=n {
        let m = format!("{i}:a");
        push(&["-map", &m]);
    }
    // x264 pede largura e altura pares.
    let gop = (cfg.fps * 2).to_string();
    let crf = cfg.qualidade.crf().to_string();
    push(&["-vf", "pad=ceil(iw/2)*2:ceil(ih/2)*2", "-c:v", "libx264", "-preset", "veryfast", "-crf", &crf, "-pix_fmt", "yuv420p", "-g", &gop]);
    push(&["-metadata:s:v:0", "title=Tela"]);
    if n > 0 {
        push(&["-c:a", "aac", "-b:a", "192k", "-ar", "48000", "-ac", "2"]);
        for (i, t) in titulos_das_faixas(&cfg.audios).iter().enumerate() {
            let k = format!("-metadata:s:a:{i}");
            let v = format!("title={t}");
            push(&[&k, &v]);
        }
    }
    let saida = saida.to_string_lossy().into_owned();
    push(&["-f", "matroska", &saida]);
    a
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Estado {
    Gravando,
    Pausado,
}

/// Uma gravação em andamento.
pub struct Gravacao {
    cfg: Config,
    dir: PathBuf,
    nome: String,
    processo: Option<(Child, ChildStdin)>,
    partes: Vec<PathBuf>,
    acumulado: Duration,
    inicio_trecho: Option<Instant>,
    pub estado: Estado,
}

impl Gravacao {
    /// Começa a gravar. Volta com erro se o ffmpeg não subir (dispositivo sumido, X fechado...).
    pub fn iniciar(cfg: Config) -> Result<Gravacao, String> {
        std::fs::create_dir_all(&cfg.pasta).map_err(|e| format!("Não deu para criar a pasta {}: {e}", cfg.pasta.display()))?;
        let nome = nome_novo();
        let dir = cfg.pasta.join(PASTA_PARTES).join(&nome);
        std::fs::create_dir_all(&dir).map_err(|e| format!("Não deu para criar {}: {e}", dir.display()))?;
        let faixas = serde_json::json!({ "faixas": titulos_das_faixas(&cfg.audios) });
        let _ = std::fs::write(dir.join("faixas.json"), faixas.to_string());
        let mut g = Gravacao { cfg, dir, nome, processo: None, partes: Vec::new(), acumulado: Duration::ZERO, inicio_trecho: None, estado: Estado::Gravando };
        if let Err(e) = g.abrir_trecho() {
            let _ = std::fs::remove_dir_all(&g.dir);
            return Err(e);
        }
        Ok(g)
    }

    fn abrir_trecho(&mut self) -> Result<(), String> {
        let n = self.partes.len() + 1;
        let parte = self.dir.join(format!("parte-{n:03}.mkv"));
        let log = std::fs::File::create(self.dir.join(format!("ffmpeg-{n:03}.log"))).map_err(|e| e.to_string())?;
        let mut child = Command::new(&self.cfg.ffmpeg)
            .args(argumentos(&self.cfg, &parte))
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::from(log))
            .spawn()
            .map_err(|e| format!("Não deu para rodar o ffmpeg ({e}). Instale o pacote ffmpeg."))?;
        // Um erro de dispositivo derruba o ffmpeg logo de cara: espera um instante para saber.
        let ate = Instant::now() + Duration::from_millis(1500);
        while Instant::now() < ate {
            if let Ok(Some(st)) = child.try_wait() {
                return Err(format!("O ffmpeg parou ao começar ({st}): {}", self.fim_do_log(n)));
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        let stdin = child.stdin.take().ok_or("sem stdin do ffmpeg")?;
        self.processo = Some((child, stdin));
        self.partes.push(parte);
        self.inicio_trecho = Some(Instant::now());
        self.estado = Estado::Gravando;
        Ok(())
    }

    fn fim_do_log(&self, n: usize) -> String {
        let texto = std::fs::read_to_string(self.dir.join(format!("ffmpeg-{n:03}.log"))).unwrap_or_default();
        let linhas: Vec<&str> = texto.lines().filter(|l| !l.trim().is_empty()).collect();
        linhas[linhas.len().saturating_sub(3)..].join(" / ")
    }

    /// Fecha o trecho atual: pede ao ffmpeg para terminar (`q`), que fecha o MKV direito.
    fn fechar_trecho(&mut self) {
        if let Some(t) = self.inicio_trecho.take() {
            self.acumulado += t.elapsed();
        }
        if let Some((mut child, mut stdin)) = self.processo.take() {
            let _ = stdin.write_all(b"q");
            let _ = stdin.flush();
            drop(stdin);
            let ate = Instant::now() + Duration::from_secs(20);
            loop {
                match child.try_wait() {
                    Ok(Some(_)) => break,
                    Ok(None) if Instant::now() < ate => std::thread::sleep(Duration::from_millis(50)),
                    _ => {
                        let _ = child.kill();
                        let _ = child.wait();
                        break;
                    }
                }
            }
        }
    }

    pub fn pausar(&mut self) {
        if self.estado == Estado::Gravando {
            self.fechar_trecho();
            self.estado = Estado::Pausado;
        }
    }

    pub fn retomar(&mut self) -> Result<(), String> {
        if self.estado == Estado::Pausado {
            self.abrir_trecho()?;
        }
        Ok(())
    }

    /// Para e emenda os trechos no arquivo final, que volta.
    pub fn parar(mut self) -> Result<PathBuf, String> {
        self.fechar_trecho();
        juntar(&self.cfg.ffmpeg, &self.dir, &self.cfg.pasta, &self.nome)
    }

    /// O tempo gravado (sem as pausas).
    pub fn duracao(&self) -> Duration {
        self.acumulado + self.inicio_trecho.map(|t| t.elapsed()).unwrap_or_default()
    }

    /// O tamanho dos trechos no disco.
    pub fn tamanho(&self) -> u64 {
        self.partes.iter().filter_map(|p| std::fs::metadata(p).ok()).map(|m| m.len()).sum()
    }

    /// Se o ffmpeg parou sozinho no meio da gravação, o motivo (e a gravação fica pausada:
    /// o que já foi gravado continua salvo).
    pub fn verificar(&mut self) -> Option<String> {
        let n = self.partes.len();
        let caiu = match self.processo.as_mut() {
            Some((child, _)) => matches!(child.try_wait(), Ok(Some(_))),
            None => false,
        };
        if caiu {
            self.processo = None;
            if let Some(t) = self.inicio_trecho.take() {
                self.acumulado += t.elapsed();
            }
            self.estado = Estado::Pausado;
            return Some(format!("A captura parou: {}", self.fim_do_log(n)));
        }
        None
    }
}

impl Drop for Gravacao {
    fn drop(&mut self) {
        // Fechar o app gravando não deixa o ffmpeg órfão: o trecho fecha e fica para a recuperação.
        self.fechar_trecho();
    }
}

fn nome_novo() -> String {
    chrono::Local::now().format("NoOBS %Y-%m-%d %H-%M-%S").to_string()
}

/// Um caminho livre na pasta: `nome.mkv`, senão `nome (2).mkv`...
fn caminho_livre(pasta: &Path, nome: &str) -> PathBuf {
    let p = pasta.join(format!("{nome}.mkv"));
    if !p.exists() {
        return p;
    }
    (2..).map(|i| pasta.join(format!("{nome} ({i}).mkv"))).find(|p| !p.exists()).unwrap()
}

fn partes_de(dir: &Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = std::fs::read_dir(dir)
        .map(|r| r.filter_map(|e| e.ok()).map(|e| e.path()).collect())
        .unwrap_or_default();
    v.retain(|p| p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.starts_with("parte-") && n.ends_with(".mkv")) && std::fs::metadata(p).map(|m| m.len() > 0).unwrap_or(false));
    v.sort();
    v
}

/// Emenda os trechos de `dir` em `pasta/nome.mkv` e apaga a pasta dos trechos.
pub fn juntar(ffmpeg: &str, dir: &Path, pasta: &Path, nome: &str) -> Result<PathBuf, String> {
    let partes = partes_de(dir);
    if partes.is_empty() {
        let _ = std::fs::remove_dir_all(dir);
        return Err("Nada foi gravado.".to_owned());
    }
    let destino = caminho_livre(pasta, nome);
    if partes.len() == 1 {
        std::fs::rename(&partes[0], &destino).map_err(|e| format!("Não deu para mover a gravação: {e}"))?;
    } else {
        let lista = dir.join("lista.txt");
        let texto: String = partes.iter().map(|p| format!("file '{}'\n", p.to_string_lossy().replace('\'', "'\\''"))).collect();
        std::fs::write(&lista, texto).map_err(|e| e.to_string())?;
        let faixas: Vec<String> = std::fs::read_to_string(dir.join("faixas.json"))
            .ok()
            .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
            .and_then(|v| v["faixas"].as_array().map(|a| a.iter().filter_map(|s| s.as_str().map(str::to_owned)).collect()))
            .unwrap_or_default();
        let mut args: Vec<String> = ["-hide_banner", "-loglevel", "error", "-y", "-f", "concat", "-safe", "0", "-i"].iter().map(|s| (*s).to_owned()).collect();
        args.push(lista.to_string_lossy().into_owned());
        args.extend(["-map", "0", "-c", "copy", "-metadata:s:v:0", "title=Tela"].iter().map(|s| (*s).to_owned()));
        for (i, t) in faixas.iter().enumerate() {
            args.push(format!("-metadata:s:a:{i}"));
            args.push(format!("title={t}"));
        }
        args.push(destino.to_string_lossy().into_owned());
        let out = Command::new(ffmpeg).args(&args).output().map_err(|e| format!("Não deu para rodar o ffmpeg: {e}"))?;
        if !out.status.success() {
            let _ = std::fs::remove_file(&destino);
            return Err(format!("Não deu para emendar os trechos (eles continuam em {}): {}", dir.display(), String::from_utf8_lossy(&out.stderr).trim()));
        }
    }
    let _ = std::fs::remove_dir_all(dir);
    // Se a pasta dos trechos ficou vazia, some.
    if let Some(pai) = dir.parent() {
        let _ = std::fs::remove_dir(pai);
    }
    Ok(destino)
}

/// Junta os trechos que ficaram de uma gravação interrompida (o app caiu ou o computador
/// desligou). Volta o que recuperou e os erros.
pub fn recuperar_pendentes(ffmpeg: &str, pasta: &Path) -> Vec<Result<PathBuf, String>> {
    let base = pasta.join(PASTA_PARTES);
    let Ok(dirs) = std::fs::read_dir(&base) else { return vec![] };
    let mut out = Vec::new();
    for e in dirs.filter_map(|e| e.ok()) {
        let dir = e.path();
        if !dir.is_dir() {
            continue;
        }
        let nome = e.file_name().to_string_lossy().into_owned();
        match juntar(ffmpeg, &dir, pasta, &nome) {
            Err(e) if e == "Nada foi gravado." => {}
            r => out.push(r),
        }
    }
    out
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::motor::dispositivos::Tipo;
    use crate::motor::telas::Monitor;

    fn disp(id: &str, nome: &str) -> Dispositivo {
        Dispositivo { id: id.into(), nome: nome.into(), tipo: Tipo::Microfone, padrao: false, bluetooth: false }
    }

    fn cfg(audios: Vec<Dispositivo>) -> Config {
        let area = Area { display: ":0".into(), largura: 3840, altura: 1080, monitores: vec![Monitor { nome: "A".into(), x: 0, y: 0, largura: 3840, altura: 1080, principal: true }] };
        Config { pasta: "/tmp".into(), area, audios, fps: 30, qualidade: Qualidade::Media, ffmpeg: "ffmpeg".into() }
    }

    #[test]
    fn faixas_mix_mais_isoladas() {
        let a = argumentos(&cfg(vec![disp("mic", "Microfone"), disp("spk.monitor", "Alto-falantes")]), Path::new("/tmp/x.mkv"));
        let j = a.join(" ");
        assert!(j.contains("-i :0+0,0"));
        assert!(j.contains("[1:a][2:a]amix=inputs=2"));
        assert!(j.contains("-map [mix] -map 1:a -map 2:a"));
        assert!(j.contains("title=Mix (todos)"));
        assert!(a.contains(&"title=Alto-falantes".to_owned()));
    }

    #[test]
    fn um_dispositivo_uma_faixa() {
        let a = argumentos(&cfg(vec![disp("mic", "Microfone")]), Path::new("/tmp/x.mkv")).join(" ");
        assert!(!a.contains("amix"));
        assert!(a.contains("-map 1:a"));
        assert!(a.contains("title=Microfone"));
    }

    #[test]
    fn sem_audio_so_video() {
        let a = argumentos(&cfg(vec![]), Path::new("/tmp/x.mkv")).join(" ");
        assert!(!a.contains("-c:a"));
        assert!(!a.contains("pulse"));
    }
}
