# Calculator Desktop

## Windows installation

Run `calculator-VERSION-windows-x64-setup.exe` and choose the current user (no admin rights)
or all users (requires administrator approval). Use the same scope for updates.
The installer offers English and German. The Start menu entry and optional
desktop shortcut are both named **Calculator**.
Windows Settings lists **Calculator VERSION** under Installed apps.
Close Calculator and run the next setup to upgrade in place. Uninstall through
Installed apps. Your calculation and preferences remain in your profile.
The portable ZIP can still be extracted and run independently.

After admission to the WinGet catalog, use:

```powershell
winget install --id AGuther.Calculator -e --scope user
# Alternatively, for everyone on this computer
winget install --id AGuther.Calculator -e --scope machine
winget upgrade --id AGuther.Calculator -e
winget uninstall --id AGuther.Calculator -e
```

## Linux installation

Install the downloaded bundle with Flatpak and the Flathub runtime available:

```sh
flatpak install --user ./calculator-VERSION-linux-x64.flatpak
flatpak run io.github.aguther.calculator
flatpak uninstall --user io.github.aguther.calculator
```

Install each new standalone bundle manually. For managed updates after Flathub
accepts the app, use `flatpak install --user flathub io.github.aguther.calculator`
and `flatpak update --user io.github.aguther.calculator`. Use one source at a time.
The sandbox has separate app data under `~/.var/app/io.github.aguther.calculator`.
Uninstalling normally preserves it. Only add `--delete-data` to discard it.
CSV export uses the Downloads folder when available.

## Portable builds

Extract the archive and run `calculator.exe` on Windows or `./calculator` on Linux.

Windows: x64, Windows 10/11, and a compatible wgpu adapter (e.g. DirectX 12). No Rust,
WebView or Visual C++ runtime installation is required. The Windows build links
the C runtime statically; packaging checks actual DLL imports and rejects separate
VC runtime dependencies.

Linux: x64, glibc >=2.35 (Ubuntu 22.04 or newer), Vulkan or EGL/OpenGL, X11 or Wayland,
libxkbcommon and ALSA. Example Ubuntu runtime packages: `libegl1`, `libgl1`, `libxkbcommon0`,
`libxkbcommon-x11-0`, `libasound2`, and `libx11-6`, `libxi6`, `libxcursor1`,
`libxrandr2` or `libwayland-client0`. A graphical session and working graphics
driver are required.

The program is unsigned; Windows may show a SmartScreen warning. Themes and
calculations are saved locally in eframe's per-user data directory under the
application identifier `Calculator`. There is no synchronization. The interface
supports German and English, initially following the system locale. A manual
language selection in Settings is saved with the other preferences.
Escape clears everything, Delete clears the input, Backspace removes the last
character, and Enter calculates.

Both desktop builds use eframe's wgpu renderer. CI opens a window and renders
three frames on Windows (DX12) and Linux (Xvfb/Mesa). On systems without
hardware acceleration, startup depends on a compatible software adapter
such as Windows WARP or Mesa llvmpipe.

The Windows executable embeds the application icon for Explorer and shortcuts;
the native window uses the same artwork from the 512 px PNG. See
[icon maintenance](../assets/icons/README.md#windows-application-icon) when changing
that artwork.
