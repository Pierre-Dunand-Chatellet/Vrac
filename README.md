# Vrac

Une seule fenêtre, légère, pour lancer ses jeux **Steam** (et, sous Windows, **Epic Games, GOG, EA, Ubisoft Connect, Battle.net, Xbox, Amazon Games, Roblox et Minecraft**), plus ce qu'on ajoute à la main. Pour **Windows, Linux et macOS**.

*Vrac s'appelait « Lanceur » jusqu'à la version 0.10. Il reprend tout seul les réglages, les pochettes et la clé de l'ancienne version.*

Vrac ne remplace pas Steam ni Epic : il lit leurs fichiers locaux pour dresser la liste, puis leur demande de lancer le jeu, comme le ferait un raccourci.

![Le dernier jeu lancé en grand avec son image Steam, les onglets en pilules, les avatars des amis, puis les jeux installés triés par temps de jeu (bibliothèque de démonstration)](docs/jeux.jpg)

## Télécharger

| Système | Fichier | Taille |
|---|---|---|
| Windows 10 / 11 | [Vrac-windows.zip](https://github.com/Pierre-Dunand-Chatellet/Vrac/releases/latest/download/Vrac-windows.zip) | 3 Mo |
| Linux (x86_64) | [Vrac-linux-x86_64.tar.gz](https://github.com/Pierre-Dunand-Chatellet/Vrac/releases/latest/download/Vrac-linux-x86_64.tar.gz) | 5 Mo |
| macOS 11 ou plus (Apple Silicon et Intel) | [Vrac-macos.zip](https://github.com/Pierre-Dunand-Chatellet/Vrac/releases/latest/download/Vrac-macos.zip) | 9 Mo |

Rien à installer : on extrait et on lance. Il faut Steam sur l'ordinateur, lancé au moins une fois.

- **Windows** : l'exécutable n'est pas signé, Windows peut afficher « Windows a protégé votre ordinateur » : « Informations complémentaires », puis « Exécuter quand même ».
- **Linux** : `./Vrac`, ou `./installer.sh` pour l'ajouter au menu des applications (pour ton compte seulement). `zenity` ou `kdialog` pour « Changer la pochette » et « Ajouter un jeu ».
- **macOS** : l'application n'est pas signée par Apple : clic droit sur Vrac, « Ouvrir », puis « Ouvrir » (une seule fois).

Les LISEZMOI du zip et de l'archive expliquent le reste. Page de présentation : <https://dunandchatellet.fr/vrac/>

## Ce qu'il fait

- Le dernier jeu lancé remplit la fenêtre à l'ouverture, et le haut des pochettes dépasse en bas : sa grande image (3840 × 1240 quand Steam la fournit) et son logo Steam, son temps de jeu, sa taille, un bouton Jouer et un bouton Favori.
- En haut à gauche : Jeux, Profil, Réglages, Plein écran. Le tri, « Au hasard » et Rescanner sont au-dessus des jeux.
- Cinq dispositions au choix (Réglages > Apparence) : Classique (le dernier jeu en plein écran, puis la grille en descendant), Éventail (des cartes en main), Scène (des boîtiers en relief), Collage (un mur d'images) et Bibliothèque (tous les jeux dans une liste à gauche, en sections par plateforme qui se replient, et la page du jeu à droite ; un clic choisit, un double-clic lance).
- Onglets par plateforme, en pilules : Steam, Epic, GOG, EA, Ubisoft, Battle.net, Xbox, Amazon, Autres, Tout. Seules celles qui ont des jeux s'affichent. Réglages > Jeux : changer leur ordre ou en cacher. Dans « Tout » : jeux rangés par plateforme ou mélangés.
- Jeux installés et à installer dans deux blocs ; un clic sur un jeu non installé lance son installation.
- Temps de jeu et dernier lancement lus dans les données de Steam ; tri par temps de jeu, par récents, par taille ou de A à Z ; favoris en tête, et toujours dans leur plateforme ; filtres Tous, Installés, Favoris, Masqués. « Au hasard » propose un jeu installé.
- Collections : clic droit sur un jeu > Collections pour le ranger dans une ou plusieurs listes à soi (« Avec les potes », « À finir »). Elles s'affichent en pilules au-dessus des jeux et mélangent les plateformes. Réglages > Jeux pour les renommer ou les supprimer.
- Temps de jeu hors Steam (Windows) : Vrac chronomètre les jeux des autres plateformes quand on les lance depuis Vrac, même s'il se ferme pendant la partie. Ça se coupe dans Réglages > Général.
- Plein écran pour la manette (Windows), proposé seulement quand une manette est branchée : F11, le bouton Menu de la manette ou l'écran dans la barre du haut. Grandes pochettes par rangées (récents, favoris, collections, plateformes), tout se fait à la croix. Réglages : ouvrir Vrac directement dans ce mode.
- Amis Steam : leurs avatars en haut à droite, puis la liste rangée en « En jeu », « En ligne » et « Hors ligne », avec une recherche. Bouton Jouer si on a le jeu auquel joue l'ami, avatar de l'ami sur la pochette de ce jeu, clic droit pour écrire, voir le profil ou épingler. Aucune clé nécessaire ; une clé d'API Steam (facultative) donne la vraie liste et un statut plus fréquent.
- Clic droit : ouvrir le dossier, page du magasin, changer la pochette, masquer, désinstaller.
- Recherche dans toutes les plateformes, sans se soucier des accents, et par initiales (« cs2 », « gta5 »).
- Manette Xbox (Windows) : croix ou stick pour choisir, A lancer, B effacer, X favori, Y au hasard, LB et RB changer de plateforme, Menu plein écran.
- Prévient à l'ouverture quand un jeu a été mis à jour depuis la dernière fois (Steam, Epic, Xbox, GOG, Battle.net) ou attend une mise à jour (Steam). « Mis à jour » reste écrit sous sa pochette jusqu'à la prochaine partie, 14 jours au plus. Ça se coupe dans Réglages > Général.
- Après une mise à jour de Vrac, une fenêtre « Quoi de neuf » dit une seule fois ce qui a changé. L'historique complet est dans Réglages > Général.
- Messages en cartes, en haut à droite, avec la pochette du jeu ou la photo de l'ami, et un bouton (Jouer, Annuler, Télécharger). Ils restent tant que la souris est dessus.
- Prévient quand un ami lance un jeu, dans Vrac ou par une notification de Windows si Vrac est réduit (un clic dessus le rouvre).
- Mise à jour en un clic (Windows et Linux) : quand une version plus récente existe, « Mettre à jour » la télécharge depuis les releases de ce dépôt, compare son empreinte SHA-256 à celle donnée par GitHub, vérifie qu'elle démarre, remplace le programme et relance Vrac. Au moindre problème, l'ancienne version reste en place. Réglages > Général : l'installer toute seule, pour le prochain lancement (coupé au départ). Sous macOS, le bouton ouvre la page de téléchargement.
- Clavier : taper pour chercher, flèches et Entrée pour lancer, Échap pour effacer, F5 pour rescanner, F11 pour le plein écran quand une manette est branchée.
- Profil : heures totales, jeux les plus joués, derniers lancés.
- Réglages, en cinq onglets (Apparence, Jeux, Amis, Général, Aide) : comportement au lancement d'un jeu, couleur (12 au choix, ou n'importe laquelle avec la roue), taille des pochettes, effets visuels (fond transparent et animations, un seul interrupteur pour tout couper), jeux ajoutés à la main, clé d'API, diagnostic.
- Se réduit ou se ferme au lancement d'un jeu, au choix ; retient la taille de la fenêtre.
- Sous Windows, pas de barre de titre du système : les boutons réduire, agrandir et fermer sont dans la barre du haut de l'appli, qu'on glisse pour déplacer la fenêtre (double-clic : agrandir).
- Fond de fenêtre transparent : flouté sous Windows 11 (effet « Acrylique » du système, qui suit les « Effets de transparence » de Windows), simplement translucide sous Windows 10, macOS et Linux. Le grand bandeau se fond dans ce fond. Réglages > Apparence > Transparence : un curseur, d'« opaque » à « transparent ». Réglages > Apparence > Effets visuels > Désactivés : fond opaque et plus aucune animation.
- Animations douces (0,1 à 0,26 s, ralenti en fin de mouvement) : la pilule blanche glisse d'un onglet à l'autre, les pochettes se soulèvent au survol, les images apparaissent en fondu, le grand bandeau se replie quand un filtre le cache, le panneau des amis et les messages glissent légèrement, la flèche Rescanner fait au moins un tour complet à chaque recherche (clic, F5, retour dans la fenêtre) et ralentit quand c'est fini. À part elle, rien n'est animé au clavier. Réglages > Apparence > Animations : Douces par défaut, Réduites (fondus seulement, rien ne bouge), Aucune, ou « Comme le système » (Windows : Effets d'animation ; macOS : Réduire les animations ; Linux : réglage Animations de GNOME), suivi en direct si on le change pendant que l'appli est ouverte.

  ![Les onglets, le survol des pochettes et le bandeau qui se replie avec le filtre « Installés » (bibliothèque de démonstration, filmée sous Windows par la CI : le fond y est gris uni, faute de carte graphique pour le flou)](docs/animations.gif)

  Visites complètes filmées par la CI, mode Douces : [Windows 11](docs/windows-animations.mp4) et [macOS](docs/macos-animations.mp4) (52 s chacune, sur des machines sans carte graphique : moins fluide que sur un vrai PC, et sous Windows le flou Acrylique y est remplacé par le gris uni que Windows met quand il ne peut pas flouter).

- Lisible par les lecteurs d'écran (Narrateur, NVDA, VoiceOver, Orca) : chaque bouton, onglet et pochette a un nom.
- Même programme, même code sur les trois systèmes : seul `src/plat.rs` change d'un système à l'autre.

![Le plein écran pour la manette : le jeu choisi en grand, puis une rangée de pochettes et les boutons A, X, Y, B](docs/grand.jpg)

![Le menu du clic droit, avec le rangement dans les collections](docs/menu.jpg)

![La disposition Bibliothèque : tous les jeux dans une liste à gauche, par plateforme, et la page du jeu à droite](docs/bibliotheque.jpg)

![La disposition Éventail : les pochettes tenues comme des cartes](docs/eventail.jpg)

![La disposition Scène : des boîtiers en relief et leur reflet](docs/scene.jpg)

![La disposition Collage : une mosaïque de pochettes et de grandes images](docs/collage.jpg)

![Le panneau des amis Steam](docs/amis.jpg)

![L'onglet Profil : chiffres, jeux les plus joués en tubes, derniers lancés](docs/profil.jpg)

## Comment ça marche

- **Rust** avec [eframe / egui](https://github.com/emilk/egui) (OpenGL). Le code est découpé par sujet dans `src/` (`steam.rs`, `epic.rs`, `boutiques.rs`, `amis.rs`, `cartes.rs`, etc.). Police : Schibsted Grotesk (licence SIL OFL, dans `assets/fonts`). L'exécutable pèse 8 Mo et ne dépend que de Windows.
- **Steam** : la liste complète vient du cache local (`appcache/appinfo/appinfo_00.vdf` à `appinfo_ff.vdf` depuis décembre 2026, `appcache/appinfo.vdf` avant, et `packageinfo.vdf`), les jeux installés des manifestes `appmanifest_*.acf`, le temps de jeu de `userdata/<compte>/config/localconfig.vdf`. Le compte est celui marqué `MostRecent` dans `config/loginusers.vdf`. Aucun compte à saisir. Aucune clé d'API nécessaire : la clé ne sert qu'aux amis, si on le veut.
- **Amis Steam** : bloc `"friends"` de `localconfig.vdf` (nom et avatar de chaque personne), sans le compte en cours. Steam y garde aussi des gens croisés récemment : sans clé, la liste peut en contenir. Avatars téléchargés depuis `avatars.steamstatic.com` et mis en cache comme les pochettes. Sans clé, le statut est lu toutes les 2 minutes sur la petite fiche publique de chaque ami (`steamcommunity.com/miniprofile/<numéro>`) : rien pour un profil privé, et ça se coupe dans Réglages > Amis. Avec une clé d'API Web Steam saisie dans les Réglages : la vraie liste d'amis, et qui est en ligne ou en jeu, via `api.steampowered.com` une fois par minute. La clé est gardée dans le Gestionnaire d'identification de Windows (« Vrac/steam-api-key »), le trousseau de macOS ou, sous Linux, le trousseau du bureau via `secret-tool` ; si aucun n'est disponible, en clair dans `state.json` (les Réglages le disent). Une clé déjà présente dans `state.json` y est déplacée au premier lancement. Un clic sur un ami ouvre `steam://friends/message/<id>`.
- **Epic, nouveau lanceur (décembre 2026)** : `%LOCALAPPDATA%\com.epicgames.eglv2`. `installations.jsonl` donne les jeux installés (un journal : la dernière ligne de chaque jeu compte), `cache/prod` la bibliothèque du compte, le temps de jeu et les images. Les jetons de connexion ne sont jamais lus. Format non documenté par Epic, relevé sur la version 0.139.
- **Epic, ancien lanceur** : manifestes et cache du catalogue du lanceur Epic (`%ProgramData%\Epic\EpicGamesLauncher\Data`). La liste « à installer » vient de ce cache : elle peut contenir des jeux qu'on ne possède pas. Le même cache donne la pochette, l'image large et le logo (`DieselGameBoxTall`, `DieselStoreFrontWide`, `DieselGameBoxLogo`).
- **GOG, EA, Ubisoft Connect** : jeux installés, lus dans le registre de Windows. Pas de liste « à installer ». Les images de GOG viennent de `api.gog.com`.
- **Battle.net** : entrées de désinstallation du registre ; le jeu est lancé par `Battle.net.exe --exec="launch <code>"`. **Xbox** : paquets Windows qui contiennent un `MicrosoftGame.config` ; pochettes demandées au catalogue du Microsoft Store (`displaycatalog.mp.microsoft.com`). **Amazon Games** : sa base locale `GameInstallInfo.sqlite`, lue avec le SQLite fourni par Windows.
- **Temps de jeu hors Steam** : au lancement, Vrac démarre une copie de lui-même sans fenêtre (2 Mo de mémoire). Toutes les 10 secondes, elle regarde si un programme du dossier du jeu est ouvert, note la durée dans `%APPDATA%\Vrac\temps`, et s'arrête une minute après la fin du jeu. Rien n'est envoyé.
- **Pochettes et grande image** : cache de Steam (`appcache/librarycache/<appid>/`, dont `library_hero.jpg` et `logo.png`), puis serveurs d'images de Steam et d'Epic (`curl.exe`), puis le dossier du jeu ; gardées dans `%LOCALAPPDATA%\Vrac\covers`. Pour Epic, la grande image et le logo viennent du catalogue Epic ; s'ils manquent, et pour les jeux ajoutés à la main, la grande image est la pochette floutée, avec le nom du jeu écrit en grand.
- **Réglages** : `%APPDATA%\Vrac\state.json`, avec une copie de secours (`state.json.bak`) reprise si le fichier est abîmé.
- **Nouvelle version** : une demande à la page des versions de GitHub au démarrage, sans rien envoyer d'autre.
- Variable d'environnement `VRAC_STEAM` pour imposer le dossier de Steam (installation hors norme, essais), et `VRAC_API` pour remplacer l'adresse de l'API Steam (essais).

## Code signing policy (signature du programme)

`Vrac.exe` n'est pas encore signé. Une demande est en préparation auprès de SignPath Foundation, qui signe gratuitement les projets open source. Qui signe, quoi et comment le vérifier : [Code signing policy](CODE_SIGNING_POLICY.md). Ce que Vrac envoie sur internet, et comment le couper : [confidentialité / privacy policy](PRIVACY.md).

## Compiler

Le fichier `.github/workflows/compiler.yml` compile pour les trois systèmes, lance les tests, ouvre l'application sur un écran virtuel avec un faux Steam et fabrique les archives. Sous Windows, il fait aussi une visite guidée de l'appli (`ci/capture_windows.ps1`, OpenGL logiciel de Mesa), en garde des captures et une vidéo, et vérifie qu'une clé laissée dans `state.json` passe dans le Gestionnaire d'identification.


Il faut la chaîne Rust (cible `x86_64-pc-windows-gnu` ou `-msvc`) :

```
cargo build --release
cargo test --release
cargo test --release -- --ignored --nocapture   # essai sur le vrai PC : dépend de l'installation Steam/Epic
```

## Limites

- Epic Games, Roblox et Minecraft : trouvés tout seuls sous Windows seulement (Roblox et Minecraft aussi sous macOS s'ils sont dans Applications, non vérifié). Epic n'a pas de lanceur pour Linux.
- Les versions Linux et macOS ont été compilées et ouvertes sur des machines virtuelles de GitHub (faux dossier Steam, `ci/faux_steam.py`), jamais avec un vrai Steam sous Linux ni sur un vrai Mac.
- Windows : essayé jusqu'ici sur un seul PC. Si Steam change le format de son cache, un bandeau le dit et seuls les jeux installés sont listés.
- GOG, EA, Ubisoft Connect : détection écrite d'après leur documentation et essayée avec de fausses entrées du registre, jamais avec de vrais jeux. Même chose pour Battle.net et Amazon Games (fausses entrées), et pour la manette et son plein écran : jamais essayés avec une vraie manette. Xbox : détection et pochette vérifiées avec un vrai jeu, Minecraft for Windows.
- Temps de jeu hors Steam : seulement les parties lancées depuis Vrac, à une vingtaine de secondes près. Un jeu ajouté par un raccourci Internet (.url) n'est pas compté.

## Licence

[MIT](LICENSE) : tu peux utiliser, modifier et redistribuer le code, en gardant le nom de l'auteur et le texte de la licence. La police Schibsted Grotesk garde la sienne ([SIL OFL](assets/fonts/SchibstedGrotesk-OFL.txt)).

## À propos

Application **codée avec l'IA** (Claude) : je ne programme pas en Rust. Le besoin, les couleurs, le choix de la maquette et les essais sur ma propre bibliothèque sont de moi. Voir [Pierre Dunand-Chatellet](https://dunandchatellet.fr/).

Les pochettes appartiennent à leurs éditeurs ; Steam et Epic Games sont des marques de leurs propriétaires.
