# Confidentialité / Privacy policy

## Français

Vrac n'a ni compte, ni publicité, ni statistiques, et l'auteur ne reçoit aucune donnée. Tes jeux, ton temps de jeu, tes favoris et tes réglages restent sur ton ordinateur.

Vrac contacte ces serveurs, qui voient ton adresse IP comme pour n'importe quel site :

| Serveur | Pourquoi | Ce qui est envoyé | Pour couper |
|---|---|---|---|
| GitHub | Savoir s'il existe une nouvelle version, au démarrage, et la télécharger si tu le demandes | Rien d'autre que la demande | Réglages > Général |
| Steam, Epic Games, GOG, Microsoft Store (images) | Télécharger les pochettes, les images et les avatars des amis, gardés ensuite sur ton PC | Le numéro du jeu ou l'adresse de l'image | Pas de réglage |
| steamcommunity.com | Savoir quels amis sont en ligne, toutes les 2 minutes | Le numéro Steam public de chaque ami | Réglages > Amis |
| api.steampowered.com | La même chose avec ta clé d'API, une fois par minute | Ta clé, ton numéro Steam et ceux de tes amis | Ne pas mettre de clé, ou l'effacer |

La clé d'API Steam est facultative. Elle est gardée dans le Gestionnaire d'identification de Windows, le trousseau de macOS ou celui du bureau Linux ; si aucun n'est disponible, elle est écrite en clair dans `state.json`, et les Réglages le disent.

Avec la version du Microsoft Store, Vrac ne contacte pas GitHub : c'est le Store qui le met à jour.

Pour tout enlever sous Windows : désinstalle la version du Store, ou, pour la version en zip, supprime `Vrac.exe`, `%APPDATA%\Vrac` et `%LOCALAPPDATA%\Vrac`, puis dans les deux cas la clé « Vrac/steam-api-key » du Gestionnaire d'identification si tu en avais mis une.

Règles de ces services : [GitHub](https://docs.github.com/site-policy/privacy-policies/github-general-privacy-statement), [Steam](https://store.steampowered.com/privacy_agreement/), [Epic Games](https://www.epicgames.com/site/privacypolicy), [GOG](https://support.gog.com/hc/articles/212632109), [Microsoft](https://privacy.microsoft.com/privacystatement).

## English

Vrac has no account, no ads and no analytics, and its author receives no data. Your games, play time, favourites and settings stay on your computer.

Vrac contacts these servers, which see your IP address as any website would:

| Server | Why | What is sent | How to turn it off |
|---|---|---|---|
| GitHub | Check for a new version at startup, and download it when you ask | Nothing but the request | Settings > General (« Réglages > Général ») |
| Steam, Epic Games, GOG, Microsoft Store (images) | Download covers, artwork and friends' avatars, then kept on your PC | The game's number or the image address | No setting |
| steamcommunity.com | See which friends are online, every 2 minutes | Each friend's public Steam number | Settings > Friends (« Réglages > Amis ») |
| api.steampowered.com | The same with your own API key, once a minute | Your key, your Steam number and your friends' | Do not enter a key, or delete it |

The Steam API key is optional. It is kept in the Windows Credential Manager, the macOS keychain or the Linux desktop keyring. If none is available it is stored in plain text in `state.json`, and the Settings page says so.

The Microsoft Store version does not contact GitHub: the Store keeps it up to date.

To remove everything on Windows: uninstall the Store version or, for the zip version, delete `Vrac.exe`, `%APPDATA%\Vrac` and `%LOCALAPPDATA%\Vrac`, then in both cases the « Vrac/steam-api-key » entry of the Credential Manager if you had entered a key.

Privacy policies of these services are linked in the French section above.
