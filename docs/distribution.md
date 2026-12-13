# Desktop distribution

The [tag workflow](releases.md) is the publication trigger. Creating a release
manually in the GitHub UI bypasses the project's draft and deployment sequence.
Keep the Cargo version, lockfile, release notes and tag in sync. A push to main
builds the packages for inspection. It never submits them to a store.

## Windows

From the repository root with Python 3.11+ and Inno Setup 6.7.4:

```powershell
cargo build --release --locked -p calculator
python scripts/package.py windows-x64
./scripts/build-installer.ps1 -Compiler 'C:\Program Files (x86)\Inno Setup 6\ISCC.exe'
$directory = python scripts/winget.py
winget validate --manifest $directory
```

CI downloads the compiler with a pinned SHA-256. Review the vendor signature
and update the hash when updating the compiler. Use the same compiler path
with `-TestUpgrade` on a clean Windows profile to exercise installation, upgrade
and removal. This installs a synthetic 0.0.0 package containing the current
binary, checks registration and shortcut creation, then upgrades to the real
package and checks its installed hash. It refuses to overwrite an existing
installation. CI repeats the test with /ALLUSERS on an elevated runner.
Keep the Inno AppId and WinGet identifier stable. Use /CURRENTUSER for personal
installs and /ALLUSERS for machine-wide installs.
The compiler is signed by its vendor. The application and setup are unsigned.

For the first [WinGet submission](https://learn.microsoft.com/windows/package-manager/package/):

1. Publish a new stable tag and download the **winget-manifests** artifact from
   that successful run. Use the exact published installer. A local rebuild
   can produce a different hash. Confirm the URL is publicly accessible and
   compare the manifest hash to the release checksum.
2. Fork [winget-pkgs](https://github.com/microsoft/winget-pkgs) under the
   repository owner. Place the extracted tree under `manifests/`, validate
   `manifests/a/AGuther/Calculator/VERSION` and submit a pull request.
3. After acceptance, configure a dedicated Actions secret `WINGET_TOKEN`
   with the [releaser's required public repository scope](https://github.com/vedantmgoyal9/winget-releaser)
   and the Actions variable `WINGET_ENABLED=true`. Restrict access to release
   tags and review the action and its transitive tools before enabling it.
4. Future tag runs submit a WinGet update PR only after the release is public.
   If submission fails, check for an existing PR before retrying the failed
   job. The GitHub release stays public. Catalog review and client upgrades
   are independent steps.

## Flatpak and Flathub

Build on a clean x86-64 Linux checkout with Rustup, Python 3.11+, Git, Flatpak,
flatpak-builder, appstream and desktop-file-utils. The build reads committed
sources from HEAD and needs several GiB for the SDK and vendored crates.

```sh
flatpak remote-add --user --if-not-exists flathub https://flathub.org/repo/flathub.flatpakrepo
bash scripts/build-flatpak.sh
flatpak install --user --bundle release/*.flatpak
flatpak run io.github.aguther.calculator
```

The archive contains the application and locked Cargo sources. The SDK builds
with frozen dependencies. Its Rust extension must support the workspace and
locked dependencies. CI checks the installed files and shared libraries, runs
the installed app under Xvfb, captures the store screenshot and removes the app.
Runtime access covers display, graphics, audio and Downloads for CSV export.
There is no network or general home access. Verify CSV export on desktops
with a customized Downloads location before submission.

For the [first Flathub submission](https://docs.flathub.org/docs/for-app-authors/submission/),
check the published screenshot, validate the public manifest from a clean
directory and run the Flathub linter. Submit the generated
`io.github.aguther.calculator.json` against the Flathub submission branch.
Keep the application ID aligned with the lowercase GitHub repository name.
The manifest references the published source archive by SHA-256. Submit the
manifest alone. Do not commit the bundle or vendored dependencies to Flathub.

The [external data checker](https://github.com/flathub-infra/flatpak-external-data-checker)
tracks stable GitHub release assets through `x-checker-data`. Confirm that
checks are enabled on the accepted Flathub repository. Review and merge
the resulting updates there. Changes to SDK versions, permissions or build
commands require corresponding manifest changes in that repository. Flathub
builds from source and publishes on its own schedule. A GitHub bundle alone
does not configure an update repository. See [desktop usage](desktop.md).
