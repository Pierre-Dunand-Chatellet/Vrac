<h1><picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/titre-fr-sombre.png"><img src="docs/images/titre-fr-clair.png" alt="Vrac. Tous tes jeux dans une seule fenêtre." width="413" height="84"></picture></h1>

<img src="docs/images/classique.webp" alt="L’écran principal de Vrac : le dernier jeu remplit la fenêtre, les autres sont en dessous" width="830">

<p><a href="https://github.com/Pierre-Dunand-Chatellet/Vrac/releases/latest/download/Vrac-windows.zip"><img src="docs/images/bouton-windows-fr.png" alt="Télécharger pour Windows" width="252" height="46"></a> <a href="https://github.com/Pierre-Dunand-Chatellet/Vrac/releases/latest/download/Vrac-linux-x86_64.tar.gz"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/bouton-linux-sombre.png"><img src="docs/images/bouton-linux-clair.png" alt="Linux" width="83" height="46"></picture></a> <a href="https://github.com/Pierre-Dunand-Chatellet/Vrac/releases/latest/download/Vrac-macos.zip"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/bouton-macos-sombre.png"><img src="docs/images/bouton-macos-clair.png" alt="macOS" width="96" height="46"></picture></a></p>

Vrac trouve tes jeux Steam, Epic Games, GOG, EA, Ubisoft Connect, Battle.net, Xbox et Amazon, et les lance en un clic. C’est gratuit et il n’y a rien à installer : on extrait, on ouvre.

[Page du site](https://dunandchatellet.fr/vrac/) · [English version](README.md) · [Quoi de neuf](CHANGELOG.md) · [Comment ça marche](docs/comment-ca-marche.md)

> [!NOTE]
> Vrac s’affiche en français ou en anglais, selon la langue de ton ordinateur ; tu peux changer dans Réglages > Général. Sous Linux et macOS, Vrac trouve les jeux Steam ; les autres boutiques sont détectées sous Windows.

## Cinq façons de voir tes jeux

L’image du haut montre la disposition Classique. Les quatre autres se choisissent dans Réglages > Apparence.

<picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/bibliotheque-fr-sombre.webp"><img src="docs/images/bibliotheque-fr-clair.webp" alt="Bibliothèque : une liste par boutique, le jeu à droite" width="390" height="281"></picture>
<picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/eventail-fr-sombre.webp"><img src="docs/images/eventail-fr-clair.webp" alt="Éventail : tes jeux en main, comme des cartes" width="390" height="281"></picture>
<picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/scene-fr-sombre.webp"><img src="docs/images/scene-fr-clair.webp" alt="Scène : des boîtiers debout sur un sol sombre" width="390" height="281"></picture>
<picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/collage-fr-sombre.webp"><img src="docs/images/collage-fr-clair.webp" alt="Collage : un mur de pochettes et d’images" width="390" height="281"></picture>

## Ce qu’il fait

- Lit les fichiers déjà présents sur ton ordinateur. Aucun compte, aucun mot de passe.
- Affiche le temps de jeu, même hors Steam (Windows, pour les jeux lancés depuis Vrac).
- Montre quels amis Steam jouent, et à quoi.
- Range tes jeux dans tes propres collections, toutes boutiques mélangées.
- Avec une manette, passe en plein écran quand tu appuies sur Menu, ou dès l’ouverture si tu coches l’option (Windows).
- Se met à jour en un clic (Windows et Linux).

## Premier lancement

| Système | À savoir |
|---|---|
| Windows 10 ou 11 | Le programme n’est pas encore signé, Windows peut afficher un avertissement : **Informations complémentaires**, puis **Exécuter quand même**. |
| Linux x86_64 | `./Vrac`, ou `./installer.sh` pour l’ajouter au menu des applications. |
| macOS 11 ou plus | Pas signé par Apple : clic droit sur Vrac, **Ouvrir**, puis encore **Ouvrir**, une seule fois. |

Les versions Linux et macOS n’ont été ouvertes que sur les machines de test de GitHub. Si tu en essaies une, [dis-moi ce que ça donne](https://github.com/Pierre-Dunand-Chatellet/Vrac/issues/new/choose).

## Confidentialité et signature

Vrac n’a ni publicité ni statistiques, et ne m’envoie rien. La [page confidentialité](PRIVACY.md) liste tous les serveurs qu’il contacte. Les versions actuelles ne sont pas signées. Une demande est en cours auprès de [SignPath Foundation](https://signpath.org/), qui signe gratuitement les projets open source avec [SignPath.io](https://about.signpath.io/). La [page signature](CODE_SIGNING_POLICY.md) (en anglais) dit comment les versions Windows seront signées si elle est acceptée.

## Compiler

Avec [Rust](https://rustup.rs) installé : `cargo build --release`. La suite est dans [Comment ça marche](docs/comment-ca-marche.md#compiler).

## À propos

Fait par [Pierre Dunand-Chatellet](https://dunandchatellet.fr/), lycéen. Le code est écrit avec l’IA (Claude) ; l’idée, les choix de design et les essais sont de moi.

[Licence MIT](LICENSE). Les jeux des images sont inventés. Steam, Epic Games et les autres noms appartiennent à leurs propriétaires.
