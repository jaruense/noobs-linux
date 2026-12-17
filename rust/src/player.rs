//! O player: uma janela com o `VideoPlayer` do Aylis (GStreamer no Linux). Espaço toca e
//! pausa; ← e → andam 5 s (10 s com Shift).

use std::path::{Path, PathBuf};

use aylis::prelude::*;

use crate::generated::FrmPlayer;

thread_local! {
    static ATUAL: std::cell::RefCell<Option<PathBuf>> = const { std::cell::RefCell::new(None) };
}

pub fn abrir(ui: &mut Ui, caminho: &Path) {
    let id = match FrmPlayer::create(ui) {
        Ok(id) => id,
        Err(e) => {
            crate::app::toast(ui, "Não deu para abrir o player", &e.to_string(), ToastKind::Error);
            return;
        }
    };
    ATUAL.with(|a| *a.borrow_mut() = Some(caminho.to_path_buf()));
    let Some(f) = FrmPlayer::components(ui) else { return };
    let nome = caminho.file_stem().unwrap_or_default().to_string_lossy().into_owned();
    f.form.set_caption(ui, format!("{nome} — NoOBS"));
    f.lblPlayerTitle.set_text(ui, nome);
    f.vidPlayer.set_autoplay(ui, true);
    f.vidPlayer.set_file(ui, caminho.to_string_lossy().into_owned());
    ui.show(id);
    let _ = f.form.bring_to_front(ui);
    ui.set_focus(f.vidPlayer.id);
}

pub fn atual() -> Option<PathBuf> {
    ATUAL.with(|a| a.borrow().clone())
}

pub fn fechou(ui: &mut Ui) {
    if let Some(f) = FrmPlayer::components(ui) {
        f.vidPlayer.set_file(ui, "");
    }
    ATUAL.with(|a| *a.borrow_mut() = None);
}
