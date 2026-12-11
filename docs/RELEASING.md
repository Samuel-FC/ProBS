# ProBS — Branches, CI/CD, Releases & Updates

> Status: **designed**. The workflows and `xtask` are built in milestone M0. Update this doc when they are implemented.

## Branches

| Branch | Purpose | What CI does on push |
|---|---|---|
| `dev` | Day-to-day work and local testing | `ci.yml`: fmt, clippy, tests (Linux + macOS), debug build |
| `test` | Integration and testing features on real machines | `ci.yml`, then `release-rc.yml`: build, sign, publish a **pre-release** `vX.Y.Z-rc.N` |
| `main` | Production releases only | `ci.yml`, then `release.yml`: build, sign, publish the **release** `vX.Y.Z` (marked latest), then sync back |

**Rules:**
- Work happens on `dev`, or on short-lived `feat/*` and `fix/*` branches that merge into `dev`.
- `dev` → `test` and `test` → `main` happen **only through pull requests**. `pr-guard.yml` fails PRs into `test` whose head is not `dev`, and PRs into `main` whose head is not `test`.
- GitHub ruleset **`protect-main-and-test`** (id `29332407`) applies to `main` and `test`. It requires a PR (0 approvals, merge commits only) and blocks force-push and deletion. There are no bypass actors.
  - **Required status checks** are added in M0-09, once `ci.yml` exists.
  - **Back-merge after a release** (M0-11): a workflow cannot push straight to the protected `test`. Either open an automatic `main → test` PR, or give the GitHub Actions app a bypass in the ruleset. The automatic PR is the safer choice.
- Never commit straight to `test` or `main`. The only exception was the one-time bootstrap commit.
- `main` stays the GitHub default branch, so visitors see the README of the released version.

## Commit convention → versioning

Commits use [Conventional Commits](https://www.conventionalcommits.org/):
- `feat:` bumps the minor version.
- `fix:`, `perf:` and `refactor:` bump the patch version.
- `feat!:` or a `BREAKING CHANGE:` footer bumps the major version. Before 1.0 it bumps the minor version instead.
- `docs:`, `chore:`, `ci:` and `test:` cause no bump on their own.

**Version calculation** (in both release workflows):
1. Last stable tag: `git tag --list 'v*' --sort=-v:refname | grep -v -- '-rc' | head -1`, or `v0.0.0` if there is none.
2. `git cliff --bumped-version` gives the next `X.Y.Z` from the commits since that tag.
3. **RC:** find the highest existing `vX.Y.Z-rc.N` and use N+1 (starting at 1). Tag the `test` HEAD as `vX.Y.Z-rc.N`.
4. **Release:** tag the `main` HEAD as `vX.Y.Z`. This is the same X.Y.Z the rcs carried.

The version is **injected at build time**. `cargo xtask dist --version X.Y.Z[-rc.N]` sets:
- the Cargo package version, temporarily in the CI checkout,
- the Info.plist values `CFBundleShortVersionString = X.Y.Z` and `CFBundleVersion = <run number>`,
- the env var `PROBS_VERSION`, compiled into the app.

Nothing is committed for a version bump.

**Back-merge:** after a successful release, `release.yml` merges `main` into `test` and `dev` (bot commit, `chore: sync main`). Tags stay reachable and the branches don't drift. If the merge conflicts, it opens a PR instead.

**Changelog:** `git cliff --latest`, or the rc range, becomes the release notes. `cliff.toml` lives in the repo root.

## Build artefacts (per release)

| File | Use |
|---|---|
| `ProBS-<v>-macos-arm64.dmg` | First install (drag to Applications) |
| `ProBS-<v>-macos-arm64.zip` | In-app updater payload (zipped `ProBS.app`, made with `ditto -c -k --keepParent`) |
| `ProBS-<v>-macos-arm64.zip.minisig` | minisign signature of the zip |
| `SHA256SUMS.txt` | Checksums |

## Signing (no Apple Developer account; see ADR-003)

**One-time setup** (done by Samuel or Claude in M0):
```bash
# 1. Create a self-signed code-signing certificate (10 years)
openssl req -x509 -newkey rsa:4096 -sha256 -days 3650 -nodes \
  -keyout probs-sign.key -out probs-sign.crt \
  -subj "/CN=ProBS Self-Signed Code Signing" \
  -addext "keyUsage=critical,digitalSignature" \
  -addext "extendedKeyUsage=critical,codeSigning"
openssl pkcs12 -export -legacy -inkey probs-sign.key -in probs-sign.crt \
  -name "ProBS Self-Signed Code Signing" -out probs-sign.p12 -passout pass:<PASSWORD>
# 2. Store in GitHub secrets
gh secret set MACOS_SIGN_P12 < <(base64 -i probs-sign.p12)
gh secret set MACOS_SIGN_P12_PASSWORD --body '<PASSWORD>'
# 3. minisign key pair for update signatures
minisign -G -p packaging/update-signing.pub -s probs-update.key   # public key IS committed
gh secret set UPDATE_SIGNING_KEY < probs-update.key
gh secret set UPDATE_SIGNING_KEY_PASSWORD --body '<PASSWORD>'
# 4. Back up probs-sign.p12 + probs-update.key in a password manager, then delete local copies.
```

**In CI:**
1. Create a temporary keychain and import the p12.
2. Run `codesign --force --deep --timestamp=none --sign "ProBS Self-Signed Code Signing" ProBS.app`.
3. Verify with `codesign --verify --deep --strict`.

The hardened runtime is not used: it is only required for notarization, and it would complicate loading the DeckLink and NDI libraries.

**Upgrading later to Developer ID:** set `MACOS_DEVELOPER_ID`, `APPLE_ID`, `APPLE_TEAM_ID` and `APPLE_APP_PASSWORD` in secrets. `xtask` then switches to `--options runtime` plus notarization with `xcrun notarytool` and stapling.

## First install (end users)

1. Download the `.dmg` from GitHub Releases and drag **ProBS** to **Applications**.
2. Open ProBS. macOS says it "cannot verify" the developer. Click **Done**.
3. Open **System Settings → Privacy & Security**, scroll down, and click **Open Anyway** next to ProBS. Confirm.
4. Alternative (Terminal): `xattr -dr com.apple.quarantine /Applications/ProBS.app`

Later updates installed from inside ProBS don't need these steps.

## In-app updater (`probs-updater`, ADR-004)

- **Channel setting:** *Stable* (non-prerelease releases only) or *Release Candidate* (all releases, including `-rc.N`). The default is Stable. Builds made from `test` default to RC.
- **When it checks:** about 30 s after launch (skipped if outputs are engaged), and through **ProBS → Check for Updates…**.
- **API call:** `GET https://api.github.com/repos/Samuel-FC/ProBS/releases?per_page=30`. It is unauthenticated and well inside the limit of 60 requests per hour.
- **Dialog:** current and new version, the release notes (rendered markdown), and the buttons **Install & Restart**, **Install on Quit**, **Later** and **Skip This Version**.
- **Live guard:** while any physical output is engaged, Install & Restart is disabled with the hint "Disengage outputs first". *Install on Quit* stays available.
- **Install steps:**
  1. Download the zip and its `.minisig` to `~/Library/Caches/ProBS/updates/`.
  2. Verify the signature with the embedded public key (`packaging/update-signing.pub`). If it fails, abort.
  3. Unzip with `ditto -x -k`. Check that the bundle id is `io.github.samuel-fc.probs` and that the version is higher than the running one.
  4. Atomically swap: move the running `ProBS.app` aside to `ProBS.app.old`, move the new one into place, and remove the old one after relaunch.
  5. If the folder is not writable, ask for admin rights through an AppleScript `do shell script … with administrator privileges`.
  6. Relaunch with `open -n` after the current process quits.
- The app downloads with `reqwest`, so no quarantine attribute is set and the updated app launches without Gatekeeper prompts. **Verify this in the M0 exit test.**

## Workflows (to implement in M0)

| File | Trigger | Jobs |
|---|---|---|
| `ci.yml` | push to any branch, PRs | `linux`: fmt, clippy, tests for core/lyrics/bible/api · `macos` (`macos-26`, else `macos-latest`): clippy and tests for the whole workspace, `cargo xtask bundle` smoke test |
| `pr-guard.yml` | `pull_request` into `test` or `main` | fail unless `test` ← `dev` or `main` ← `test` |
| `release-rc.yml` | push to `test` | compute version → tag `vX.Y.Z-rc.N` → `cargo xtask dist` → sign → GitHub **pre-release** with assets and notes |
| `release.yml` | push to `main` | compute version → tag `vX.Y.Z` → dist → sign → GitHub release (latest) → back-merge into `test` and `dev` |

Caching uses `Swatinem/rust-cache`. Tools: `git-cliff`, `minisign` (`brew install minisign` on the runner, or `cargo install`).

## Secrets checklist

| Secret | Purpose |
|---|---|
| `MACOS_SIGN_P12` | base64 of the self-signed code-signing p12 |
| `MACOS_SIGN_P12_PASSWORD` | p12 password |
| `UPDATE_SIGNING_KEY` | minisign secret key (text) |
| `UPDATE_SIGNING_KEY_PASSWORD` | minisign key password |
| *(later)* `MACOS_DEVELOPER_ID`, `APPLE_ID`, `APPLE_TEAM_ID`, `APPLE_APP_PASSWORD` | notarization |
