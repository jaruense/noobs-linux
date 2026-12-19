# NoOBS para Linux

Gravador de tela para Linux com interface no [Aylis](https://github.com/e-rust/aylis),
baseado no [NoOBS](https://github.com/e-rust/noobs) do Windows (MIT). Usa os mesmos forms,
temas e visual; o motor de captura foi reescrito para Linux.

## O que já faz (versão 0.1)

- **Escolhe as telas**: clique em cada monitor em "Telas" para ligar ou desligar (com
  prévia ao vivo). As ligadas entram num arquivo só, na posição real.
- **Cada microfone e saída na própria faixa**: com dois ou mais dispositivos, a faixa 1 é a
  mistura de todos e as outras ficam isoladas, uma por dispositivo, com o nome dele (abre no
  DaVinci/Premiere/Kdenlive com as faixas nomeadas). Saídas são gravadas pelo *monitor* do
  PulseAudio/PipeWire.
- **Medidores de nível** ao vivo para cada dispositivo e a legenda das faixas.
- **Pausa sem abrir outro arquivo**: o vídeo sai inteiro, sem o trecho pausado.
- **Grava por qualidade** (x264 CRF), não por taxa fixa: tela parada quase não ocupa espaço.
- **À prova de queda**: grava em MKV em trechos; se o app ou o computador cair, a gravação é
  recuperada na próxima abertura.
- **Biblioteca**: as gravações agrupadas por data, com miniatura, duração, busca, seleção,
  "mostrar na pasta" e exclusão **pela lixeira** do sistema.
- **Player** embutido (VideoPlayer do Aylis, via GStreamer).
- **Configurações**: pasta das gravações, qualidade, 30/60 fps e tema escuro/claro.

## Ainda não tem (comparado ao NoOBS do Windows)

Buffer em memória, exportação/recorte/junção, captura de uma janela só, detecção de
chamadas, transcrição, atalho global, ícone na bandeja e Wayland (por enquanto só X11).

## Requisitos (Debian/Ubuntu)

```bash
# Para rodar
sudo apt install ffmpeg pulseaudio-utils xdg-user-dirs \
  gstreamer1.0-plugins-good gstreamer1.0-plugins-bad gstreamer1.0-libav

# Para compilar (as bibliotecas do Aylis)
sudo apt install build-essential pkg-config libx11-dev libxcursor-dev libxrandr-dev libxi-dev \
  libxkbcommon-dev libxkbcommon-x11-dev libwayland-dev libfontconfig1-dev libfreetype-dev \
  libgl1-mesa-dev libegl1-mesa-dev libasound2-dev libudev-dev
```

Funciona com PulseAudio ou PipeWire (pelo `pipewire-pulse`, padrão no Debian 12/13). A sessão
precisa ser **X11** (`echo $XDG_SESSION_TYPE` deve dizer `x11`).

## Compilar e rodar

O projeto acha o Aylis em `.aylis/sdk`, um link para a instalação do Aylis desta máquina (fora
do git). A IDE do Aylis cria o link ao abrir o projeto; na linha de comando:

```bash
git clone https://github.com/e-rust/aylis ~/aylis          # ou a sua instalação do Aylis
ln -s ~/aylis .aylis/sdk

cd rust
cargo run --release
```

Ou abra `NoOBS.aylisproj` na IDE do Aylis (forms em `forms/`, temas em `themes/`, código em
`rust/src/`) e use Compilar/Executar. Depois de mudar um form, a IDE (ou
`aylis-tool generate NoOBS.aylisproj`) refaz `rust/generated/`.

## Pacote .deb

```bash
cd rust && cargo build --release
packaging/build-deb.sh rust/target/release/noobs-linux 0.1.1 dist
```

O script calcula a glibc mínima pelo binário. Para um pacote que rode do Debian 12 / Ubuntu
22.04 em diante, compile contra um sysroot com glibc 2.35 e a libstdc++ do GCC 11/12.

## Testes

```bash
cd rust
cargo test                                         # o motor, sem X nem som
NOOBS_TESTE_REAL=1 cargo test --test gravacao_real # grava de verdade: 3 s, pausa, 2 s, emenda
```

## Como funciona

| Parte | Onde | O quê |
|---|---|---|
| Telas | `rust/src/motor/telas.rs` | Monitores pelo RandR (x11rb) |
| Áudio | `rust/src/motor/dispositivos.rs` | Microfones e saídas pelo `pactl` |
| Gravação | `rust/src/motor/gravador.rs` | `ffmpeg` (x11grab + pulse → x264/AAC em MKV), um processo por trecho; parar emenda com `-c copy` |
| Medidores | `rust/src/motor/medidor.rs` | Um `parec` a 8 kHz por dispositivo |
| Biblioteca | `rust/src/motor/biblioteca.rs` | Lista, `ffprobe`, miniaturas em `~/.cache/noobs-linux`, lixeira freedesktop |
| Interface | `rust/src/app.rs`, `settings.rs`, `player.rs` | A tela principal e as janelas |

As opções ficam em `~/.config/noobs-linux/config.json`; as gravações, por padrão, em
`~/Vídeos/NoOBS`.

## Licença

MIT, como o NoOBS original (Copyright (c) 2026 Eduardo). Veja `LICENSE`.
