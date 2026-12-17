//! NoOBS para Linux: gravador de tela com interface no Aylis.
//!
//! - [`motor`]: a captura (X11 + PulseAudio/PipeWire + FFmpeg), sem nada de interface;
//! - [`app`]: a tela principal (gravar, dispositivos, telas, biblioteca);
//! - [`settings`] e [`player`]: as outras janelas;
//! - `generated`: o que a IDE do Aylis gera (as structs dos forms e o registro).

#[rustfmt::skip]
#[path = "../generated/mod.rs"]
pub mod generated;

pub mod app;
pub mod config;
pub mod motor;
pub mod player;
pub mod settings;

/// Cria o aplicativo: o projeto Aylis embutido (forms, temas, assets), os handlers dos forms
/// e o tema escolhido.
pub fn app() -> Result<aylis::Application, aylis::Error> {
    let mut app = aylis::Application::bundled(aylis::include_project!())?;
    generated::register(&mut app.ui);
    app::aplicar_tema(&mut app.ui, &config::carregar().tema);
    Ok(app)
}
