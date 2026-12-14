#!/usr/bin/env bash
set -euo pipefail

version="${1:?Uso: firmar.sh vX.Y.Z}"
key="${OFFICEGO_FIRMA:-$HOME/.officego/firma-officego.pem}"
here="$(cd "$(dirname "$0")" && pwd)"
repo="MariaDSalazar/officego"
installer="OfficeGo-setup.exe"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

[ -f "$key" ] || { echo "No está la clave privada en $key" >&2; exit 1; }
openssl pkey -in "$key" -pubout -outform DER | tail -c 32 > "$work/public"
cmp -s "$work/public" "$here/firma-officego.pub" || { echo "Esa clave no es la de OfficeGo" >&2; exit 1; }

gh release download "$version" --repo "$repo" --pattern "$installer" --dir "$work"
openssl dgst -sha256 -binary "$work/$installer" > "$work/digest"
openssl pkeyutl -sign -inkey "$key" -rawin -in "$work/digest" -out "$work/$installer.sig"
openssl pkeyutl -verify -inkey "$key" -rawin -in "$work/digest" -sigfile "$work/$installer.sig" > /dev/null
gh release upload "$version" "$work/$installer.sig" --repo "$repo" --clobber
echo "Firmado $installer de $version"
