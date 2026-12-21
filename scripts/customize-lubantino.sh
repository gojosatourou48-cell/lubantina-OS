#!/usr/bin/env bash
set -euo pipefail

# Lubantino OS minimal customization script
# Changes ONLY: OS branding/name, wallpaper, gentle startup sound, requested apps, and Taria.
# Safe to run inside an Ubuntu/Lubuntu ISO chroot OR on an existing Ubuntu/Lubuntu install.

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"
WALLPAPER_SRC="$ROOT_DIR/assets/lubantino-wallpaper.jpg"
SOUND_SRC="$ROOT_DIR/assets/lubantino-startup.wav"
TARIA_DIR="$ROOT_DIR/taria"

if [[ $EUID -ne 0 ]]; then
  echo "Please run as root: sudo bash $0"
  exit 1
fi

echo "[1/6] Updating OS name to Lubantino OS (branding files only)..."
if [[ -f /etc/os-release ]]; then
  cp -n /etc/os-release /etc/os-release.ubuntu.bak || true
  sed -i 's/^NAME=.*/NAME="Lubantino OS"/' /etc/os-release
  sed -i 's/^PRETTY_NAME=.*/PRETTY_NAME="Lubantino OS (based on Ubuntu)"/' /etc/os-release
  if grep -q '^HOME_URL=' /etc/os-release; then
    sed -i 's/^HOME_URL=.*/HOME_URL="https:\/\/lubantino.local"/' /etc/os-release
  fi
fi

cat > /etc/lsb-release << 'LSB_EOF'
DISTRIB_ID=Lubantino
DISTRIB_RELEASE=1.0
DISTRIB_CODENAME=lubantino
DISTRIB_DESCRIPTION="Lubantino OS (based on Ubuntu)"
LSB_EOF

echo "Lubantino OS \n \l" > /etc/issue
echo "Lubantino OS" > /etc/issue.net

if [[ -f /etc/default/grub ]]; then
  cp -n /etc/default/grub /etc/default/grub.ubuntu.bak || true
  if grep -q '^GRUB_DISTRIBUTOR=' /etc/default/grub; then
    sed -i 's/^GRUB_DISTRIBUTOR=.*/GRUB_DISTRIBUTOR="Lubantino OS"/' /etc/default/grub
  else
    echo 'GRUB_DISTRIBUTOR="Lubantino OS"' >> /etc/default/grub
  fi
  command -v update-grub >/dev/null 2>&1 && update-grub || true
fi

echo "[2/6] Installing Lubantino OS wallpaper..."
mkdir -p /usr/share/backgrounds
cp "$WALLPAPER_SRC" /usr/share/backgrounds/lubantino-wallpaper.jpg
chmod 644 /usr/share/backgrounds/lubantino-wallpaper.jpg

if [[ -d /usr/share/glib-2.0/schemas ]]; then
  cat > /usr/share/glib-2.0/schemas/99_lubantino-wallpaper.gschema.override << 'SCHEMA_EOF'
[org.gnome.desktop.background]
picture-uri='file:///usr/share/backgrounds/lubantino-wallpaper.jpg'
picture-uri-dark='file:///usr/share/backgrounds/lubantino-wallpaper.jpg'
picture-options='zoom'

[org.gnome.desktop.screensaver]
picture-uri='file:///usr/share/backgrounds/lubantino-wallpaper.jpg'
SCHEMA_EOF
  command -v glib-compile-schemas >/dev/null 2>&1 && glib-compile-schemas /usr/share/glib-2.0/schemas || true
fi

if [[ -d /etc/xdg/pcmanfm-qt ]]; then
  mkdir -p /etc/xdg/pcmanfm-qt/lxqt
  cat > /etc/xdg/pcmanfm-qt/lxqt/settings.conf << 'LXQT_EOF'
[Desktop]
Wallpaper=/usr/share/backgrounds/lubantino-wallpaper.jpg
WallpaperMode=zoom
LXQT_EOF
fi

echo "[3/6] Installing gentle startup sound..."
mkdir -p /usr/share/sounds/lubantino
cp "$SOUND_SRC" /usr/share/sounds/lubantino/startup.wav
chmod 644 /usr/share/sounds/lubantino/startup.wav

cat > /usr/local/bin/lubantino-play-startup << 'PLAY_EOF'
#!/usr/bin/env bash
SOUND="/usr/share/sounds/lubantino/startup.wav"
if [[ -f "$SOUND" ]]; then
  sleep 1
  if command -v pw-play >/dev/null 2>&1; then
    pw-play --volume=0.45 "$SOUND" >/dev/null 2>&1 &
  elif command -v paplay >/dev/null 2>&1; then
    paplay --volume=32000 "$SOUND" >/dev/null 2>&1 &
  elif command -v aplay >/dev/null 2>&1; then
    aplay -q "$SOUND" >/dev/null 2>&1 &
  fi
fi
PLAY_EOF
chmod +x /usr/local/bin/lubantino-play-startup

mkdir -p /etc/xdg/autostart
cat > /etc/xdg/autostart/lubantino-startup-sound.desktop << 'AUTO_EOF'
[Desktop Entry]
Type=Application
Name=Lubantino Startup Sound
Comment=Plays a gentle startup chime when logging into Lubantino OS
Exec=/usr/local/bin/lubantino-play-startup
Terminal=false
NoDisplay=true
X-GNOME-Autostart-enabled=true
AUTO_EOF

echo "[4/6] Installing requested apps (Wine, VLC, Flameshot, OBS Studio, VS Code)..."
export DEBIAN_FRONTEND=noninteractive
apt-get update -y
apt-get install -y --no-install-recommends \
  ca-certificates curl gpg apt-transport-https \
  wine winetricks vlc flameshot obs-studio

if [[ ! -f /etc/apt/sources.list.d/vscode.list ]]; then
  curl -fsSL https://packages.microsoft.com/keys/microsoft.asc | gpg --dearmor -o /usr/share/keyrings/packages.microsoft.gpg
  echo "deb [arch=amd64,arm64,armhf signed-by=/usr/share/keyrings/packages.microsoft.gpg] https://packages.microsoft.com/repos/code stable main" \
    > /etc/apt/sources.list.d/vscode.list
  apt-get update -y
fi
apt-get install -y code

# Optional note for Microsoft Visual Studio (Windows-only IDE):
# Uncomment below if you want Linux .NET SDK alongside VS Code:
# apt-get install -y dotnet-sdk-8.0

echo "[5/6] Installing Taria project files into /opt/taria..."
mkdir -p /opt/taria
if [[ -d "$TARIA_DIR" ]]; then
  cp -r "$TARIA_DIR"/* /opt/taria/
fi

cat > /usr/local/bin/taria-info << 'TARIA_EOF'
#!/usr/bin/env bash
echo "Taria project installed at: /opt/taria"
ls -la /opt/taria
echo ""
echo "Source catalog: /opt/taria/Taria-source-code-source/catalog/packages.json"
echo "Rust source:    /opt/taria/Taria-src/taria_source.rs"
TARIA_EOF
chmod +x /usr/local/bin/taria-info

echo "[6/6] Done! Lubantino OS branding, wallpaper, startup sound, apps, and Taria are installed."
