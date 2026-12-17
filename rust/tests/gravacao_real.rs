//! Grava de verdade (precisa de X e de som): `NOOBS_TESTE_REAL=1 cargo test --test gravacao_real`.
//! Em CI, rode sob `Xvfb` com um `pulseaudio` de saídas nulas.

use std::time::Duration;

use noobs::motor::{dispositivos, gravador, telas};

#[test]
fn grava_pausa_retoma_e_emenda() {
    if std::env::var("NOOBS_TESTE_REAL").is_err() {
        eprintln!("pulado: defina NOOBS_TESTE_REAL=1");
        return;
    }
    let pasta = std::env::temp_dir().join(format!("noobs-teste-{}", std::process::id()));
    let area = telas::ler().expect("X");
    let audios: Vec<_> = dispositivos::listar().expect("som").into_iter().take(2).collect();
    let n_audios = audios.len();
    let cfg = gravador::Config { pasta: pasta.clone(), area, audios, fps: 30, qualidade: gravador::Qualidade::Media, ffmpeg: "ffmpeg".into() };
    let mut g = gravador::Gravacao::iniciar(cfg).expect("iniciar");
    std::thread::sleep(Duration::from_secs(3));
    g.pausar();
    std::thread::sleep(Duration::from_secs(2));
    g.retomar().expect("retomar");
    std::thread::sleep(Duration::from_secs(2));
    assert!(g.tamanho() > 0);
    let arq = g.parar().expect("parar");
    assert!(arq.exists());
    let dur = noobs::motor::biblioteca::duracao(&arq).expect("duração");
    // 3 s + 2 s gravados (a pausa de 2 s fica de fora), com a folga do ffmpeg abrir e fechar.
    assert!((4.0..7.0).contains(&dur), "duração {dur}");
    let out = std::process::Command::new("ffprobe").args(["-v", "error", "-select_streams", "a", "-show_entries", "stream_tags=title", "-of", "csv=p=0"]).arg(&arq).output().unwrap();
    let titulos = String::from_utf8_lossy(&out.stdout);
    let esperado = if n_audios >= 2 { n_audios + 1 } else { n_audios };
    assert_eq!(titulos.lines().count(), esperado, "faixas: {titulos}");
    assert!(!pasta.join(gravador::PASTA_PARTES).exists(), "sobrou a pasta dos trechos");
    let _ = std::fs::remove_dir_all(&pasta);
}
