<h1><picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/titre-en-sombre.png"><img src="docs/images/titre-en-clair.png" alt="Vrac. All your games in one window." width="357" height="84"></picture></h1>

<img src="docs/images/classique-en.webp" alt="Vrac on its main screen: the last game fills the window, with the other games below" width="830">

<p><a href="https://github.com/Pierre-Dunand-Chatellet/Vrac/releases/latest/download/Vrac-windows.zip"><img src="docs/images/bouton-windows-en.png" alt="Download for Windows" width="222" height="46"></a> <a href="https://github.com/Pierre-Dunand-Chatellet/Vrac/releases/latest/download/Vrac-linux-x86_64.tar.gz"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/bouton-linux-sombre.png"><img src="docs/images/bouton-linux-clair.png" alt="Linux" width="83" height="46"></picture></a> <a href="https://github.com/Pierre-Dunand-Chatellet/Vrac/releases/latest/download/Vrac-macos.zip"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/bouton-macos-sombre.png"><img src="docs/images/bouton-macos-clair.png" alt="macOS" width="96" height="46"></picture></a></p>

Vrac finds the games you own on Steam, Epic Games, GOG, EA, Ubisoft Connect, Battle.net, Xbox and Amazon, and starts them in one click. It is free and there is nothing to install: unzip it and open it.

[Website](https://dunandchatellet.fr/vrac/en/) · [Version française](README.fr.md) · [What’s new](CHANGELOG.md) · [How it works](docs/how-it-works.md)

> [!NOTE]
> Vrac follows your computer’s language, English or French; you can switch in Settings > General. On Linux and macOS, it finds Steam games; the other stores are detected on Windows.

## Five ways to see your games

The picture above is the Classic layout. Four more are one click away in the settings.

<picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/bibliotheque-en-sombre.webp"><img src="docs/images/bibliotheque-en-clair.webp" alt="Library: a list by store, the game on the right" width="390" height="281"></picture>
<picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/eventail-en-sombre.webp"><img src="docs/images/eventail-en-clair.webp" alt="Fan: your games like a hand of cards" width="390" height="281"></picture>
<picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/scene-en-sombre.webp"><img src="docs/images/scene-en-clair.webp" alt="Stage: cases standing on a dark floor" width="390" height="281"></picture>
<picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/collage-en-sombre.webp"><img src="docs/images/collage-en-clair.webp" alt="Collage: a wall of covers and artwork" width="390" height="281"></picture>

## What it does

- Reads the files already on your computer. No account, no password.
- Shows play time, even for games outside Steam (Windows, when started from Vrac).
- Shows which Steam friends are playing, and what.
- Sorts your games into your own collections, across stores.
- With a controller, goes full screen when you press Menu, or as soon as it opens if you turn the option on (Windows).
- Updates itself in one click (Windows and Linux).

## First launch

| System | What to expect |
|---|---|
| Windows 10 or 11 | The program is not signed yet, so Windows may show a warning: choose **More info**, then **Run anyway**. |
| Linux x86_64 | Run `./Vrac`, or `./installer.sh` to add it to your applications menu. |
| macOS 11 or later | Not signed by Apple: right-click Vrac, **Open**, then **Open** again, once. |

The Linux and macOS versions have only been opened on GitHub’s test machines so far. If you try one, [tell me how it went](https://github.com/Pierre-Dunand-Chatellet/Vrac/issues/new/choose).

## Privacy and signing

Vrac has no ads and no analytics, and sends me nothing. The [privacy policy](PRIVACY.md) lists every server it contacts. Current releases are not signed. Vrac is applying to [SignPath Foundation](https://signpath.org/), which provides free code signing for open source projects through [SignPath.io](https://about.signpath.io/). The [code signing policy](CODE_SIGNING_POLICY.md) says how Windows releases will be signed if the application is accepted.

## Build it

With [Rust](https://rustup.rs) installed: `cargo build --release`. More in [How it works](docs/how-it-works.md#build).

## About

Made by [Pierre Dunand-Chatellet](https://dunandchatellet.fr/), a high school student in France. The code is written with AI (Claude); the idea, the design choices and the testing are mine.

[MIT licence](LICENSE). The games in the pictures are made up. Steam, Epic Games and the other names belong to their owners.
