# Install

Download and install Steam Account Switcher on Windows, macOS and Linux, update it, and find where it keeps its data.

## Download

Download the file for your system from the
[latest release](https://github.com/SunkwiBOT/steam-account-switcher/releases/latest).

| System                                          | Package                                                                                                                                                                                                                                                                                                                                                                                                                               |
| ----------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **Windows** · x64                               | [Installer](https://github.com/SunkwiBOT/steam-account-switcher/releases/latest/download/steam-account-switcher_windows_x64-setup.exe) or [portable executable](https://github.com/SunkwiBOT/steam-account-switcher/releases/latest/download/steam-account-switcher_windows_x64_portable.exe)                                                                                                                                         |
| **macOS** 13 or later · Intel and Apple Silicon | [Disk image](https://github.com/SunkwiBOT/steam-account-switcher/releases/latest/download/steam-account-switcher_macos_universal.dmg) (`.dmg`)                                                                                                                                                                                                                                                                                        |
| **Linux** · x86-64                              | [`.AppImage`](https://github.com/SunkwiBOT/steam-account-switcher/releases/latest/download/steam-account-switcher_linux_x64.AppImage), [`.deb`](https://github.com/SunkwiBOT/steam-account-switcher/releases/latest/download/steam-account-switcher_linux_x64.deb) (Debian, Ubuntu) or [`.rpm`](https://github.com/SunkwiBOT/steam-account-switcher/releases/latest/download/steam-account-switcher_linux_x64.rpm) (Fedora, openSUSE) |

On Linux, you can also install from a terminal.

Debian, Ubuntu:

```bash
curl -LO https://github.com/SunkwiBOT/steam-account-switcher/releases/latest/download/steam-account-switcher_linux_x64.deb
sudo apt install ./steam-account-switcher_linux_x64.deb
```

Fedora, openSUSE:

```bash
curl -LO https://github.com/SunkwiBOT/steam-account-switcher/releases/latest/download/steam-account-switcher_linux_x64.rpm
sudo dnf install ./steam-account-switcher_linux_x64.rpm
# openSUSE: sudo zypper install ./steam-account-switcher_linux_x64.rpm
```

AppImage, on any distribution:

```bash
curl -LO https://github.com/SunkwiBOT/steam-account-switcher/releases/latest/download/steam-account-switcher_linux_x64.AppImage
chmod +x steam-account-switcher_linux_x64.AppImage
./steam-account-switcher_linux_x64.AppImage
```

The same commands update an existing install: the file names do not change.

On Windows, a new version may show **Windows protected your PC**, because the app has no paid publisher
certificate. Click **More info**, then **Run anyway**.

The macOS build is not notarized. The first time, open the app: macOS blocks it. Then go to
**System Settings › Privacy & Security** and click **Open Anyway**.

In doubt about a file? [Check that it is genuine](genuine-download.md) first.

## Update

The app checks for a new version on its own, as often as you choose in **Settings › Updates**. It downloads and
installs one only when you ask, and lists what changed in every version since yours, newest first.
Updates are signed, and the portable executable updates itself in place like the installer.

## Your data

Everything is in one configuration folder:

- Linux: `~/.config/steam-account-switcher`
- Windows: `%APPDATA%\steam-account-switcher`
- macOS: `~/Library/Application Support/steam-account-switcher`

One SQLite database holds the settings, folders, notes, ranks, playtime and the Steam Guard vault; the
logs are next to it. Quit the app before copying the folder. To carry the authenticators to another
computer, use a [`.steamguard` backup](steam-guard.md#backups) instead.

## Uninstall

Uninstalling keeps your data, so that installing again finds it. Before deleting it, export the
authenticators or remove them from Steam:
afterwards only a recovery code, or Steam Support, can free an account.

- **Windows**: uninstall from **Settings › Apps**. Tick the box that deletes the application data to
  delete everything: the folder above, with the database and the logs, and the browser data in
  `%LOCALAPPDATA%\local-account-switcher`. An update never deletes anything. The portable
  executable has no uninstaller: delete the file, then those two folders.
- **macOS**: move the app to the Trash. The folder above stays: delete it by hand.
- **Linux**: remove the package, or delete the `.AppImage`. The folder above stays: delete it by hand.

On macOS and Linux, and for the portable executable, turn off **Start with my computer** first.
