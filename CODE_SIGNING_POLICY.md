# Code signing policy

*En français : comment le programme Windows est signé, par qui, et comment le vérifier.*

**Status: not signed yet.** Vrac is applying to the SignPath Foundation program for open source projects. No release published so far is signed. Once the application is accepted, Windows releases will be signed as follows:

> Free code signing provided by [SignPath.io](https://about.signpath.io/), certificate by [SignPath Foundation](https://signpath.org/).

## What Vrac is

Vrac is a small game launcher written in Rust for Windows, Linux and macOS. It reads the local files of Steam, Epic Games, GOG, EA, Ubisoft Connect, Battle.net, Xbox and Amazon Games, shows every game in one window, and asks the original store to start the one you pick. It never uses store passwords or login tokens. See the [README](README.md) (in French) for the full description and screenshots.

## Team roles

- Author, committer and reviewer: [Pierre Dunand-Chatellet](https://github.com/Pierre-Dunand-Chatellet)
- Approver: [Pierre Dunand-Chatellet](https://github.com/Pierre-Dunand-Chatellet)

The code is written with the help of an AI assistant (Claude). Changes proposed by anyone else are reviewed before they are merged. Every signing request is approved by hand.

## What gets signed

- Only `Vrac.exe`, inside `Vrac-windows.zip`.
- It is built from this repository, on GitHub-hosted machines, by [`.github/workflows/signer.yml`](.github/workflows/signer.yml).
- Its product name is `Vrac` and its product version is the one in `Cargo.toml`.

## Check a signature

Right-click `Vrac.exe` > Properties > Digital Signatures, or in PowerShell:

```powershell
Get-AuthenticodeSignature .\Vrac.exe | Format-List Status, SignerCertificate
```

## Privacy

See the [privacy policy](PRIVACY.md).

## Report a problem

Open an [issue](https://github.com/Pierre-Dunand-Chatellet/Vrac/issues). To report misuse of a SignPath Foundation certificate, write to support@signpath.io.
