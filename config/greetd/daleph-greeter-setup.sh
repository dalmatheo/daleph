#!/usr/bin/env bash
set -euo pipefail

# Install Daleph greeter configs into `/etc/daleph` and configure `greetd`.
# Usage: sudo ./config/greetd/daleph-greeter-setup.sh [optional_background_path]

if [[ "${EUID}" -ne 0 ]]; then
  echo "Please run as root: sudo $0 [background_image_or_dir]" >&2
  exit 1
fi

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/../.." && pwd)"
USER_HOME="${SUDO_USER:+$(getent passwd "${SUDO_USER}" | cut -d: -f6)}"
USER_THEME="${USER_HOME:-/root}/.config/daleph/theme.json"
BG_SRC="${1:-}"

install -d -m 755 /etc/daleph /etc/daleph/backgrounds /etc/greetd
install -d -m 755 -o greeter -g greeter /var/cache/daleph-greeter

if [[ -f "${USER_THEME}" ]]; then
  install -Dm644 "${USER_THEME}" /etc/daleph/theme.json
elif [[ ! -f /etc/daleph/theme.json ]]; then
  install -Dm644 "${REPO_ROOT}/config/theme.json" /etc/daleph/theme.json
fi

if [[ ! -f /etc/daleph/greeter.jsonc ]]; then
  install -Dm644 "${REPO_ROOT}/config/greeter.jsonc" /etc/daleph/greeter.jsonc
fi

if [[ -n "${BG_SRC}" ]]; then
  if [[ -d "${BG_SRC}" ]]; then
    cp -L -f "${BG_SRC}"/* /etc/daleph/backgrounds/ 2>/dev/null || true
    chmod 644 /etc/daleph/backgrounds/* 2>/dev/null || true
  elif [[ -f "${BG_SRC}" ]]; then
    EXT="${BG_SRC##*.}"
    rm -f /etc/daleph/background /etc/daleph/background.*
    install -Dm644 "${BG_SRC}" "/etc/daleph/background.${EXT}"
  fi
fi

install -Dm644 "${SCRIPT_DIR}/hyprland-greeter.lua" /etc/daleph/hyprland-greeter.lua
install -Dm644 "${SCRIPT_DIR}/hyprland-greeter.conf" /etc/daleph/hyprland-greeter.conf

if [[ -f /etc/greetd/config.toml ]]; then
  cp -a /etc/greetd/config.toml /etc/greetd/config.toml.pre-daleph.bak
fi
install -Dm644 "${SCRIPT_DIR}/config.toml" /etc/greetd/config.toml

systemctl enable greetd.service
echo "Done! Test preview in session with: daleph-greeter --preview"
echo "Or switch display manager on next boot / via: sudo systemctl restart greetd.service"
