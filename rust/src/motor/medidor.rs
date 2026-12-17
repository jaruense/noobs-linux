//! Os medidores de nível: um `parec` por dispositivo lê o som em baixa taxa (8 kHz, s16
//! estéreo) e guarda o pico de cada canal; a tela lê os picos a cada 100 ms.

use std::collections::HashMap;
use std::io::Read;
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};

type Picos = Arc<Mutex<HashMap<String, (f32, f32)>>>;

#[derive(Default)]
pub struct Medidores {
    picos: Picos,
    leitores: HashMap<String, Child>,
}

impl Medidores {
    /// Mede exatamente os dispositivos de `ids`: abre os que faltam e fecha os que saíram.
    pub fn medir(&mut self, ids: &[String]) {
        let fora: Vec<String> = self.leitores.keys().filter(|k| !ids.contains(k)).cloned().collect();
        for id in fora {
            if let Some(mut c) = self.leitores.remove(&id) {
                let _ = c.kill();
                let _ = c.wait();
            }
            self.picos.lock().unwrap().remove(&id);
        }
        for id in ids {
            if self.leitores.contains_key(id) {
                continue;
            }
            let Ok(mut child) = Command::new("parec")
                .args(["--raw", "--format=s16le", "--rate=8000", "--channels=2", "--latency-msec=50", "--client-name=NoOBS (medidor)", "-d", id])
                .stdout(Stdio::piped())
                .stderr(Stdio::null())
                .spawn()
            else {
                continue;
            };
            let Some(mut out) = child.stdout.take() else { continue };
            let picos = self.picos.clone();
            let id_t = id.clone();
            std::thread::spawn(move || {
                // 40 ms de som por leitura: 320 quadros de 4 bytes.
                let mut buf = [0u8; 1280];
                let mut acum = (0f32, 0f32);
                let mut n = 0;
                while out.read_exact(&mut buf).is_ok() {
                    for q in buf.chunks_exact(4) {
                        let l = (i16::from_le_bytes([q[0], q[1]]) as f32 / 32768.0).abs();
                        let r = (i16::from_le_bytes([q[2], q[3]]) as f32 / 32768.0).abs();
                        acum.0 = acum.0.max(l);
                        acum.1 = acum.1.max(r);
                    }
                    n += 1;
                    if n == 2 {
                        if let Ok(mut p) = picos.lock() {
                            p.insert(id_t.clone(), acum);
                        }
                        acum = (0.0, 0.0);
                        n = 0;
                    }
                }
            });
            self.leitores.insert(id.clone(), child);
        }
    }

    /// O pico mais recente de cada dispositivo (0..1, esquerdo e direito).
    pub fn picos(&self) -> HashMap<String, (f32, f32)> {
        self.picos.lock().map(|p| p.clone()).unwrap_or_default()
    }
}

impl Drop for Medidores {
    fn drop(&mut self) {
        self.medir(&[]);
    }
}
