# Is my download genuine?

Fake copies of Steam Desktop Authenticator, another app of this kind, have been used to steal accounts.

Steam Account Switcher only comes from the
[releases of this project](https://github.com/SunkwiBOT/steam-account-switcher/releases) on
GitHub, also for the app's own updates.

There is no website, no store page and no other address. A file someone sends you, or a link in a
video or a chat, is not ours, whatever its name.

## Check a file

Every release since 2.5.0 can be checked. The app already refuses an update that is not signed
by this project.

**Where it comes from.** With the [GitHub CLI](https://cli.github.com), signed in to any account
(`gh auth login`), in the folder of the file:

```bash
gh attestation verify steam-account-switcher_linux_x64.AppImage --repo SunkwiBOT/steam-account-switcher
```

`Verification succeeded` means that this project's release workflow made exactly this file, on GitHub's
machines. If it finds no attestation, or refuses the one it finds, the file is not ours: delete it.

**Whether it arrived whole.** Download `SHA256SUMS` from the same release, next to the file, then:

```bash
sha256sum --check --ignore-missing SHA256SUMS
```

On macOS, write `shasum -a 256` instead of `sha256sum`. On Windows, run
`Get-FileHash steam-account-switcher_windows_x64-setup.exe` in PowerShell and compare the result with the
line of `SHA256SUMS`: capital or small letters make no difference. This only finds a damaged download:
whoever offers a fake file can offer a fake list with it.
