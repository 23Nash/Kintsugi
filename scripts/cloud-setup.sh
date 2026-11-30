#!/usr/bin/env bash
# Setup script for Claude Code cloud sessions (Ubuntu 24.04, runs as root).
# Paste into the cloud environment's setup script, or have it run this file.
# Installs what the done gate needs beyond the preinstalled Rust and Node.
set -euo pipefail

# Tauri system packages: same list as .github/workflows/ci.yml.
apt-get update
apt-get install -y libwebkit2gtk-4.1-dev \
  build-essential \
  curl \
  wget \
  file \
  libxdo-dev \
  libssl-dev \
  libayatana-appindicator3-dev \
  librsvg2-dev

# Commits carry the owner as sole author; CI rejects Claude as author.
git config --global user.name "23Nash"
git config --global user.email "119128898+23Nash@users.noreply.github.com"

# Node 24: package.json "engines" requires >=24; the image ships 20 to 22.
# From nodejs.org, which the Limited network level allows (deb.nodesource.com
# is not). .claude/hooks/cloud-path.sh puts it first on PATH. A failure here
# must not stop the session from starting, so it only warns.
if ! bash -euo pipefail <<'NODE24'
node_dir=/opt/node24
base=https://nodejs.org/dist/latest-v24.x
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
cd "$tmp"
curl -fsSL --retry 3 -o SHASUMS256.txt "$base/SHASUMS256.txt"
file=$(grep -oE 'node-v24[0-9.]+-linux-x64\.tar\.gz$' SHASUMS256.txt)
curl -fsSL --retry 3 -o "$file" "$base/$file"
grep -F "  $file" SHASUMS256.txt | sha256sum --check --strict
mkdir out
tar -xzf "$file" -C out --strip-components=1
rm -rf "$node_dir"
mv out "$node_dir"
# pnpm at the version pinned in package.json "packageManager".
PATH="$node_dir/bin:$PATH" corepack enable --install-directory "$node_dir/bin" pnpm
"$node_dir/bin/node" --version
NODE24
then
  echo "warning: Node 24 not installed, the session keeps the image's Node" >&2
fi
