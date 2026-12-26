# How it works

Switching writes the chosen account where Steam reads it when it starts:

- `AutoLoginUser`, in the registry on Windows and in `registry.vdf` on Linux and macOS;
- the flag of the current account in `config/loginusers.vdf`: `AutoLogin`, and the pair older Steam
  clients read instead, `MostRecent` and `AllowAutoLogin`. All three are always written together, and
  every other key of the file stays as it was.

Steam keeps `loginusers.vdf` in memory and rewrites it when it quits, so the app closes Steam first,
writes, then starts it again. It reports success once Steam's own process is back. A Steam that
installs an update first is not a failure: it signs in to the chosen account when it is done.

Steam closes only after the game that has just ended is saved to Steam Cloud, which can take minutes.
The app waits for it, up to ten minutes, and never ends Steam by force unless you ask for it.

An account name the app does not know is refused, never written. Switching never needs a password:
Steam signs in by itself, as it does at any start.

Steam Guard codes are computed from the secret in the vault, without the network. The app measures the
difference between this computer's clock and Steam's every 15 minutes and corrects for it, once the
vault holds an authenticator.
