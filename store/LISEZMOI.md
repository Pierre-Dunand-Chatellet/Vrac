# Mettre Vrac sur le Microsoft Store

## 1. Créer le compte

Sur [storedeveloper.microsoft.com](https://storedeveloper.microsoft.com), choisir **développeur individuel**. C'est gratuit. Microsoft demande une pièce d'identité et un selfie. Les pages lues ne donnent pas d'âge minimum : si tu es mineur, demande au support avant, ou fais-le avec un parent.

## 2. Réserver le nom

Dans l'Espace partenaires : **Applications et jeux > Nouveau produit > Application MSIX**, puis réserver « Vrac ». S'il est pris, essayer « Vrac Launcher » (et changer les deux `DisplayName` de `AppxManifest.xml`).

## 3. Mettre l'identité dans le paquet

Dans **Gestion des produits > Identité du produit**, copier trois valeurs dans [`identite.json`](identite.json) :

| Espace partenaires | `identite.json` |
|---|---|
| Package/Identity/Name | `nom` |
| Package/Identity/Publisher (`CN=…`) | `editeur` |
| Package/Properties/PublisherDisplayName | `editeurAffiche` |

Ces valeurs sont publiques. Celles d'aujourd'hui sont des valeurs d'essai : le Store refusera un paquet qui les garde.

## 4. Récupérer le paquet

Chaque envoi sur GitHub qui touche à ce dossier lance **Actions > Paquet du Microsoft Store**. Une fois l'essai au vert, télécharger **Vrac-msix** en bas de la page et en sortir `Vrac.msix`. Il n'est pas signé, c'est normal : le Store le signe.

## 5. Remplir la fiche

- **Prix** : gratuit. **Catégorie** : Utilitaires et outils.
- **Politique de confidentialité** : `https://github.com/Pierre-Dunand-Chatellet/Vrac/blob/main/PRIVACY.md`
- **Site** : `https://dunandchatellet.fr/vrac/`. **Assistance** : `https://github.com/Pierre-Dunand-Chatellet/Vrac/issues`
- **Classification par âge** : répondre au questionnaire pour un utilitaire, pas un jeu.
- **Images** : dossier [`captures`](captures). Une seule suffit, Microsoft en conseille quatre, en PNG d'au moins 1366 × 768.
- **Textes** : ci-dessous.

### Pourquoi `runFullTrust` (Options de soumission)

> Vrac is a classic Win32 desktop app written in Rust. It needs runFullTrust to read the local library files and registry keys of installed game stores (Steam, Epic Games, GOG and others) and to start the game the user picks. It does not run as administrator, install drivers or services, or change other programs' files.

### Notes pour les testeurs

> No account is needed. Vrac lists games from stores already installed on the PC. With no store installed the library is empty: use the button that adds a game by hand and choose any .exe to test launching. Updates are left to the Microsoft Store. Vrac is not affiliated with the stores it reads.

## Français

**Description courte :** Tous tes jeux PC dans une seule fenêtre.

**Description :**

> Vrac affiche les jeux des boutiques déjà installées sur ton PC. Pour lancer un jeu, il faut que sa boutique soit installée (Steam, Epic Games, etc.).
>
> Steam, Epic Games, GOG, EA, Ubisoft Connect, Battle.net, Xbox et Amazon Games : tous tes jeux sont dans une seule fenêtre et se lancent en un clic. Tu peux aussi ajouter un jeu à la main.
>
> Vrac lit les fichiers déjà présents sur ton ordinateur. Pas de compte, pas de mot de passe, pas de publicité, pas de statistiques.
>
> Gratuit et open source. Fait par un lycéen, codé avec l'aide de l'IA. Vrac n'est lié à aucune des boutiques citées, dont les noms appartiennent à leurs propriétaires.

**Fonctions :**
- Huit boutiques dans une seule fenêtre
- Cinq dispositions : Classique, Bibliothèque, Éventail, Scène, Collage
- Temps de jeu compté, même hors Steam
- Amis Steam en ligne
- Collections qui mélangent toutes les boutiques
- Plein écran à la manette

**Mots clés :** lanceur de jeux, bibliothèque de jeux, jeux PC, temps de jeu, manette

## English

**Short description:** All your PC games in one window.

**Description:**

> Vrac shows the games of the stores already installed on your PC. To start a game, its store must be installed (Steam, Epic Games, etc.).
>
> Steam, Epic Games, GOG, EA, Ubisoft Connect, Battle.net, Xbox and Amazon Games: all your games are in one window and start in one click. You can also add a game by hand.
>
> Vrac reads files already on your computer. No account, no password, no ads, no analytics.
>
> Free and open source. Made by a high school student, coded with the help of AI. Vrac is not affiliated with any of these stores, whose names belong to their owners.

**Features:**
- Eight stores in one window
- Five layouts: Classic, Library, Fan, Stage, Collage
- Play time, even outside Steam
- Steam friends online
- Collections that mix every store
- Full screen with a controller

**Keywords:** game launcher, game library, PC games, play time, controller

## Ce qui change dans la version du Store

- Vrac ne cherche plus ses mises à jour sur GitHub : le Store s'en occupe.
- Au premier lancement, elle reprend les réglages, les temps de jeu et les pochettes choisies de la version en zip, sans y toucher. Ensuite, les deux vivent chacune de leur côté.
- Ses données sont dans `%LOCALAPPDATA%\Packages\<nom du paquet>`. Windows les efface à la désinstallation.
- Pour une nouvelle version : changer le numéro dans `Cargo.toml`, puis déposer le nouveau paquet. Le Store refuse deux fois le même numéro.
