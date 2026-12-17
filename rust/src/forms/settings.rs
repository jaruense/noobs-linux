//! Os eventos do form frmSettings.

#[allow(unused_imports)]
use aylis::prelude::*;

use crate::generated::FrmSettings;

#[derive(Default)]
pub struct Data {}

#[allow(non_snake_case)]
impl FrmSettings {
    pub fn settings_show(&mut self, ui: &mut Ui, sender: crate::generated::Form) {
        let _ = sender;
        crate::settings::preencher(ui);
    }

    pub fn record_dir_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = sender;
        let dlg = self.dlgRecordDir;
        let ed = self.edtRecordDir;
        dlg.set_initial_dir(ui, ed.text(ui));
        ui.on(dlg.id, "on_select", move |ui, _, args| {
            if let EventArgs::List(l) = args {
                if let Some(p) = l.first() {
                    ed.set_text(ui, p.as_str());
                }
            }
        });
        dlg.execute(ui);
    }

    pub fn save_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = sender;
        match crate::settings::salvar(ui) {
            Ok(()) => {
                self.form.close(ui);
            }
            Err(e) => {
                self.lblQualityHint.set_text(ui, e);
            }
        }
    }

    pub fn cancel_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = sender;
        self.form.close(ui);
    }
}
