//! A janela de configurações: a pasta, a qualidade, os quadros por segundo e o tema.

use aylis::prelude::*;

use crate::generated::FrmSettings;

const QUALIDADES: [&str; 3] = ["alta", "media", "economica"];
const FPS: [u32; 2] = [30, 60];

pub fn abrir(ui: &mut Ui) {
    match FrmSettings::create(ui) {
        Ok(id) => {
            preencher(ui);
            ui.show(id);
            if let Some(f) = FrmSettings::components(ui) {
                let _ = f.form.bring_to_front(ui);
            }
        }
        Err(e) => crate::app::toast(ui, "Não deu para abrir as configurações", &e.to_string(), ToastKind::Error),
    }
}

pub fn preencher(ui: &mut Ui) {
    let Some(f) = FrmSettings::components(ui) else { return };
    let c = crate::app::config_atual();
    f.edtRecordDir.set_text(ui, c.pasta.to_string_lossy().into_owned());
    f.cbQuality.set_item_index(ui, QUALIDADES.iter().position(|q| *q == c.qualidade).unwrap_or(1) as i64);
    f.cbFps.set_item_index(ui, FPS.iter().position(|x| *x == c.fps).unwrap_or(0) as i64);
    f.cbTheme.set_item_index(ui, if c.tema == "claro" { 1 } else { 0 });
    f.lblVersion.set_text(ui, format!("NoOBS para Linux {}", env!("NOOBS_APP_VERSION")));
    let travado = crate::app::gravando();
    for c in [f.cbQuality.id, f.cbFps.id, f.edtRecordDir.id, f.btnRecordDir.id] {
        if let Some(cb) = ui.control_mut(c) {
            cb.set_enabled(!travado);
        }
    }
    f.lblQualityHint.set_text(
        ui,
        if travado { "Gravando: a qualidade, os quadros e a pasta mudam na próxima gravação, depois de parar." } else { "Grava por qualidade, não por taxa fixa: tela parada quase não ocupa espaço." },
    );
}

pub fn salvar(ui: &mut Ui) -> Result<(), String> {
    let Some(f) = FrmSettings::components(ui) else { return Ok(()) };
    let mut c = crate::app::config_atual();
    let pasta = f.edtRecordDir.text(ui).trim().to_owned();
    if pasta.is_empty() {
        return Err("Escolha a pasta das gravações.".into());
    }
    let pasta = std::path::PathBuf::from(pasta);
    if !pasta.is_absolute() {
        return Err("A pasta precisa ser um caminho completo (começando com /).".into());
    }
    std::fs::create_dir_all(&pasta).map_err(|e| format!("Não deu para criar a pasta: {e}"))?;
    c.pasta = pasta;
    c.qualidade = QUALIDADES.get(f.cbQuality.item_index(ui).max(0) as usize).unwrap_or(&"media").to_string();
    c.fps = *FPS.get(f.cbFps.item_index(ui).max(0) as usize).unwrap_or(&30);
    c.tema = if f.cbTheme.item_index(ui) == 1 { "claro".into() } else { "escuro".into() };
    crate::app::salvar_config(ui, c);
    Ok(())
}
