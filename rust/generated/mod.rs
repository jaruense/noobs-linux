//! O que a IDE do Aylis refaz a cada "Gerar código" (não edite): o acesso tipado aos
//! componentes, a struct de cada form e o registro. O código dos forms é seu, em
//! `src/forms/`.

use aylis::prelude::Ui;

pub mod components;
pub use components::*;

#[path = "../src/forms/main.rs"]
pub mod main;

#[path = "../src/forms/settings.rs"]
pub mod settings;

#[path = "../src/forms/player.rs"]
pub mod player;

#[path = "../src/forms/main/source_row.rs"]
pub mod main_source_row;

#[path = "../src/forms/main/legend_row.rs"]
pub mod main_legend_row;

#[path = "../src/forms/library/group.rs"]
pub mod library_group;

#[path = "../src/forms/library/rec_card.rs"]
pub mod library_rec_card;

/// Registra as classes dos forms (cada form aberto ganha a instância dele), os handlers e
/// as classes dos pacotes de código.
pub fn register(ui: &mut Ui) {
    ui.register_form_class("frmMain", FrmMain::bind);
    ui.register_handler("frmMain.main_window_created", aylis::prelude::instances::form_handler(FrmMain::main_window_created));
    ui.register_handler("frmMain.close_query", aylis::prelude::instances::form_handler(FrmMain::close_query));
    ui.register_handler("frmMain.settings_click", aylis::prelude::instances::form_handler(FrmMain::settings_click));
    ui.register_handler("frmMain.record_click", aylis::prelude::instances::form_handler(FrmMain::record_click));
    ui.register_handler("frmMain.pause_click", aylis::prelude::instances::form_handler(FrmMain::pause_click));
    ui.register_handler("frmMain.display_change", aylis::prelude::instances::form_handler(FrmMain::display_change));
    ui.register_handler("frmMain.library_resize", aylis::prelude::instances::form_handler(FrmMain::library_resize));
    ui.register_handler("frmMain.library_search", aylis::prelude::instances::form_handler(FrmMain::library_search));
    ui.register_handler("frmMain.library_open_dir", aylis::prelude::instances::form_handler(FrmMain::library_open_dir));
    ui.register_handler("frmMain.library_delete", aylis::prelude::instances::form_handler(FrmMain::library_delete));
    ui.register_handler("frmMain.library_menu", aylis::prelude::instances::form_handler(FrmMain::library_menu));
    ui.register_form_class("frmSettings", FrmSettings::bind);
    ui.register_handler("frmSettings.settings_show", aylis::prelude::instances::form_handler(FrmSettings::settings_show));
    ui.register_handler("frmSettings.record_dir_click", aylis::prelude::instances::form_handler(FrmSettings::record_dir_click));
    ui.register_handler("frmSettings.save_click", aylis::prelude::instances::form_handler(FrmSettings::save_click));
    ui.register_handler("frmSettings.cancel_click", aylis::prelude::instances::form_handler(FrmSettings::cancel_click));
    ui.register_form_class("frmPlayer", FrmPlayer::bind);
    ui.register_handler("frmPlayer.player_close", aylis::prelude::instances::form_handler(FrmPlayer::player_close));
    ui.register_handler("frmPlayer.reveal_click", aylis::prelude::instances::form_handler(FrmPlayer::reveal_click));
    ui.register_handler("frmPlayer.player_error", aylis::prelude::instances::form_handler(FrmPlayer::player_error));
    ui.register_form_class("fraSourceRow", FraSourceRow::bind);
    ui.register_form_class("fraLegendRow", FraLegendRow::bind);
    ui.register_form_class("fraLibGroup", FraLibGroup::bind);
    ui.register_form_class("fraRecCard", FraRecCard::bind);
}
