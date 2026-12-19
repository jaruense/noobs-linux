//! Os eventos do form frmMain: cada um chama a tela principal ([`crate::app`]).

#[allow(unused_imports)]
use aylis::prelude::*;

use crate::app;
use crate::generated::FrmMain;

/// O estado do form: fica em [`crate::app`] (a tela principal é uma só).
#[derive(Default)]
pub struct Data {}

#[allow(non_snake_case)]
impl FrmMain {
    pub fn main_window_created(&mut self, ui: &mut Ui, sender: crate::generated::Form) {
        let _ = sender;
        app::iniciar(ui);
    }

    /// `on_close_query`: gravando, salva antes de fechar.
    pub fn close_query(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) -> Result<(), String> {
        let _ = (sender, args);
        app::pode_fechar(ui)
    }

    pub fn settings_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = sender;
        crate::settings::abrir(ui);
    }

    pub fn record_click(&mut self, ui: &mut Ui, sender: crate::generated::RecordButton) {
        let _ = sender;
        app::gravar_ou_parar(ui);
    }

    pub fn pause_click(&mut self, ui: &mut Ui, sender: ComponentId) {
        let _ = sender;
        app::pausar(ui);
    }

    /// Clicou numa tela em "Telas": liga ou desliga.
    pub fn display_change(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        app::tela_mudou(ui, sender, args);
    }

    pub fn library_resize(&mut self, ui: &mut Ui, sender: crate::generated::Layout) {
        let _ = sender;
        app::redimensionou(ui);
    }

    pub fn library_search(&mut self, ui: &mut Ui, sender: crate::generated::Edit, value: String) {
        let _ = sender;
        app::buscar(ui, value);
    }

    pub fn library_open_dir(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = sender;
        app::abrir_pasta(ui);
    }

    pub fn library_delete(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = sender;
        app::excluir_selecionadas(ui);
    }

    pub fn library_menu(&mut self, ui: &mut Ui, sender: crate::generated::MenuItem) {
        app::menu(ui, sender.id);
    }
}
