//! Os monitores do X11 (RandR): a posição e o tamanho de cada um. No X11 todos os
//! monitores são pedaços de uma tela só (a janela raiz), e é ela que se grava: um arquivo
//! com todos os monitores lado a lado, na posição real.

use x11rb::connection::Connection;
use x11rb::protocol::randr::ConnectionExt as _;
use x11rb::protocol::xproto::ConnectionExt as _;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Monitor {
    pub nome: String,
    pub x: i32,
    pub y: i32,
    pub largura: u32,
    pub altura: u32,
    pub principal: bool,
}

/// A tela inteira do X (o que o x11grab grava) e os monitores dentro dela.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Area {
    /// O `DISPLAY` (`:0`), o que vai no `-i` do x11grab.
    pub display: String,
    pub largura: u32,
    pub altura: u32,
    pub monitores: Vec<Monitor>,
}

impl Area {
    /// O retângulo que cobre todos os monitores (sem a sobra da janela raiz).
    pub fn caixa(&self) -> (i32, i32, u32, u32) {
        if self.monitores.is_empty() {
            return (0, 0, self.largura, self.altura);
        }
        let x0 = self.monitores.iter().map(|m| m.x).min().unwrap_or(0).max(0);
        let y0 = self.monitores.iter().map(|m| m.y).min().unwrap_or(0).max(0);
        let x1 = self.monitores.iter().map(|m| m.x + m.largura as i32).max().unwrap_or(0).min(self.largura as i32);
        let y1 = self.monitores.iter().map(|m| m.y + m.altura as i32).max().unwrap_or(0).min(self.altura as i32);
        (x0, y0, (x1 - x0).max(2) as u32, (y1 - y0).max(2) as u32)
    }
}

/// Lê os monitores do X. Sem X (no Wayland puro, por exemplo), devolve o erro.
pub fn ler() -> Result<Area, String> {
    let display = std::env::var("DISPLAY").map_err(|_| "Sem DISPLAY: o NoOBS para Linux grava pelo X11 e não achou uma sessão X.".to_owned())?;
    let (conn, tela) = x11rb::connect(Some(&display)).map_err(|e| format!("Não deu para abrir o X ({display}): {e}"))?;
    let raiz = &conn.setup().roots[tela];
    let mut area = Area { display, largura: u32::from(raiz.width_in_pixels), altura: u32::from(raiz.height_in_pixels), monitores: Vec::new() };
    if let Ok(resp) = conn.randr_get_monitors(raiz.root, true).map_err(|e| e.to_string()).and_then(|c| c.reply().map_err(|e| e.to_string())) {
        for m in resp.monitors {
            let nome = conn
                .get_atom_name(m.name)
                .ok()
                .and_then(|c| c.reply().ok())
                .map(|r| String::from_utf8_lossy(&r.name).into_owned())
                .unwrap_or_else(|| "Monitor".to_owned());
            area.monitores.push(Monitor { nome, x: i32::from(m.x), y: i32::from(m.y), largura: u32::from(m.width), altura: u32::from(m.height), principal: m.primary });
        }
    }
    if area.monitores.is_empty() {
        area.monitores.push(Monitor { nome: "Tela".to_owned(), x: 0, y: 0, largura: area.largura, altura: area.altura, principal: true });
    }
    // A menor primeiro: com telas sobrepostas (um projetor espelhando parte da tela), o
    // clique no seletor cai na menor, que dá para ligar e desligar.
    area.monitores.sort_by_key(|m| (u64::from(m.largura) * u64::from(m.altura), m.x, m.y));
    Ok(area)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn caixa_cobre_os_monitores() {
        let m = |x, y, w, h| Monitor { nome: String::new(), x, y, largura: w, altura: h, principal: false };
        let a = Area { display: ":0".into(), largura: 3840, altura: 1080, monitores: vec![m(0, 0, 1920, 1080), m(1920, 0, 1920, 1080)] };
        assert_eq!(a.caixa(), (0, 0, 3840, 1080));
        // Um monitor só, numa raiz maior (sobra de um monitor desligado).
        let b = Area { display: ":0".into(), largura: 3840, altura: 1080, monitores: vec![m(1920, 0, 1920, 1080)] };
        assert_eq!(b.caixa(), (1920, 0, 1920, 1080));
    }
}
