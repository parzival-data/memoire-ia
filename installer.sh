#!/bin/sh
# Installe le programme « memoire » sous Linux ou Mac, sans rien compiler. La somme de contrôle est vérifiée avant.
set -eu
VERSION="${MEMOIRE_VERSION:-0.12.0}"
SOURCE="${MEMOIRE_SOURCE:-https://github.com/parzival-data/memoire-ia/releases/download/v$VERSION}"
DOSSIER="${MEMOIRE_DOSSIER:-$HOME/.local/bin}"

case "$(uname -s)-$(uname -m)" in
  Linux-x86_64) fichier=memoire-linux-x86_64.tar.gz ;;
  Darwin-arm64) fichier=memoire-mac-arm64.tar.gz ;;
  Darwin-x86_64) fichier=memoire-mac-x86_64.tar.gz ;;
  *) echo "Pas de programme prêt pour $(uname -s) $(uname -m). Avec Rust : cargo install --locked --git https://github.com/parzival-data/memoire-ia --tag v$VERSION" >&2; exit 1 ;;
esac

travail="$(mktemp -d)"
trap 'rm -rf "$travail"' EXIT
curl -fsSL "$SOURCE/$fichier" -o "$travail/$fichier"
curl -fsSL "$SOURCE/sommes.txt" -o "$travail/sommes.txt"
attendue="$(grep " $fichier\$" "$travail/sommes.txt" | cut -d' ' -f1)"
if command -v sha256sum >/dev/null; then recue="$(sha256sum "$travail/$fichier")"; else recue="$(shasum -a 256 "$travail/$fichier")"; fi
if [ -z "$attendue" ] || [ "$attendue" != "${recue%% *}" ]; then
  echo "La somme de contrôle de $fichier ne correspond pas : rien n'est installé." >&2
  exit 1
fi
mkdir -p "$DOSSIER"
tar xzf "$travail/$fichier" -C "$travail"
mv "$travail/memoire" "$DOSSIER/memoire"
echo "memoire $VERSION installé dans $DOSSIER"
case ":$PATH:" in
  *":$DOSSIER:"*) ;;
  *) echo "Ajoute ce dossier à ton PATH : export PATH=\"$DOSSIER:\$PATH\"" ;;
esac
