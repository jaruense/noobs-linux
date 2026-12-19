#!/bin/sh
# Monta o pacote .deb do NoOBS para Linux a partir de um binário já compilado.
#   packaging/build-deb.sh <binário> [versão] [pasta de saída]
# Para um binário que rode também no Debian 12 (glibc 2.36), compile com o cargo-zigbuild:
#   cd rust && cargo zigbuild --release --target x86_64-unknown-linux-gnu.2.36
set -eu
BIN=$1
VERSAO=${2:-0.1.0}
SAIDA=${3:-.}
AQUI=$(cd "$(dirname "$0")" && pwd)
RAIZ=$(dirname "$AQUI")
PKG=$(mktemp -d)
trap 'rm -rf "$PKG"' EXIT

install -Dm755 "$BIN" "$PKG/usr/bin/noobs-linux"
strip "$PKG/usr/bin/noobs-linux" 2>/dev/null || true
install -Dm644 "$AQUI/noobs-linux.desktop" "$PKG/usr/share/applications/noobs-linux.desktop"
install -Dm644 "$RAIZ/assets/images/icon.png" "$PKG/usr/share/icons/hicolor/256x256/apps/noobs-linux.png"
install -Dm644 "$RAIZ/LICENSE" "$PKG/usr/share/doc/noobs-linux/copyright"

# A glibc mínima: a maior versão de símbolo que o binário pede.
GLIBC=$(objdump -T "$BIN" | grep -o 'GLIBC_[0-9.]*' | sed 's/GLIBC_//' | sort -uV | tail -1)
TAMANHO=$(du -sk "$PKG/usr" | cut -f1)
mkdir -p "$PKG/DEBIAN"
cat > "$PKG/DEBIAN/control" <<CTL
Package: noobs-linux
Version: $VERSAO
Section: video
Priority: optional
Architecture: amd64
Maintainer: jaruense <jaruense@users.noreply.github.com>
Installed-Size: $TAMANHO
Depends: libc6 (>= $GLIBC), libstdc++6 (>= 12), libgcc-s1, libfontconfig1, libfreetype6, libasound2 | libasound2t64, libudev1, libx11-6, libxcursor1, libxrandr2, libxi6, libxkbcommon0, libxkbcommon-x11-0, libgl1, libegl1, ffmpeg, pulseaudio-utils, xdg-utils
Recommends: gstreamer1.0-plugins-good, gstreamer1.0-plugins-bad, gstreamer1.0-libav, xdg-user-dirs, libglib2.0-bin
Homepage: https://github.com/jaruense/noobs-linux
Description: Gravador de tela (X11 + PulseAudio/PipeWire) com faixas de áudio separadas
 Grava todos os monitores num arquivo só, com cada microfone e saída na
 própria faixa (a faixa 1 é a mistura), pausa sem abrir outro arquivo,
 recupera a gravação se o app cair e tem biblioteca e player embutidos.
CTL
cat > "$PKG/DEBIAN/postinst" <<'PI'
#!/bin/sh
set -e
command -v update-desktop-database >/dev/null && update-desktop-database -q /usr/share/applications || true
command -v gtk-update-icon-cache >/dev/null && gtk-update-icon-cache -q /usr/share/icons/hicolor || true
PI
chmod 755 "$PKG/DEBIAN/postinst"
mkdir -p "$SAIDA"
dpkg-deb --root-owner-group --build "$PKG" "$SAIDA/noobs-linux_${VERSAO}_amd64.deb"
