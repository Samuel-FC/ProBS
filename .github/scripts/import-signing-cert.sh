#!/usr/bin/env bash
# Imports the self-signed code-signing certificate into a temporary keychain,
# so `cargo xtask dist` can sign with it (ADR-003, docs/RELEASING.md).
#
# In:  MACOS_SIGN_P12 (base64 of the .p12) and MACOS_SIGN_P12_PASSWORD.
# Out: PROBS_SIGN_IDENTITY (the certificate's SHA-1) and PROBS_SIGN_KEYCHAIN,
#      appended to $GITHUB_ENV. Delete the keychain afterwards with
#      `security delete-keychain "$PROBS_SIGN_KEYCHAIN"`.
#
# The keychain is not added to the user's search list: codesign gets it with
# --keychain. The certificate is self-signed, so `find-identity -v` would not
# list it as valid; codesign still signs with it, and the signature verifies.
set -euo pipefail

: "${MACOS_SIGN_P12:?MACOS_SIGN_P12 is not set}"
: "${MACOS_SIGN_P12_PASSWORD:?MACOS_SIGN_P12_PASSWORD is not set}"
: "${GITHUB_ENV:?GITHUB_ENV is not set}"

identity_name="ProBS Self-Signed Code Signing"
dir="${RUNNER_TEMP:-$(mktemp -d)}"
keychain="$dir/probs-signing.keychain-db"
p12="$dir/probs-sign.p12"
keychain_password="$(openssl rand -hex 24)"

printf '%s' "$MACOS_SIGN_P12" | base64 -d > "$p12"
trap 'rm -f "$p12"' EXIT

security create-keychain -p "$keychain_password" "$keychain"
security set-keychain-settings -lut 21600 "$keychain"
security unlock-keychain -p "$keychain_password" "$keychain"
security import "$p12" -k "$keychain" -P "$MACOS_SIGN_P12_PASSWORD" -T /usr/bin/codesign >/dev/null
# Lets codesign use the key without a UI prompt.
security set-key-partition-list -S apple-tool:,apple:,codesign: -s -k "$keychain_password" "$keychain" >/dev/null

identity="$(security find-identity -p codesigning "$keychain" |
  awk -v name="\"$identity_name\"" 'index($0, name) { print $2; exit }')"
if [ -z "$identity" ]; then
  echo "error: \"$identity_name\" is not in the imported certificate" >&2
  exit 1
fi

echo "PROBS_SIGN_IDENTITY=$identity" >> "$GITHUB_ENV"
echo "PROBS_SIGN_KEYCHAIN=$keychain" >> "$GITHUB_ENV"
echo "Imported \"$identity_name\" ($identity) into a temporary keychain."
