# Security & privacy

- **Your Steam password is never stored**, and never needed to switch accounts.
- **Steam Guard secrets** are encrypted once you set a vault password (Argon2id, AES-256-GCM). Without
  one, anyone who can read the database file can read them. An authenticator on the computer
  you play on protects you less than a separate phone: malware there can take both your password
  and your codes.
- **The logs** hold the actions, their duration and, for an error, its code and its technical cause.
  Passwords, codes, tokens and account names are never written.
- **On the network**, the app only talks to:
  - Steam (`api.steampowered.com`, `steamcommunity.com`), only if you use Steam Guard: for its
    sign-ins, authenticators and confirmations, and every 15 minutes for the time its codes are
    computed from;
  - GitHub (`github.com`, `api.github.com` and its download servers, `*.githubusercontent.com`), for
    updates and their notes.
- The Steam Guard part relies on Steam's mobile API, which is not officially documented: it may change
  or stop working.

Found a vulnerability? See [SECURITY.md](../../SECURITY.md).
