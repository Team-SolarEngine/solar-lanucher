#!/bin/bash

set -euo pipefail

flatpak_path=$(which flatpak)
rm -rf ~/.local/share/applications/solarlauncher-handler.desktop

echo "[Desktop Entry]
Type=Application
Name=Solar Launcher
Terminal=false
NoDisplay=true
MimeType=x-scheme-handler/solar-launch
Exec=$flatpak_path run net.solarengine.solarlauncher %u" >> ~/.local/share/applications/solarlauncher-handler.desktop

echo "Flatpak deeplink should work now."
echo "Testing in 2 seconds. CTRL + C to stop."
sleep 2

xdg-open "solar-launch://gb-mods/756858"