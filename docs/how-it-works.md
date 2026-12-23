# How Vrac works

*The details, for the curious. [Back to the overview](../README.md) · [En français, plus complet](comment-ca-marche.md)*

Vrac does not replace Steam or Epic. It reads their local files to build the list, then asks them to start the game, as a shortcut would.

## Where the games come from

| Store | Source | Systems |
|---|---|---|
| Steam | Local cache (`appinfo`, `packageinfo.vdf`), `appmanifest_*.acf` files, play time in `localconfig.vdf` | Windows, Linux, macOS |
| Epic Games | Files of the new launcher (December 2026) or of the old one | Windows |
| GOG, EA, Ubisoft Connect, Battle.net | Windows registry, installed games only | Windows |
| Xbox | Windows packages that contain a `MicrosoftGame.config` | Windows |
| Amazon Games | Its local `GameInstallInfo.sqlite` database | Windows |
| Roblox, Minecraft | Their usual install folder | Windows, macOS (not checked on macOS) |
| Anything else | Added by hand | Windows, Linux, macOS |

Login tokens are never read. Epic does not document its new format, so an Epic update can break that part until Vrac catches up.

## Friends

Friends come from Steam's own local file. Their status is read every two minutes from their public mini profile, with no key needed. An optional Steam Web API key gives the exact friends list and a status every minute. The key is kept in the Windows Credential Manager, the macOS keychain or the Linux desktop keyring.

## Play time outside Steam

On Windows, Vrac starts a small copy of itself with no window when you launch a game. Every 10 seconds it checks whether a program from the game's folder is running, and it stops one minute after the game ends. Nothing is sent anywhere.

## Updates

Vrac asks GitHub whether a newer release exists. When you accept, it downloads the file, compares its SHA-256 with the one GitHub gives, checks that the new program starts, then replaces the old one. If anything fails, the old version stays. On macOS, the button opens the download page.

## Where your settings are

On Windows: `%APPDATA%\Vrac\state.json`, with a backup copy next to it. Covers are kept in `%LOCALAPPDATA%\Vrac\covers`.

## Build

You need the Rust toolchain (`x86_64-pc-windows-gnu` or `-msvc` on Windows).

```
cargo build --release
cargo test --release
```

The interface uses [eframe / egui](https://github.com/emilk/egui). [`compiler.yml`](../.github/workflows/compiler.yml) builds the three systems, runs the tests and opens the app with a fake Steam library.

## Known limits

- Windows: tried on a single PC so far.
- Linux and macOS: opened on GitHub's virtual machines with a fake Steam folder, never on a real computer.
- GOG, EA, Ubisoft Connect, Battle.net and Amazon: tested with fake entries, not with real games. Xbox: tested with one real game.
- Controller and full screen: never tested with a real controller.
- The interface is in English and French. Any other system language gets English.

## More pictures

![Full screen for a controller: the chosen game in large, then a row of covers](grand-en.jpg)

![Right-click menu, with collections](menu-en.jpg)

![Steam friends panel](amis.jpg)

![Profile tab: play time and most played games](profil.jpg)
