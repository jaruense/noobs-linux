//! Os eventos do form frmPlayer.

#[allow(unused_imports)]
use aylis::prelude::*;

use crate::generated::FrmPlayer;

#[derive(Default)]
pub struct Data {}

#[allow(non_snake_case)]
impl FrmPlayer {
    pub fn player_close(&mut self, ui: &mut Ui, sender: crate::generated::Form) {
        let _ = sender;
        crate::player::fechou(ui);
    }

    pub fn reveal_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = (ui, sender);
        if let Some(p) = crate::player::atual() {
            crate::app::mostrar_na_pasta(&p);
        }
    }

    pub fn player_error(&mut self, ui: &mut Ui, sender: crate::generated::VideoPlayer, value: String) {
        let _ = sender;
        crate::app::toast(ui, "O player não abriu o vídeo", &format!("{value}\nO player usa o GStreamer: instale gstreamer1.0-plugins-good, -bad e gstreamer1.0-libav."), ToastKind::Error);
    }
}
