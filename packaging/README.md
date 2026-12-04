# Packaging

## Building the installer

```
powershell -File packaging\build-installer.ps1
```

The result is `packaging\output\iris-setup-<version>.exe`, around 16 MB. The script runs
the three steps below in order and passes the version from `Cargo.toml` to Inno Setup,
so it is written in one place.

## Releasing

Publishing is a push to `main`. `.github/workflows/release.yml` runs after every green
CI there: if the `Cargo.toml` version has no GitHub release yet, it takes the release
binary CI already built rather than compiling again, runs `build-installer.ps1`, tags
`vX.Y.Z` and publishes `iris-setup-X.Y.Z.exe` with that version's `CHANGELOG.md` section
as notes. The same version twice publishes nothing, and a pushed tag must match
`Cargo.toml`. Installed copies see the release within six hours and offer it in one
click, and the installer runs with `/SILENT /UPDATE`, which reopens Iris afterwards.

Before copying, the installer closes every `iris.exe` itself (`PrepareToInstall` in
`iris.iss`): after `/UPDATE` it gives Iris ten seconds to quit on its own (it finishes
sending first), then `taskkill /F /T`. The Restart Manager (`CloseApplications`) only
closes windows; the assistant's bridge (`iris mcp`), Iris in the tray and a second
launch left waiting kept the executable locked, and the silent update failed (7.19.1).

Each release also carries `latest.json` (version, installer, size, SHA-256) and
`latest.json.sig`. The workflow signs the manifest with `openssl pkeyutl -sign -rawin`
using the Ed25519 key in the `UPDATE_SIGNING_KEY` repository secret (the key in PEM).
Iris reads both from `releases/latest/download/`, with no API call. It checks the
signature against the public key compiled into `crates/iris-app/src/update.rs`, then
checks the download against the manifest. Without the secret the release fails rather
than publish an update nobody would accept.

The key's owner keeps a copy of the private key outside the repository, in a password
manager. Lost, it can be replaced: new pair, new secret, new public key in
`update.rs`. Copies installed before the change then refuse updates signed with the new
key, and have to be updated once by hand from the release page.

### The APK

CI's `android` job builds Iris for Android: `cargo ndk` makes `libiris_android.so` for
phones (arm64; with the emulator's x86_64 too, the library took 23 minutes in 6.4.1),
Gradle packages it (`android/`), and the job uploads
`iris-X.Y.Z.apk` as the artifact `iris-apk`. Release downloads it and attaches it to the
same release as the installer. The job runs with `continue-on-error`: when it fails,
CI stays green, Windows ships, and the release goes out without an APK (the log says
so). The APK is signed with the project's key when the `ANDROID_KEYSTORE_B64`,
`ANDROID_KEYSTORE_PASSWORD` and `ANDROID_KEY_ALIAS` secrets exist (see
`android/README.md`); without them, with the runner's throwaway debug key, so each
APK must replace the previous one by uninstalling it first. The secrets exist since
2026-10-29 (the keystore and its password are beside the update key, in
`..\iris-cles\`): the first APK signed with it is installed once after uninstalling,
every later one updates in place. When the APK is there,
`latest.json` names it with its size and SHA-256 (`apk`, `apk_size`, `apk_sha256`),
signed with the rest; Iris on Android checks the same manifest and, to update, opens
the APK's download, which Android installs.

**Only a new version builds the binary and the APK.** CI's first job, `version`,
looks for a release of the `Cargo.toml` version: when there is one, the jobs `binaire`
(the release build, 26 minutes in 6.4.1) and `android` are skipped, since Release
would publish nothing from them, and a push takes the time of the tests. The lints
still compile the whole workspace with its default features. `Run workflow` builds
both whatever the version.

The interface's generated code (`iris-ui-views` since 7.0.0, every screen) is the heaviest thing
CI compiles: since 6.8.0 it has sixteen codegen units and `opt-level = "s"` in release
(`Cargo.toml`; its debug build keeps the line tables the interface tests need); the
APK's job adds 10 GB of swap, the tests' job a 16 GB page file and no Rust line tables for
the generated interface, which it builds for size in sixteen parts (`cargo-ci.toml`;
`IRIS_UI_DEBUG_INFO=1` keeps Slint's debug info, which the interface tests need), and both build two crates at a time (`CARGO_BUILD_JOBS`). Without them, the test build ran out of memory and the Android
runner was killed.

The workflows use actions that run on Node 24 (`checkout@v7`, `setup-java@v6`,
`upload-artifact@v7`, `download-artifact@v8`, `setup-gradle@v6`), the Linux jobs a
pinned `ubuntu-24.04` rather than `ubuntu-latest`, which moves to Ubuntu 26 on its own
timetable, and the APK's job points `ANDROID_NDK_HOME` and `ANDROID_NDK_ROOT` at the
same, newest NDK.

Release follows `ci.yml` (Windows) only. There is no macOS workflow since 7.0: Iris
targets Windows and Android, and the `cfg(not(windows))` code Android uses is built by
CI's `android` job.

**A release whose commits change `release.yml`** could not be tagged by the workflow
(6.3.0 and 6.3.1; 6.5.0, which changed `ci.yml` only, was tagged as usual): GitHub
refused its token the tag (`HTTP 403: Resource not
accessible by integration`). Once CI is green on that commit, push the tag by hand
(`git tag vX.Y.Z <commit>` then `git push origin vX.Y.Z`): Release runs on the tag,
builds the installer and takes the APK from that commit's CI run.

The test jobs read `.github/cargo-ci.toml`: dependencies at opt-level 1 instead of 2,
and `rust-lld` as the Windows linker. The release binary does not, so what ships is
built as before. Every job's cache is saved even when it fails, from `main` only: a
red run used to save nothing, and the fix pushed after it compiled everything again.

CI itself (`.github/workflows/ci.yml`) skips pushes that only touch `docs/`, a README
or `CLAUDE.md`, so such a push publishes nothing either. It can be run by hand from the
Actions tab to measure it; Release ignores those runs.

```
cargo build --release
iscc /DAppVersion=x.y.z packaging\iris.iss
```

Until 7.0 a middle step compiled three bundled WebAssembly modules (VIP, Office hours,
Filer) for the installer to copy into the profile. They are part of Iris now, so the
installer carries the program alone, and the release needs no wasm target.

[Inno Setup 6](https://jrsoftware.org/isdl.php) provides `iscc`, or
`winget install JRSoftware.InnoSetup`. Where it lands depends on how it was installed —
`%LOCALAPPDATA%\Programs\Inno Setup 6\ISCC.exe` for a per-user install,
`C:\Program Files (x86)\Inno Setup 6\ISCC.exe` for a machine-wide one. Add it to `PATH`
or call it by its full path.

## Why there is an installer at all

Three things Windows grants through a Start Menu shortcut and the registry, and
withholds from a loose executable.

**Notifications.** A Windows toast is shown only for an identity the system knows —
an `AppUserModelID` — and the only way to declare one is a Start Menu shortcut
carrying it. Without the shortcut, `notify::show` returns false and nothing appears.
The common workaround is to borrow PowerShell's identifier so that *something* shows
up; a notification that lies about who sent it is worse than none, so Iris does not.

**`mailto:` links.** Registering means writing to `Software\Clients\Mail`,
`Software\RegisteredApplications` and a `Capabilities` key. Any two of the three
achieve nothing. The application does this itself — `iris register` — and the
installer merely calls it, because two copies of the same registry layout eventually
disagree and the one that matters is the one the code knows.

**Start at login.** One value under `Run`, passing `--tray`.

None of it needs administrator rights. `PrivilegesRequired=lowest`: everything goes
into the user's own profile, no elevation prompt appears, and no other account on the
machine is touched.

## What the uninstaller removes, and what it keeps

Removed: the program, the shortcuts, the registry entries, the cache under
`%LOCALAPPDATA%\Iris\Iris\cache`, which is entirely rebuildable.

Kept: everything under `%APPDATA%\Iris\Iris` that the installer did not put there — the
database, the settings and the vault, which the application writes and which survive a
reinstall. That is the user's mail, not the installer's. An uninstall that takes ten
years of correspondence with it is not forgiven.

The name is doubled on purpose. Iris locates its data through the `directories` crate,
which on Windows composes `%APPDATA%\<organisation>\<application>\data` — and both are
"Iris".

Installers before 7.0 also put three modules under `%APPDATA%\Iris\Iris\data\plugins`.
Iris 7.0 takes their settings over on its first start and removes that folder itself
(`Settings::migrate_plugins`); the new installer neither writes nor removes it.

## What it does not solve

**SmartScreen.** An unsigned installer downloaded from the web gets "Windows protected
your PC" until enough people have run it, or until it is signed with a code-signing
certificate. Nothing in the script changes that; only a certificate does.

**Portability.** Iris keeps its data in `%APPDATA%\Iris\Iris`, so a copy on a USB stick
still leaves traces on the machine. A portable mode that puts the database beside the
binary is separate, small, and not done.
