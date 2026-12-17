//! Os dispositivos de áudio do PulseAudio/PipeWire (pelo `pactl`, que o PipeWire também
//! atende pelo `pipewire-pulse`): os microfones e as saídas. Uma saída se grava pelo
//! "monitor" dela, a fonte que o servidor de som cria ao lado de cada alto-falante.

use std::process::Command;

use serde::Deserialize;

/// Microfone ou saída (alto-falante, fone, HDMI...).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tipo {
    Microfone,
    Saida,
}

/// Um dispositivo de áudio que dá para gravar.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dispositivo {
    /// O nome da fonte no servidor de som (o `-i` do ffmpeg e o `-d` do `parec`).
    pub id: String,
    /// O nome que aparece na tela.
    pub nome: String,
    pub tipo: Tipo,
    /// O padrão do sistema (o microfone ou a saída escolhidos nas configurações de som).
    pub padrao: bool,
    pub bluetooth: bool,
}

#[derive(Deserialize)]
struct Fonte {
    name: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    properties: std::collections::HashMap<String, String>,
    /// No `pactl` de fonte, o campo `monitor_source` traz a SAÍDA que ela monitora.
    #[serde(default)]
    monitor_source: Option<String>,
}

#[derive(Deserialize)]
struct Saida {
    name: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    properties: std::collections::HashMap<String, String>,
}

fn pactl(args: &[&str]) -> Result<String, String> {
    let out = Command::new("pactl")
        .args(args)
        .output()
        .map_err(|e| format!("Não deu para rodar o pactl ({e}). Instale o pacote pulseaudio-utils."))?;
    if !out.status.success() {
        return Err(format!("pactl {}: {}", args.join(" "), String::from_utf8_lossy(&out.stderr).trim()));
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_owned())
}

/// Lista os microfones e as saídas, os padrões primeiro.
pub fn listar() -> Result<Vec<Dispositivo>, String> {
    let fontes: Vec<Fonte> = serde_json::from_str(&pactl(&["-f", "json", "list", "sources"])?).map_err(|e| format!("Resposta do pactl inesperada: {e}"))?;
    let saidas: Vec<Saida> = serde_json::from_str(&pactl(&["-f", "json", "list", "sinks"])?).map_err(|e| format!("Resposta do pactl inesperada: {e}"))?;
    let fonte_padrao = pactl(&["get-default-source"]).unwrap_or_default();
    let saida_padrao = pactl(&["get-default-sink"]).unwrap_or_default();
    Ok(montar(fontes, saidas, &fonte_padrao, &saida_padrao))
}

fn montar(fontes: Vec<Fonte>, saidas: Vec<Saida>, fonte_padrao: &str, saida_padrao: &str) -> Vec<Dispositivo> {
    let mut lista = Vec::new();
    for f in fontes {
        let monitor = f.properties.get("device.class").is_some_and(|c| c == "monitor");
        let bluetooth = f.properties.get("device.bus").is_some_and(|b| b == "bluetooth");
        if monitor {
            // O monitor de uma saída: o nome e o padrão são os da saída.
            let alvo = f.monitor_source.clone().filter(|s| !s.is_empty() && s != "n/a").unwrap_or_else(|| f.name.trim_end_matches(".monitor").to_owned());
            let saida = saidas.iter().find(|s| s.name == alvo);
            let nome = saida.map(|s| s.description.clone()).filter(|d| !d.is_empty()).unwrap_or_else(|| f.description.trim_start_matches("Monitor of ").to_owned());
            let bluetooth = bluetooth || saida.is_some_and(|s| s.properties.get("device.bus").is_some_and(|b| b == "bluetooth"));
            lista.push(Dispositivo { id: f.name, nome, tipo: Tipo::Saida, padrao: alvo == saida_padrao, bluetooth });
        } else {
            let nome = if f.description.is_empty() { f.name.clone() } else { f.description };
            let padrao = f.name == fonte_padrao;
            lista.push(Dispositivo { id: f.name, nome, tipo: Tipo::Microfone, padrao, bluetooth });
        }
    }
    lista.sort_by_key(|d| (d.tipo == Tipo::Saida, !d.padrao));
    lista
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn monitor_vira_saida_com_o_nome_da_saida() {
        let fontes: Vec<Fonte> = serde_json::from_str(
            r#"[
            {"name":"alsa_output.pci.monitor","description":"Monitor of Áudio interno","monitor_source":"alsa_output.pci","properties":{"device.class":"monitor"}},
            {"name":"alsa_input.usb","description":"Microfone USB","properties":{"device.class":"sound"}},
            {"name":"alsa_input.pci","description":"Microfone interno","properties":{"device.class":"sound"}}
        ]"#,
        )
        .unwrap();
        let saidas: Vec<Saida> = serde_json::from_str(r#"[{"name":"alsa_output.pci","description":"Alto-falantes","properties":{}}]"#).unwrap();
        let l = montar(fontes, saidas, "alsa_input.pci", "alsa_output.pci");
        assert_eq!(l.len(), 3);
        assert_eq!(l[0].id, "alsa_input.pci");
        assert!(l[0].padrao);
        assert_eq!(l[1].nome, "Microfone USB");
        assert_eq!(l[2].tipo, Tipo::Saida);
        assert_eq!(l[2].nome, "Alto-falantes");
        assert!(l[2].padrao);
    }
}
