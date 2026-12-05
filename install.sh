#!/usr/bin/env bash
set -euo pipefail

# Build and install Daleph Arch packages (`daleph` group, `daleph-bar`, `daleph-launcher`, `daleph-greeter`).
#
# Usage:
#   ./install.sh              # Build and install the full daleph package group
#   ./install.sh bar          # Build and install only daleph-bar
#   ./install.sh launcher     # Build and install only daleph-launcher
#   ./install.sh greeter      # Build and install only daleph-greeter
#   ./install.sh -y           # Pass --noconfirm to makepkg/pacman
#   ./install.sh -r           # Restart daleph-bar / daleph-launcher after installing

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

TARGET="all"
NOCONFIRM=0
RESTART_DAEMONS=0

for arg in "$@"; do
  case "$arg" in
    all|both|daleph) TARGET="all" ;;
    bar|daleph-bar) TARGET="daleph-bar" ;;
    launcher|daleph-launcher) TARGET="daleph-launcher" ;;
    greeter|daleph-greeter) TARGET="daleph-greeter" ;;
    -y|--yes|--noconfirm) NOCONFIRM=1 ;;
    -r|--restart) RESTART_DAEMONS=1 ;;
    -h|--help)
      sed -n '3,12p' "$0" | sed 's/^# \{0,1\}//'
      exit 0
      ;;
    *)
      echo "Unknown option: $arg (use --help for usage)" >&2
      exit 1
      ;;
  esac
done

case "$TARGET" in
  all) PKG_DIR="$ROOT_DIR/packaging/daleph" ;;
  daleph-bar) PKG_DIR="$ROOT_DIR/packaging/daleph-bar" ;;
  daleph-launcher) PKG_DIR="$ROOT_DIR/packaging/daleph-launcher" ;;
  daleph-greeter) PKG_DIR="$ROOT_DIR/packaging/daleph-greeter" ;;
esac

rm -f "$PKG_DIR"/*.pkg.tar.*

echo "==> Building package in ${PKG_DIR#$ROOT_DIR/}..."
MAKEPKG_ARGS=(-sfi)
if [[ "$NOCONFIRM" -eq 1 ]]; then
  MAKEPKG_ARGS+=(--noconfirm)
fi

(
  cd "$PKG_DIR"
  makepkg "${MAKEPKG_ARGS[@]}"
)

if [[ "$RESTART_DAEMONS" -eq 1 ]]; then
  if [[ "$TARGET" == "all" || "$TARGET" == "daleph-bar" ]]; then
    echo "==> Restarting daleph-bar..."
    pkill -x daleph-bar 2>/dev/null || true
    sleep 0.2
    nohup daleph-bar >/dev/null 2>&1 &
    disown
  fi
  if [[ "$TARGET" == "all" || "$TARGET" == "daleph-launcher" ]]; then
    echo "==> Restarting daleph-launcher daemon..."
    daleph-launcher --quit 2>/dev/null || pkill -x daleph-launcher 2>/dev/null || true
    sleep 0.1
    nohup daleph-launcher --daemon >/dev/null 2>&1 &
    disown
  fi
fi

echo "==> Done! Installed target: ${TARGET}"
