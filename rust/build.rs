//! Embute o projeto Aylis da pasta de cima (`NoOBS.aylisproj`, forms, temas, assets e as
//! traduções de `locales/`) e marca a versão (`git describe`).
use std::process::Command;

fn main() {
    aylis_build::project();
    println!("cargo:rerun-if-changed=../.git/HEAD");
    println!("cargo:rerun-if-changed=../.git/refs/tags");
    let versao = Command::new("git")
        .args(["describe", "--tags", "--always", "--dirty"])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned())
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| "dev".to_owned());
    println!("cargo:rustc-env=NOOBS_APP_VERSION={versao}");
}
