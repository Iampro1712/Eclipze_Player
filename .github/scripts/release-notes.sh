#!/usr/bin/env bash
# Prints the release notes for a version: its section of CHANGELOG.md (without the
# version heading or the link references), then where to download it.
# Usage: release-notes.sh 0.5.0-beta   (a leading "v" is fine). Exits 1 when CHANGELOG.md
# has no section for it, or the section is empty.
set -euo pipefail
version="${1#v}"
file="${CHANGELOG:-CHANGELOG.md}"

body=$(awk -v want="$version" '
  /^<!--/ { comment = 1 }
  comment { if (/-->/) comment = 0; next }
  /^## / {
    name = $0; sub(/^## *\[?v?/, "", name); sub(/[] ].*$/, "", name)
    on = (name == want); next
  }
  /^\[[^]]*\]: *https?:/ { next }
  on { print }
' "$file" | sed -e '/./,$!d' | sed -e ':a' -e '/^\n*$/{$d;N;ba' -e '}')

if [ -z "${body//[[:space:]]/}" ]; then
  echo "CHANGELOG.md has no notes for $version: add a \"## [$version] - $(date +%Y-%m-%d)\" section." >&2
  exit 1
fi

printf '%s\n\n' "$body"
cat <<EOF
### Descargas
- **Windows:** \`eclipze-setup-$version.exe\` (instalador) o \`eclipze-portable-$version.zip\` (portable). Para PCs con ARM, los archivos que terminan en \`-arm64\`.
- **macOS:** \`eclipze-setup-$version-macos-aarch64.dmg\` (Apple silicon) o \`-x86_64.dmg\` (Intel).
- **Linux:** \`.deb\`, \`.AppImage\`, \`.tar.gz\` o el paquete de Arch.

Windows puede mostrar el aviso de SmartScreen la primera vez porque el ejecutable aún no está firmado: pulsa "Más información" y "Ejecutar de todas formas".
EOF
