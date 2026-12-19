//! A tela principal: o cartão de gravar, os microfones e saídas com medidor, a legenda das
//! faixas, as telas e a biblioteca. O desenho é o form `frmMain` (`forms/main.json`, o mesmo
//! do NoOBS do Windows, sem o que o Linux ainda não tem); aqui entra o estado e o que muda.
//!
//! Só a main thread mexe aqui. O que demora (abrir e fechar o ffmpeg, emendar os trechos,
//! as miniaturas) roda numa thread e volta pelo `Poster` do Aylis.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use aylis::prelude::*;
use chrono::{Datelike, Local};

use crate::config::{self, Config};
use crate::generated::{FraLegendRow, FraLibGroup, FraRecCard, FraSourceRow, FrmMain, MediaCard as MediaCardH};
use crate::motor::biblioteca::{self, Item};
use crate::motor::dispositivos::{self, Dispositivo, Tipo};
use crate::motor::gravador::{self, Estado as EstadoGravacao, Gravacao};
use crate::motor::medidor::Medidores;
use crate::motor::telas::{self, Area};

const SOURCE_ROW: f32 = 45.0;
const LEGEND_ROW: f32 = 22.0;
const TRACK_COLORS: usize = 10;
const CARD_W: f32 = 170.0;
const CARD_H: f32 = 148.0;
const GAP: f32 = 12.0;
const GROUP_HEAD: f32 = 28.4 + 8.0;
const FIRST_GAP: f32 = 14.0;
const GROUP_GAP: f32 = 18.0;
const TICK_MS: u64 = 100;

/// O que a tela mostra do gravador.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
enum Fase {
    #[default]
    Parado,
    /// O ffmpeg abrindo, fechando ou emendando: os botões esperam.
    Ocupado,
    Gravando,
    Pausado,
}

#[derive(Default)]
struct Estado {
    cfg: Config,
    area: Option<Area>,
    dispositivos: Vec<Dispositivo>,
    ligados: HashSet<String>,
    medidores: Medidores,
    meters: HashMap<String, ComponentId>,
    fase: Fase,
    /// A gravação em andamento (fica numa thread enquanto pausa, retoma ou para).
    gravacao: Arc<Mutex<Option<Gravacao>>>,
    /// Fechar o app depois de terminar a gravação.
    fechar_depois: bool,
    biblioteca: Vec<Item>,
    duracoes: HashMap<PathBuf, f64>,
    miniaturas: HashMap<PathBuf, Image>,
    /// A prévia de cada tela (pelo nome do monitor).
    previas: HashMap<String, Image>,
    cards: HashMap<PathBuf, MediaCardH>,
    selecao: Vec<PathBuf>,
    busca: String,
    cols: usize,
    menu_alvo: Option<PathBuf>,
}

thread_local! {
    static ESTADO: RefCell<Option<Estado>> = const { RefCell::new(None) };
}

fn with<R>(f: impl FnOnce(&mut Estado) -> R) -> R {
    ESTADO.with(|e| f(e.borrow_mut().get_or_insert_with(Estado::default)))
}

fn frm(ui: &Ui) -> Option<crate::generated::FrmMainComponents> {
    FrmMain::components(ui)
}

fn track_color(ui: &Ui, t: usize) -> Color {
    ui.theme().color(&format!("track_{}", (t.saturating_sub(2)) % TRACK_COLORS + 1))
}

/// Amplitude 0..1 → barra 0..1 em dB (−60 dB = 0).
fn amp_to_bar(v: f32) -> f64 {
    if v <= 0.0 {
        return 0.0;
    }
    f64::from(((20.0 * v.log10() + 60.0) / 60.0).clamp(0.0, 1.0))
}

pub fn toast(ui: &mut Ui, titulo: &str, msg: &str, kind: ToastKind) {
    if let Some(f) = frm(ui) {
        let _ = ui.set_child_index(f.tstMain.id, usize::MAX);
        let _ = f.tstMain.show(ui, titulo, msg, kind, if matches!(kind, ToastKind::Error) { 9000 } else { 4000 });
    }
}

/// Abre a pasta (ou o arquivo) no programa padrão pelo `AppLink` do Aylis, como no NoOBS do
/// Windows (no Linux, o `xdg-open`).
fn abrir_externo(ui: &mut Ui, alvo: &std::path::Path) {
    if let Err(e) = AppLink::open_url(ui, &alvo.to_string_lossy()) {
        toast(ui, "Não deu para abrir", &e, ToastKind::Error);
    }
}

// ---------------------------------------------------------------------------
// Início
// ---------------------------------------------------------------------------

/// A janela nasceu: lê as opções, as telas e os dispositivos, recupera gravações
/// interrompidas e liga o relógio da tela.
pub fn iniciar(ui: &mut Ui) {
    let cfg = config::carregar();
    aplicar_tema(ui, &cfg.tema);
    // Os desenhos da barra da biblioteca (os mesmos do NoOBS do Windows).
    for (nome, d) in [
        ("lib-folder", "M22 19a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h5l2 3h9a2 2 0 0 1 2 2z"),
        ("lib-trash", "M3 6h2h16 M19 6l-1 14a2 2 0 0 1-2 2H8a2 2 0 0 1-2-2L5 6 M10 11v6 M14 11v6 M9 6V4a2 2 0 0 1 2-2h2a2 2 0 0 1 2 2v2"),
    ] {
        let _ = ui.register_icon_svg(nome, d, "", 24.0);
    }
    with(|s| s.cfg = cfg);
    if let Some(f) = frm(ui) {
        f.pnlPause.set_visible(ui, false);
        f.lnCard.set_visible(ui, false);
        f.pnlRecordCard.set_height(ui, 286.0 - 49.0);
    }
    atualizar_telas(ui);
    atualizar_dispositivos(ui);
    render_gravacao(ui);
    recuperar(ui);
    carregar_biblioteca(ui);
    agendar_tick(ui);
    atualizar_previas(ui);
    agendar_previas(ui);
}

pub fn aplicar_tema(ui: &mut Ui, tema: &str) {
    let json = if tema == "claro" { include_str!("../../themes/noobs-light.json") } else { include_str!("../../themes/noobs-dark.json") };
    match aylis::json::load_theme(json) {
        Ok(t) => ui.set_theme(t),
        Err(e) => eprintln!("NoOBS: tema inválido: {e}"),
    }
}

fn recuperar(ui: &mut Ui) {
    let pasta = with(|s| s.cfg.pasta.clone());
    let poster = ui.poster();
    std::thread::spawn(move || {
        let r = gravador::recuperar_pendentes("ffmpeg", &pasta);
        if r.is_empty() {
            return;
        }
        poster.post(move |ui| {
            for x in r {
                match x {
                    Ok(p) => toast(ui, "Gravação recuperada", &format!("{} foi salva com o que deu para gravar antes do app fechar.", p.file_name().unwrap_or_default().to_string_lossy()), ToastKind::Warning),
                    Err(e) => toast(ui, "Não deu para recuperar uma gravação", &e, ToastKind::Error),
                }
            }
            carregar_biblioteca(ui);
        });
    });
}

fn agendar_tick(ui: &mut Ui) {
    ui.set_timeout(TICK_MS, |ui| {
        tick(ui);
        agendar_tick(ui);
    });
}

/// A cada 100 ms: o cronômetro, o tamanho, os medidores e a saúde do ffmpeg.
fn tick(ui: &mut Ui) {
    let picos = with(|s| s.medidores.picos());
    let meters = with(|s| s.meters.clone());
    for (id, comp) in meters {
        let (l, r) = picos.get(&id).copied().unwrap_or((0.0, 0.0));
        if let Some(m) = ui.get_mut::<LevelMeter>(comp) {
            m.value = amp_to_bar(l) as f32;
            m.value_right = amp_to_bar(r) as f32;
            ui.damage(comp);
        }
    }
    let fase = with(|s| s.fase);
    if matches!(fase, Fase::Gravando | Fase::Pausado) {
        let g = with(|s| s.gravacao.clone());
        let (dur, tam, erro) = match g.try_lock() {
            Ok(mut g) => match g.as_mut() {
                Some(g) => (g.duracao(), g.tamanho(), g.verificar()),
                None => return,
            },
            Err(_) => return,
        };
        mostrar_tempo(ui, dur, tam);
        if let Some(e) = erro {
            with(|s| s.fase = Fase::Pausado);
            render_gravacao(ui);
            toast(ui, "A captura parou", &format!("{e}\nO que já foi gravado está salvo; dá para retomar ou parar."), ToastKind::Error);
        }
    }
}

fn mostrar_tempo(ui: &mut Ui, dur: Duration, tamanho: u64) {
    let Some(f) = frm(ui) else { return };
    let s = dur.as_secs();
    f.lblTimer.set_text(ui, format!("{:02}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60));
    f.lblTimerMs.set_text(ui, format!(".{:02}", dur.subsec_millis() / 10));
    f.lblSize.set_text(ui, if tamanho > 0 { biblioteca::tamanho_texto(tamanho) } else { String::new() });
}

// ---------------------------------------------------------------------------
// Telas
// ---------------------------------------------------------------------------

fn atualizar_telas(ui: &mut Ui) {
    let area = match telas::ler() {
        Ok(a) => Some(a),
        Err(e) => {
            toast(ui, "Sem tela para gravar", &e, ToastKind::Error);
            None
        }
    };
    with(|s| s.area = area.clone());
    let Some(f) = frm(ui) else { return };
    let Some(area) = area else {
        f.lblScreensCount.set_text(ui, "0");
        return;
    };
    let (desligadas, locked) = with(|s| (s.cfg.telas_desligadas.clone(), s.fase != Fase::Parado));
    let imagens = with(|s| s.previas.clone());
    let screens: Vec<ScreenItem> = area
        .monitores
        .iter()
        .map(|m| ScreenItem {
            id: m.nome.clone(),
            name: m.nome.clone(),
            x: m.x,
            y: m.y,
            width: m.largura as i32,
            height: m.altura as i32,
            enabled: !desligadas.contains(&m.nome),
            camera: false,
            image: imagens.get(&m.nome).cloned(),
        })
        .collect();
    if let Some(l) = ui.get_mut::<ScreenLayout>(f.scrDisplays.id) {
        l.set_screens(screens);
        l.locked = locked;
    }
    render_contagem_telas(ui);
    ui.invalidate();
}

/// As telas marcadas (as que entram na gravação), na ordem da esquerda para a direita.
fn telas_marcadas(s: &Estado) -> Option<Area> {
    let mut a = s.area.clone()?;
    a.monitores.retain(|m| !s.cfg.telas_desligadas.contains(&m.nome));
    Some(a)
}

fn render_contagem_telas(ui: &mut Ui) {
    let Some(f) = frm(ui) else { return };
    let (total, marcadas) = with(|s| (s.area.as_ref().map_or(0, |a| a.monitores.len()), telas_marcadas(s)));
    let n = marcadas.as_ref().map_or(0, |a| a.monitores.len());
    f.lblScreensCount.set_text(ui, format!("{n} / {total}"));
    match marcadas.filter(|a| !a.monitores.is_empty()) {
        Some(a) => {
            let (_, _, w, h) = a.caixa();
            f.lblScreensMeta.set_text(ui, format!("{w}×{h}"));
            f.lblScreensMeta.set_hint(ui, "Clique numa tela para ligar ou desligar. As telas ligadas entram no mesmo arquivo, na posição real.");
        }
        None => {
            f.lblScreensMeta.set_text(ui, "nenhuma tela");
            f.lblScreensMeta.set_hint(ui, "Ligue ao menos uma tela para gravar.");
        }
    }
}

/// Clicou numa tela: liga ou desliga (fica guardado nas opções).
pub fn tela_mudou(ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
    let EventArgs::Text(id) = args else { return };
    if with(|s| s.fase != Fase::Parado) {
        return;
    }
    let on = ui.get::<ScreenLayout>(sender).is_some_and(|l| l.is_enabled(id));
    with(|s| {
        s.cfg.telas_desligadas.retain(|n| n != id);
        if !on {
            s.cfg.telas_desligadas.push(id.clone());
        }
        config::salvar(&s.cfg);
    });
    render_contagem_telas(ui);
}

/// A prévia de cada tela: um quadro da tela do X em 1/8 do tamanho, recortado por
/// monitor. Atualiza a cada 3 s com a janela parada (gravando, não: a prévia gastaria CPU
/// da gravação).
fn agendar_previas(ui: &mut Ui) {
    ui.set_timeout(3000, |ui| {
        if with(|s| s.fase == Fase::Parado) {
            atualizar_previas(ui);
        }
        agendar_previas(ui);
    });
}

fn atualizar_previas(ui: &mut Ui) {
    let Some(area) = with(|s| s.area.clone()) else { return };
    let poster = ui.poster();
    std::thread::spawn(move || {
        let (sw, sh) = ((area.largura / 8).max(1), (area.altura / 8).max(1));
        let Ok(out) = std::process::Command::new("ffmpeg")
            .args(["-hide_banner", "-loglevel", "error", "-f", "x11grab", "-draw_mouse", "0", "-i", &area.display, "-frames:v", "1"])
            .args(["-vf", &format!("scale={sw}:{sh}"), "-f", "rawvideo", "-pix_fmt", "rgba", "-"])
            .output()
        else {
            return;
        };
        if out.stdout.len() != (sw * sh * 4) as usize {
            return;
        }
        let mut previas = HashMap::new();
        for m in &area.monitores {
            let x0 = (m.x.max(0) as u32 / 8).min(sw - 1);
            let y0 = (m.y.max(0) as u32 / 8).min(sh - 1);
            let w = (m.largura / 8).clamp(1, sw - x0);
            let h = (m.altura / 8).clamp(1, sh - y0);
            let mut rgba = Vec::with_capacity((w * h * 4) as usize);
            for y in y0..y0 + h {
                let i = ((y * sw + x0) * 4) as usize;
                rgba.extend_from_slice(&out.stdout[i..i + (w * 4) as usize]);
            }
            previas.insert(m.nome.clone(), Image::rgba(w, h, rgba));
        }
        poster.post(move |ui| {
            let Some(f) = frm(ui) else { return };
            if let Some(l) = ui.get_mut::<ScreenLayout>(f.scrDisplays.id) {
                for (id, img) in &previas {
                    l.set_image(id, Some(img.clone()));
                }
            }
            with(|s| s.previas = previas);
            ui.damage(f.scrDisplays.id);
        });
    });
}

// ---------------------------------------------------------------------------
// Dispositivos de áudio
// ---------------------------------------------------------------------------

pub fn atualizar_dispositivos(ui: &mut Ui) {
    let lista = match dispositivos::listar() {
        Ok(l) => l,
        Err(e) => {
            toast(ui, "Sem acesso ao som", &e, ToastKind::Error);
            vec![]
        }
    };
    with(|s| {
        s.ligados = match &s.cfg.ligados {
            Some(ids) => ids.iter().filter(|id| lista.iter().any(|d| &d.id == *id)).cloned().collect(),
            None => lista.iter().filter(|d| d.padrao).map(|d| d.id.clone()).collect(),
        };
        s.dispositivos = lista;
        let ids: Vec<String> = s.dispositivos.iter().map(|d| d.id.clone()).collect();
        s.medidores.medir(&ids);
    });
    render_dispositivos(ui);
}

/// A faixa de cada dispositivo ligado: com dois ou mais, a 1 é o mix e eles vão de 2 em
/// diante, na ordem da lista; com um só, ele é a faixa 1.
fn faixas(s: &Estado) -> HashMap<String, usize> {
    let ligados: Vec<&Dispositivo> = s.dispositivos.iter().filter(|d| s.ligados.contains(&d.id)).collect();
    if ligados.len() == 1 {
        return HashMap::from([(ligados[0].id.clone(), 1)]);
    }
    ligados.iter().enumerate().map(|(i, d)| (d.id.clone(), i + 2)).collect()
}

fn limpar(ui: &mut Ui, parent: ComponentId) {
    let filhos = ui.children(parent).to_vec();
    ui.free_many(&filhos);
}

fn render_dispositivos(ui: &mut Ui) {
    let Some(f) = frm(ui) else { return };
    let (lista, ligados, faixas, travado) = with(|s| (s.dispositivos.clone(), s.ligados.clone(), faixas(s), s.fase != Fase::Parado));
    let mics: Vec<&Dispositivo> = lista.iter().filter(|d| d.tipo == Tipo::Microfone).collect();
    let saidas: Vec<&Dispositivo> = lista.iter().filter(|d| d.tipo == Tipo::Saida).collect();
    let mut meters = HashMap::new();
    for (grupo, parent) in [(&mics, f.lyMics), (&saidas, f.lySpeakers)] {
        limpar(ui, parent.id);
        for d in grupo.iter() {
            let Ok(row) = FraSourceRow::create_in(ui, parent.id) else { continue };
            let on = ligados.contains(&d.id);
            if travado {
                row.pnlRow.set_cursor(ui, CursorShape::Default);
                row.pnlRow.set_opacity(ui, 0.5);
                row.swOn.set_enabled(ui, false);
            }
            let faixa = faixas.get(&d.id).copied().unwrap_or(0);
            if on && faixa > 1 {
                let c = track_color(ui, faixa);
                row.shpStripe.set_fill(ui, c);
            } else if on {
                row.shpStripe.set_visible(ui, false);
            } else {
                let c = ui.theme().colors.get("border_2").copied().unwrap_or(ui.theme().color("border"));
                row.shpStripe.set_fill(ui, c.with_opacity(0.7));
            }
            row.swOn.set_checked(ui, on);
            row.dotDefault.set_visible(ui, d.padrao);
            row.icoBtMic.set_visible(ui, false);
            row.icoBtSpeaker.set_visible(ui, false);
            if d.bluetooth {
                let ico = if d.tipo == Tipo::Microfone { row.icoBtMic } else { row.icoBtSpeaker };
                ico.set_visible(ui, true);
                ico.set_hint(ui, "Bluetooth: enquanto um microfone Bluetooth estiver em uso, o fone pode cair para o perfil de chamada (HSP/HFP), com som mono de baixa qualidade.");
            }
            row.lblName.set_text(ui, d.nome.as_str());
            row.mtrLevel.set_dim(ui, !on);
            meters.insert(d.id.clone(), row.mtrLevel.id);
            let id = d.id.clone();
            let sw = row.swOn;
            ui.on(sw.id, "on_change", move |ui, _, _| {
                let v = sw.checked(ui);
                alternar(ui, &id, v);
            });
            if !travado {
                let id = d.id.clone();
                ui.on(row.pnlRow.id, "on_click", move |ui, _, _| alternar(ui, &id, !on));
            }
        }
        parent.set_height(ui, f64::from(grupo.len() as f32 * SOURCE_ROW));
    }
    with(|s| s.meters = meters);
    let conta = |g: &[&Dispositivo]| format!("{} / {}", g.iter().filter(|d| ligados.contains(&d.id)).count(), g.len());
    f.lblMicsCount.set_text(ui, conta(&mics));
    f.lblSpeakersCount.set_text(ui, conta(&saidas));
    let content = 14.0 + 15.0 + 6.0 + 18.0 + 15.0 + 6.0 + lista.len() as f32 * SOURCE_ROW + 14.0;
    f.lySources.set_height(ui, f64::from(content));
    render_legenda(ui);
    ui.layout();
}

fn alternar(ui: &mut Ui, id: &str, on: bool) {
    if with(|s| s.fase != Fase::Parado) {
        return;
    }
    with(|s| {
        if on {
            s.ligados.insert(id.to_owned());
        } else {
            s.ligados.remove(id);
        }
        // Guarda na ordem da lista.
        let ids: Vec<String> = s.dispositivos.iter().filter(|d| s.ligados.contains(&d.id)).map(|d| d.id.clone()).collect();
        s.cfg.ligados = Some(ids);
        config::salvar(&s.cfg);
    });
    ui.set_timeout(0, render_dispositivos);
}

fn render_legenda(ui: &mut Ui) {
    let Some(f) = frm(ui) else { return };
    let (lista, ligados, faixas) = with(|s| (s.dispositivos.clone(), s.ligados.clone(), faixas(s)));
    limpar(ui, f.lyLegend.id);
    struct L {
        kind: &'static str,
        rotulo: String,
        nome: String,
        cor: Option<Color>,
    }
    let mut itens = Vec::new();
    if lista.iter().any(|d| d.padrao) {
        itens.push(L { kind: "default", rotulo: "Padrão".into(), nome: "Dispositivo padrão do sistema".into(), cor: None });
    }
    let n_lig = lista.iter().filter(|d| ligados.contains(&d.id)).count();
    if n_lig >= 2 {
        itens.push(L { kind: "mix", rotulo: "Faixa 1".into(), nome: "Mix (todos)".into(), cor: None });
    }
    let mut por_faixa: Vec<(&Dispositivo, usize)> = lista.iter().filter_map(|d| faixas.get(&d.id).map(|t| (d, *t))).collect();
    por_faixa.sort_by_key(|(_, t)| *t);
    for (d, t) in por_faixa {
        let cor = (t > 1).then(|| track_color(ui, t));
        itens.push(L { kind: "track", rotulo: format!("Faixa {t}"), nome: d.nome.clone(), cor });
    }
    let fora: Vec<&Dispositivo> = lista.iter().filter(|d| !ligados.contains(&d.id)).collect();
    if !fora.is_empty() {
        let nome = if fora.len() == 1 { fora[0].nome.clone() } else { format!("{} dispositivos desligados", fora.len()) };
        itens.push(L { kind: "off", rotulo: "Sem faixa".into(), nome, cor: None });
    }
    for it in &itens {
        let Ok(row) = FraLegendRow::create_in(ui, f.lyLegend.id) else { continue };
        if it.kind == "off" {
            row.lyRow.set_opacity(ui, 0.7);
        }
        if it.kind == "default" {
            row.dotDefault.set_visible(ui, true);
        } else {
            let token = match (it.kind, it.cor) {
                ("mix", _) | ("track", None) => "text_muted".to_owned(),
                ("off", _) => "border_2".to_owned(),
                (_, Some(c)) => c.to_hex(),
                _ => "text_muted".to_owned(),
            };
            row.shpTrack.set_fill(ui, aylis::prelude::handles::ColorRef::token(&token));
            row.shpTrack.set_visible(ui, true);
        }
        row.lblTrack.set_text(ui, it.rotulo.as_str());
        row.lblName.set_text(ui, it.nome.as_str());
    }
    let h = if itens.is_empty() { 0.0 } else { 1.0 + 14.0 + 13.0 + 8.0 + itens.len() as f32 * LEGEND_ROW + 18.0 };
    f.pnlLegend.set_height(ui, f64::from(h));
    f.pnlLegend.set_visible(ui, !itens.is_empty());
}

// ---------------------------------------------------------------------------
// Gravar, pausar, parar
// ---------------------------------------------------------------------------

fn render_gravacao(ui: &mut Ui) {
    let Some(f) = frm(ui) else { return };
    let fase = with(|s| s.fase);
    let (status, cor, acao) = match fase {
        Fase::Parado => ("Pronto para gravar", "green", "Iniciar gravação"),
        Fase::Ocupado => ("Aguarde...", "amber", ""),
        Fase::Gravando => ("Gravando", "red", "Parar gravação"),
        Fase::Pausado => ("Pausado", "amber", "Parar gravação"),
    };
    f.lblStatus.set_text(ui, status);
    f.dotStatus.set_fill(ui, aylis::prelude::handles::ColorRef::token(cor));
    f.lblRecordAction.set_text(ui, acao);
    f.btnRecord.set_recording(ui, matches!(fase, Fase::Gravando | Fase::Pausado));
    f.btnRecord.set_paused(ui, fase == Fase::Pausado);
    f.btnRecord.set_finalizing(ui, fase == Fase::Ocupado);
    f.btnRecord.set_enabled(ui, fase != Fase::Ocupado && with(|s| s.area.is_some()));
    let ativo = matches!(fase, Fase::Gravando | Fase::Pausado);
    if let Some(l) = ui.get_mut::<ScreenLayout>(f.scrDisplays.id) {
        l.locked = fase != Fase::Parado;
    }
    f.scrDisplays.set_opacity(ui, if fase == Fase::Parado { 1.0 } else { 0.6 });
    f.pnlPause.set_visible(ui, ativo);
    f.lnCard.set_visible(ui, ativo);
    f.pnlRecordCard.set_height(ui, if ativo { 286.0 } else { 286.0 - 49.0 });
    f.btnPause.set_icon(ui, if fase == Fase::Pausado { "play" } else { "pause" });
    f.lblPause.set_text(ui, if fase == Fase::Pausado { "Retomar" } else { "Pausar" });
    f.lblPauseStatus.set_text(ui, if fase == Fase::Pausado { "A gravação continua no mesmo arquivo" } else { "Retoma no mesmo arquivo" });
    if fase == Fase::Parado {
        mostrar_tempo(ui, Duration::ZERO, 0);
    }
    ui.layout();
}

/// O botão grande: grava ou para.
pub fn gravar_ou_parar(ui: &mut Ui) {
    match with(|s| s.fase) {
        Fase::Parado => iniciar_gravacao(ui),
        Fase::Gravando | Fase::Pausado => parar(ui),
        Fase::Ocupado => {}
    }
}

fn iniciar_gravacao(ui: &mut Ui) {
    // As telas podem ter mudado (um monitor plugado) desde que a janela abriu.
    atualizar_telas(ui);
    let Some(area) = with(|s| telas_marcadas(s)) else { return };
    if area.monitores.is_empty() {
        toast(ui, "Nenhuma tela ligada", "Clique numa tela em \"Telas\" para ligar ao menos uma.", ToastKind::Warning);
        return;
    }
    let cfg = with(|s| gravador::Config {
        pasta: s.cfg.pasta.clone(),
        area,
        audios: s.dispositivos.iter().filter(|d| s.ligados.contains(&d.id)).cloned().collect(),
        fps: s.cfg.fps,
        qualidade: s.cfg.qualidade(),
        ffmpeg: "ffmpeg".into(),
    });
    with(|s| s.fase = Fase::Ocupado);
    render_gravacao(ui);
    render_dispositivos(ui);
    let slot = with(|s| s.gravacao.clone());
    let poster = ui.poster();
    std::thread::spawn(move || {
        let r = Gravacao::iniciar(cfg);
        let r = r.map(|g| {
            *slot.lock().unwrap() = Some(g);
        });
        poster.post(move |ui| {
            match r {
                Ok(()) => with(|s| s.fase = Fase::Gravando),
                Err(e) => {
                    with(|s| s.fase = Fase::Parado);
                    toast(ui, "Não deu para começar a gravar", &e, ToastKind::Error);
                }
            }
            render_gravacao(ui);
            render_dispositivos(ui);
        });
    });
}

/// Pausa ou retoma.
pub fn pausar(ui: &mut Ui) {
    let fase = with(|s| s.fase);
    if !matches!(fase, Fase::Gravando | Fase::Pausado) {
        return;
    }
    with(|s| s.fase = Fase::Ocupado);
    render_gravacao(ui);
    let slot = with(|s| s.gravacao.clone());
    let poster = ui.poster();
    std::thread::spawn(move || {
        let mut g = slot.lock().unwrap();
        let r = match g.as_mut() {
            Some(g) if fase == Fase::Gravando => {
                g.pausar();
                Ok(EstadoGravacao::Pausado)
            }
            Some(g) => g.retomar().map(|_| EstadoGravacao::Gravando),
            None => Err("Sem gravação.".to_owned()),
        };
        let (dur, tam) = g.as_ref().map(|g| (g.duracao(), g.tamanho())).unwrap_or_default();
        drop(g);
        poster.post(move |ui| {
            match r {
                Ok(EstadoGravacao::Pausado) => with(|s| s.fase = Fase::Pausado),
                Ok(EstadoGravacao::Gravando) => with(|s| s.fase = Fase::Gravando),
                Err(e) => {
                    with(|s| s.fase = Fase::Pausado);
                    toast(ui, "Não deu para retomar", &e, ToastKind::Error);
                }
            }
            mostrar_tempo(ui, dur, tam);
            render_gravacao(ui);
        });
    });
}

pub fn parar(ui: &mut Ui) {
    with(|s| s.fase = Fase::Ocupado);
    render_gravacao(ui);
    let slot = with(|s| s.gravacao.clone());
    let poster = ui.poster();
    std::thread::spawn(move || {
        let g = slot.lock().unwrap().take();
        let r = match g {
            Some(g) => g.parar(),
            None => Err("Sem gravação.".to_owned()),
        };
        poster.post(move |ui| {
            with(|s| s.fase = Fase::Parado);
            match r {
                Ok(p) => toast(ui, "Gravação salva", &p.file_name().unwrap_or_default().to_string_lossy(), ToastKind::Success),
                Err(e) => toast(ui, "Problema ao salvar a gravação", &e, ToastKind::Error),
            }
            render_gravacao(ui);
            render_dispositivos(ui);
            carregar_biblioteca(ui);
            if with(|s| s.fechar_depois) {
                ui.request_close();
            }
        });
    });
}

/// Fechar a janela gravando: para e salva antes, depois fecha.
pub fn pode_fechar(ui: &mut Ui) -> Result<(), String> {
    match with(|s| s.fase) {
        Fase::Parado => {
            with(|s| s.medidores.medir(&[]));
            Ok(())
        }
        Fase::Ocupado => {
            with(|s| s.fechar_depois = true);
            Err("Terminando a gravação...".into())
        }
        Fase::Gravando | Fase::Pausado => {
            with(|s| s.fechar_depois = true);
            toast(ui, "Salvando a gravação", "O NoOBS fecha assim que a gravação for salva.", ToastKind::Info);
            parar(ui);
            Err("Salvando a gravação...".into())
        }
    }
}

// ---------------------------------------------------------------------------
// Biblioteca
// ---------------------------------------------------------------------------

pub fn carregar_biblioteca(ui: &mut Ui) {
    let pasta = with(|s| s.cfg.pasta.clone());
    let itens = biblioteca::listar(&pasta);
    with(|s| {
        let caminhos: HashSet<&PathBuf> = itens.iter().map(|i| &i.caminho).collect();
        s.selecao.retain(|p| caminhos.contains(p));
        s.biblioteca = itens.clone();
    });
    render_biblioteca(ui);
    // Duração e miniatura de quem ainda não tem, numa thread.
    let faltam: Vec<Item> = with(|s| itens.into_iter().filter(|i| !s.duracoes.contains_key(&i.caminho) || !s.miniaturas.contains_key(&i.caminho)).collect());
    if faltam.is_empty() {
        return;
    }
    let poster = ui.poster();
    std::thread::spawn(move || {
        for it in faltam {
            let dur = biblioteca::duracao(&it.caminho);
            let thumb = biblioteca::miniatura(&it).and_then(|p| std::fs::read(p).ok());
            let caminho = it.caminho.clone();
            poster.post(move |ui| meta_chegou(ui, caminho, dur, thumb));
        }
    });
}

fn meta_chegou(ui: &mut Ui, caminho: PathBuf, dur: Option<f64>, thumb: Option<Vec<u8>>) {
    let image = thumb.map(Image::encoded);
    let card = with(|s| {
        if let Some(d) = dur {
            s.duracoes.insert(caminho.clone(), d);
        }
        if let Some(i) = &image {
            s.miniaturas.insert(caminho.clone(), i.clone());
        }
        s.cards.get(&caminho).copied()
    });
    let Some(card) = card else { return };
    if let Some(d) = dur {
        card.set_duration(ui, biblioteca::duracao_texto(d));
    }
    if let Some(img) = image {
        if let Some(mc) = ui.get_mut::<MediaCard>(card.id) {
            mc.set_image(Some(img));
        }
        ui.damage(card.id);
    }
}

fn periodo(t: std::time::SystemTime) -> (String, String) {
    const MESES: [&str; 12] = ["Janeiro", "Fevereiro", "Março", "Abril", "Maio", "Junho", "Julho", "Agosto", "Setembro", "Outubro", "Novembro", "Dezembro"];
    let d: chrono::DateTime<Local> = t.into();
    let hoje = Local::now().date_naive();
    let diff = (hoje - d.date_naive()).num_days();
    if diff <= 0 {
        return ("00".into(), "Hoje".into());
    }
    if diff < 2 {
        return ("01".into(), "Ontem".into());
    }
    if diff < 7 {
        return ("02".into(), "Esta semana".into());
    }
    (format!("99-{:06}", 999_999 - (d.year() * 100 + d.month0() as i32)), format!("{} {}", MESES[d.month0() as usize], d.year()))
}

fn colunas(ui: &mut Ui) -> usize {
    let Some(f) = frm(ui) else { return 4 };
    let w = ui.bounds(f.lyLibContent.id).map(|b| b.width).filter(|w| *w > 0.0);
    let w = w.or_else(|| ui.bounds(f.lyLibrary.id).map(|b| b.width - 44.0)).unwrap_or(1100.0);
    (((w + GAP) / (CARD_W + GAP)).floor() as usize).max(1)
}

fn altura_grade(n: usize, cols: usize) -> f32 {
    let linhas = n.div_ceil(cols.max(1));
    if linhas == 0 { 0.0 } else { linhas as f32 * (CARD_H + GAP) - GAP }
}

fn render_biblioteca(ui: &mut Ui) {
    let Some(f) = frm(ui) else { return };
    let cols = colunas(ui);
    let (itens, busca) = with(|s| {
        s.cols = cols;
        let q = s.busca.to_lowercase();
        (s.biblioteca.iter().filter(|i| q.is_empty() || i.nome.to_lowercase().contains(&q)).cloned().collect::<Vec<_>>(), q)
    });
    let total: u64 = itens.iter().map(|i| i.tamanho).sum();
    let n = itens.len();
    let mut meta = vec![if n == 1 { "1 gravação".to_owned() } else { format!("{n} gravações") }];
    if total > 0 {
        meta.push(format!("{} usados", biblioteca::tamanho_texto(total)));
    }
    f.lblLibMeta.set_text(ui, meta.join("   |   "));
    let vazio = itens.is_empty();
    f.lblLibEmpty.set_visible(ui, vazio);
    f.lblLibEmpty.set_text(
        ui,
        if !vazio {
            String::new()
        } else if busca.is_empty() {
            format!("Nenhuma gravação ainda. Elas ficam em {}.", with(|s| s.cfg.pasta.display().to_string()))
        } else {
            "Nenhuma gravação encontrada.".to_owned()
        },
    );
    // Agrupa por período, do mais novo para o mais velho.
    let mut ordem: Vec<(String, String)> = Vec::new();
    let mut grupos: HashMap<String, Vec<Item>> = HashMap::new();
    for it in &itens {
        let (k, rotulo) = periodo(it.modificado);
        grupos.entry(k.clone()).or_default().push(it.clone());
        if !ordem.iter().any(|(x, _)| x == &k) {
            ordem.push((k, rotulo));
        }
    }
    ordem.sort();
    let content = f.lyLibContent.id;
    limpar(ui, content);
    with(|s| s.cards.clear());
    let mut altura = 0.0;
    for (i, (k, rotulo)) in ordem.iter().enumerate() {
        let lista = grupos.remove(k).unwrap_or_default();
        let primeiro = i == 0;
        let Ok(g) = FraLibGroup::create_in(ui, content) else { continue };
        if primeiro {
            if let Some(cb) = ui.control_mut(g.lyHead.id) {
                cb.set_margins([0.0, FIRST_GAP, 0.0, 8.0]);
            }
        }
        g.lblTitle.set_text(ui, rotulo.as_str());
        let ids: Vec<PathBuf> = lista.iter().map(|i| i.caminho.clone()).collect();
        let todos = with(|s| !ids.is_empty() && ids.iter().all(|p| s.selecao.contains(p)));
        ui.without_change_events(|ui| g.chkAll.set_checked(ui, todos));
        ui.on(g.chkAll.id, "on_change", move |ui, _, _| selecionar_grupo(ui, &ids));
        let h = altura_grade(lista.len(), cols);
        g.flowCards.set_height(ui, f64::from(h));
        let gap = if primeiro { FIRST_GAP } else { GROUP_GAP };
        g.form.set_height(ui, f64::from(gap + GROUP_HEAD + h));
        for it in &lista {
            add_card(ui, g.flowCards.id, it);
        }
        altura += gap + GROUP_HEAD + h;
    }
    f.lyLibContent.set_height(ui, f64::from(altura));
    let vazio_h = if vazio { 60.0 } else { 0.0 };
    f.lyLibrary.set_height(ui, f64::from(20.0 + 30.0 + vazio_h + altura + 30.0));
    sync_selecao(ui);
    ui.layout();
}

fn add_card(ui: &mut Ui, grid: ComponentId, it: &Item) {
    let Ok(frame) = FraRecCard::create_in(ui, grid) else { return };
    let card = frame.mcCard;
    card.set_draggable(ui, false);
    card.set_title(ui, it.nome.as_str());
    card.set_subtitle(ui, biblioteca::tamanho_texto(it.tamanho));
    let dt: chrono::DateTime<Local> = it.modificado.into();
    card.set_hint(ui, dt.format("%d/%m/%Y %H:%M").to_string());
    let (dur, img, ordem, modo) = with(|s| {
        (s.duracoes.get(&it.caminho).copied(), s.miniaturas.get(&it.caminho).cloned(), s.selecao.iter().position(|p| p == &it.caminho).map_or(0, |p| p + 1), !s.selecao.is_empty())
    });
    if let Some(d) = dur {
        card.set_duration(ui, biblioteca::duracao_texto(d));
    }
    if let Some(img) = img {
        if let Some(mc) = ui.get_mut::<MediaCard>(card.id) {
            mc.set_image(Some(img));
        }
    }
    card.set_selected(ui, ordem > 0);
    card.set_order(ui, ordem as i64);
    card.set_selection_mode(ui, modo);
    let p = it.caminho.clone();
    ui.on(card.id, "on_click", move |ui, _, _| clicar_card(ui, &p));
    let p = it.caminho.clone();
    ui.on(card.id, "on_select", move |ui, _, _| alternar_selecao(ui, &p));
    let p = it.caminho.clone();
    ui.on(card.id, "on_context", move |ui, sender, args| {
        if let EventArgs::Pointer(e) = args {
            abrir_menu(ui, sender, &p, e.position);
        }
    });
    with(|s| s.cards.insert(it.caminho.clone(), card));
}

fn clicar_card(ui: &mut Ui, p: &PathBuf) {
    // Com seleção em curso, o clique seleciona; senão, abre.
    if with(|s| !s.selecao.is_empty()) {
        alternar_selecao(ui, p);
    } else {
        crate::player::abrir(ui, p);
    }
}

fn alternar_selecao(ui: &mut Ui, p: &PathBuf) {
    with(|s| {
        if let Some(i) = s.selecao.iter().position(|x| x == p) {
            s.selecao.remove(i);
        } else {
            s.selecao.push(p.clone());
        }
    });
    sync_selecao(ui);
}

fn selecionar_grupo(ui: &mut Ui, ids: &[PathBuf]) {
    with(|s| {
        let todos = ids.iter().all(|p| s.selecao.contains(p));
        if todos {
            s.selecao.retain(|p| !ids.contains(p));
        } else {
            for p in ids {
                if !s.selecao.contains(p) {
                    s.selecao.push(p.clone());
                }
            }
        }
    });
    sync_selecao(ui);
}

/// As marcas dos cartões e o botão de excluir conforme a seleção.
fn sync_selecao(ui: &mut Ui) {
    let (cards, selecao) = with(|s| (s.cards.clone(), s.selecao.clone()));
    let modo = !selecao.is_empty();
    for (p, card) in cards {
        let ordem = selecao.iter().position(|x| x == &p).map_or(0, |i| i + 1);
        card.set_selected(ui, ordem > 0);
        card.set_order(ui, ordem as i64);
        card.set_selection_mode(ui, modo);
    }
    if let Some(f) = frm(ui) {
        f.btnLibDelete.set_enabled(ui, modo);
        f.btnLibDelete.set_hint(ui, if modo { format!("Mandar {} para a lixeira", if selecao.len() == 1 { "a selecionada".to_owned() } else { format!("as {} selecionadas", selecao.len()) }) } else { "Selecione gravações para excluir".to_owned() });
    }
}

fn abrir_menu(ui: &mut Ui, card: ComponentId, p: &PathBuf, local: PointF) {
    let Some(f) = frm(ui) else { return };
    with(|s| s.menu_alvo = Some(p.clone()));
    let n = with(|s| if s.selecao.contains(p) { s.selecao.len() } else { 1 });
    f.miRecDelete.set_text(ui, if n > 1 { format!("Excluir {n} selecionadas") } else { "Excluir".to_owned() });
    if let Some(cb) = ui.control_mut(card) {
        cb.set_popup_menu(Some(f.pmLibRecording.id));
    }
    let origem = ui.absolute_rect(card).map_or(PointF::ZERO, |r| PointF::new(r.x, r.y));
    ui.open_popup_menu(card, PointF::new(origem.x + local.x, origem.y + local.y));
}

pub fn menu(ui: &mut Ui, item: ComponentId) {
    let Some(f) = frm(ui) else { return };
    let Some(p) = with(|s| s.menu_alvo.clone()) else { return };
    if item == f.miRecOpen.id {
        crate::player::abrir(ui, &p);
    } else if item == f.miRecReveal.id {
        mostrar_na_pasta(ui, &p);
    } else if item == f.miRecDelete.id {
        let alvos = with(|s| if s.selecao.contains(&p) { s.selecao.clone() } else { vec![p.clone()] });
        excluir(ui, alvos);
    }
}

/// Abre o gerenciador de arquivos com o arquivo marcado (pelo D-Bus do FileManager1, que o
/// Nautilus, o Dolphin, o Nemo e o Thunar atendem); sem ele, abre a pasta.
pub fn mostrar_na_pasta(ui: &mut Ui, p: &std::path::Path) {
    let uri = format!("file://{}", p.display());
    let ok = std::process::Command::new("dbus-send")
        .args(["--session", "--dest=org.freedesktop.FileManager1", "--type=method_call", "/org/freedesktop/FileManager1", "org.freedesktop.FileManager1.ShowItems"])
        .arg(format!("array:string:{uri}"))
        .arg("string:")
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    if !ok {
        if let Some(pai) = p.parent() {
            abrir_externo(ui, pai);
        }
    }
}

pub fn abrir_pasta(ui: &mut Ui) {
    let pasta = with(|s| s.cfg.pasta.clone());
    if let Err(e) = std::fs::create_dir_all(&pasta) {
        toast(ui, "Não deu para abrir a pasta", &e.to_string(), ToastKind::Error);
        return;
    }
    abrir_externo(ui, &pasta);
}

pub fn excluir_selecionadas(ui: &mut Ui) {
    let alvos = with(|s| s.selecao.clone());
    if !alvos.is_empty() {
        excluir(ui, alvos);
    }
}

fn excluir(ui: &mut Ui, alvos: Vec<PathBuf>) {
    let mut erros = Vec::new();
    for p in &alvos {
        if let Err(e) = biblioteca::para_lixeira(p) {
            erros.push(format!("{}: {e}", p.file_name().unwrap_or_default().to_string_lossy()));
        }
    }
    with(|s| s.selecao.clear());
    let ok = alvos.len() - erros.len();
    if ok > 0 {
        toast(ui, if ok == 1 { "Movida para a lixeira" } else { "Movidas para a lixeira" }, &if ok == 1 { "Dá para recuperar pela lixeira do sistema.".to_owned() } else { format!("{ok} gravações. Dá para recuperar pela lixeira do sistema.") }, ToastKind::Info);
    }
    if !erros.is_empty() {
        toast(ui, "Não deu para excluir", &erros.join("\n"), ToastKind::Error);
    }
    carregar_biblioteca(ui);
}

pub fn buscar(ui: &mut Ui, texto: String) {
    with(|s| s.busca = texto.trim().to_owned());
    render_biblioteca(ui);
}

pub fn redimensionou(ui: &mut Ui) {
    let cols = colunas(ui);
    if with(|s| s.cols) != cols {
        render_biblioteca(ui);
    }
}

// ---------------------------------------------------------------------------
// Configurações
// ---------------------------------------------------------------------------

pub fn config_atual() -> Config {
    with(|s| s.cfg.clone())
}

pub fn gravando() -> bool {
    with(|s| s.fase != Fase::Parado)
}

/// As opções novas valem já (a pasta muda a biblioteca).
pub fn salvar_config(ui: &mut Ui, cfg: Config) {
    let mudou_pasta = with(|s| s.cfg.pasta != cfg.pasta);
    let mudou_tema = with(|s| s.cfg.tema != cfg.tema);
    config::salvar(&cfg);
    if mudou_tema {
        aplicar_tema(ui, &cfg.tema);
    }
    with(|s| s.cfg = cfg);
    if mudou_pasta {
        carregar_biblioteca(ui);
    }
    ui.invalidate();
}
