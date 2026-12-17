//! O motor do NoOBS para Linux, sem nada de interface (dá para testar sozinho):
//!
//! - [`telas`]: os monitores do X11 (RandR);
//! - [`dispositivos`]: microfones e saídas do PulseAudio/PipeWire;
//! - [`gravador`]: a captura (ffmpeg: x11grab + pulse → x264/AAC em MKV), pausa e recuperação;
//! - [`medidor`]: os níveis de áudio de cada dispositivo;
//! - [`biblioteca`]: as gravações da pasta, miniaturas e lixeira.

pub mod biblioteca;
pub mod dispositivos;
pub mod gravador;
pub mod medidor;
pub mod telas;
