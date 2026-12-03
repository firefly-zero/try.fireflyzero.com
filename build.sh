#!/bin/bash
# This script is used by netlify and cloudflare pages
set -e
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
. "$HOME/.cargo/env"
sh -c "$(curl --location https://taskfile.dev/install.sh)" -- -d
export PATH="$PATH:~/.local/bin"
./bin/task make-vfs
./bin/task build
