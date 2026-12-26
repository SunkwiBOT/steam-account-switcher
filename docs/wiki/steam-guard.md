# Steam Guard

Optional: the app can be the Steam Guard authenticator of your accounts. The same feature on its own:
[Steam Guard Desktop](https://github.com/SunkwiBOT/steam-guard-desktop).

> [!WARNING]
> Keep a backup of the vault **and** write down each recovery code: without both, only Steam Support
> can remove the authenticator. Linking, transferring or removing one also
> [limits your trades](#trade-holds) for a while.

## Set it up

Right-click an account and choose **Set up Steam Guard**, then either:

- **Add authenticator**: sign in with the password, then type the SMS or e-mail code. Write down
  the recovery code shown on the way. If the account already has an authenticator elsewhere, transfer
  it with an SMS code or remove it with its recovery code.
- **Import a `.maFile`** from Steam Desktop Authenticator or another tool that writes this format. If
  it is encrypted, or if the app says that it does not contain a Steam ID, its `manifest.json` must be
  in the same folder.

<a name="trade-holds"></a>

### What Steam does to your trades

Steam limits the trades and the market of an account whose authenticator changes. These are its rules,
the same with its own app, and neither this app nor Steam Support can lift them.

| What you do | What Steam does |
| --- | --- |
| Link a new authenticator | Holds the trades and market listings of the first **7 days** for up to **15 days**. If the account had no Steam Guard at all, not even by e-mail, blocks trades and the market for **15 days** instead. |
| Transfer the existing one | Blocks trades and the market for **2 days**. |
| Remove it | Blocks trades and the market for **15 days**. |
| Import a `.maFile` or a backup | Nothing: the authenticator stays the same. |

Steam's own pages: [the Mobile Authenticator](https://help.steampowered.com/en/faqs/view/7EFD-3CAE-64D3-1C31),
[trading and market restrictions](https://help.steampowered.com/en/faqs/view/451E-96B3-D194-50FC),
[trade and market holds](https://help.steampowered.com/en/faqs/view/34A1-EA3F-83ED-54AB).

## Every day

- **Codes** are made on your computer, with a countdown. They pause and blur when the app loses focus.
  The shield button on a card copies one, asking for the vault password first if the vault is locked.
- **Confirmations**: accept or refuse pending trades, market listings and market purchases.

  <img src="../media/en/steam-guard.avif" alt="The Steam Guard code copied, a trade offer accepted, then the next code">

<a name="sign-in-again"></a>

- **Signed out by Steam?** Changing your password or signing out of every device ends the session that
  loads the confirmations. The account then shows **Sign in for confirmations**: sign in again and
  they come back. The codes keep working meanwhile.

## Vault

Every secret is in one local vault. It works without a password by default; adding one encrypts it
with Argon2id and AES-256-GCM (**Settings › Steam Guard**). You also choose when it locks again.

A forgotten vault password cannot be recovered. After a wrong one, **Forgotten password?** starts a new,
empty vault with a new password. Your authenticators come back only from a [backup](#backups), a
`.maFile` or a [new link](#set-it-up); accounts, folders and settings stay. The old vault is kept in
[the data folder](install.md#your-data), in a file ending in `.bak` that only the old password opens,
and that no version of the app reads back yet.

If the app says that the vault is damaged, choose a new vault password, then import a backup. The damaged
vault is kept aside. If the whole database is damaged, the app starts a new one and keeps the old file
beside it, ending in `.bak`. A password you set later does not protect that file: delete it once your
accounts are back.

## Backups

Export one authenticator or all of them to a single `.steamguard` file, with a password of its own or
explicitly without one, and import it on any supported system. Importing adds the missing
authenticators and keeps the existing ones. The file works in
[Steam Guard Desktop](https://github.com/SunkwiBOT/steam-guard-desktop) too.
