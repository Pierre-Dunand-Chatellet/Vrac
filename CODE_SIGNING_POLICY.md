# Code signing policy

*En français : les versions de Vrac ne sont pas signées pour l’instant. Cette page dit comment vérifier ton téléchargement, et qui fait Vrac.*

**Status: not signed.** Releases of Vrac are not signed for now, so Windows may show a warning the first time you open it: choose **More info**, then **Run anyway**. Only download Vrac from the [releases page](https://github.com/Pierre-Dunand-Chatellet/Vrac/releases) of this repository.

## What Vrac is

Vrac is a small game launcher written in Rust for Windows, Linux and macOS. It reads the local files of Steam, Epic Games, GOG, EA, Ubisoft Connect, Battle.net, Xbox and Amazon Games, shows every game in one window, and asks the original store to start the one you pick. It never uses store passwords or login tokens. See the [README](README.md) for the full description and screenshots.

## Team roles

- Author, committer and reviewer: [Pierre Dunand-Chatellet](https://github.com/Pierre-Dunand-Chatellet)

The code is written with the help of an AI assistant (Claude). Changes proposed by anyone else are reviewed before they are merged.

## Check your download

GitHub shows a SHA-256 digest next to each file of a release. In PowerShell, this command must give the same value:

```powershell
Get-FileHash .\Vrac-windows.zip -Algorithm SHA256
```

You can also [build Vrac yourself](README.md#build-it) from the source code.

## Privacy

See the [privacy policy](PRIVACY.md).

## Report a problem

Open an [issue](https://github.com/Pierre-Dunand-Chatellet/Vrac/issues).
