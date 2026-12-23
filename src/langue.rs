//! Français ou anglais. Dans le code : `ln("texte", "text")`, ou `lf!("{n} jeux", "{n} games")` à la place de `format!`.
//! Pour les textes gardés dans des constantes, `tr` cherche dans la table du bas ; un test vérifie qu'il n'en manque pas.
use crate::*;

static ANGLAIS: AtomicBool = AtomicBool::new(false);

pub(crate) fn anglais() -> bool {
    ANGLAIS.load(Relaxed)
}

/// `None` : comme le système. 0 : français, 1 : anglais.
pub(crate) fn applique_langue(choix: Option<usize>) {
    ANGLAIS.store(choix.map_or_else(|| !francais(&plat::langue()), |n| n == 1), Relaxed);
}

/// « fr », « fr-FR », « fr_CA.UTF-8 » : français. Tout le reste s'affiche en anglais.
pub(crate) fn francais(code: &str) -> bool {
    code.to_lowercase().split(['-', '_', '.']).next() == Some("fr")
}

pub(crate) fn ln(fr: &'static str, en: &'static str) -> &'static str {
    if anglais() { en } else { fr }
}

macro_rules! lf {
    ($fr:literal, $en:literal $(, $a:expr)* $(,)?) => {
        if $crate::langue::anglais() { format!($en $(, $a)*) } else { format!($fr $(, $a)*) }
    };
}
pub(crate) use lf;

pub(crate) fn traduction(fr: &str) -> Option<&'static str> {
    TABLE.iter().find(|t| t.0 == fr).map(|t| t.1)
}

pub(crate) fn tr(fr: &'static str) -> &'static str {
    if anglais() { traduction(fr).unwrap_or(fr) } else { fr }
}

#[rustfmt::skip]
const TABLE: &[(&str, &str)] = &[
    ("Steam a refusé la clé", "Steam rejected the key"),
    ("violet", "purple"),
    ("rose", "pink"),
    ("rouge", "red"),
    ("orange", "orange"),
    ("ambre", "amber"),
    ("citron vert", "lime"),
    ("vert", "green"),
    ("turquoise", "turquoise"),
    ("bleu ciel", "sky blue"),
    ("bleu", "blue"),
    ("indigo", "indigo"),
    ("fuchsia", "fuchsia"),
    ("Autres", "Other"),
    ("Classique", "Classic"),
    ("Le dernier jeu en plein écran, puis toutes les pochettes en descendant.", "The last game fills the window, then all your covers as you scroll down."),
    ("Éventail", "Fan"),
    ("Tes jeux en main, comme des cartes. Molette ou flèches pour choisir.", "Your games in hand, like cards. Scroll or use the arrows to choose."),
    ("Scène", "Stage"),
    ("Des boîtiers en relief et leur reflet. Molette ou flèches pour choisir.", "Cases standing up, with their reflection. Scroll or use the arrows to choose."),
    ("Collage", "Collage"),
    ("Un mur d'images de tailles différentes, pour tout voir d'un coup.", "A wall of pictures in different sizes, to see everything at once."),
    ("Bibliothèque", "Library"),
    ("Tous tes jeux dans une liste à gauche, par plateforme, et la page du jeu à droite.", "All your games in a list on the left, by platform, and the game's page on the right."),
    ("Temps de jeu", "Play time"),
    ("Récents", "Recent"),
    ("A–Z", "A–Z"),
    ("Taille", "Size"),
    ("Entrée", "Enter"),
    ("Jouer", "Play"),
    ("Favori", "Favourite"),
    ("Au hasard", "Random"),
    ("Échap", "Esc"),
    ("Quitter", "Exit"),
    ("F", "F"),
    ("H", "H"),
    ("Apparence", "Appearance"),
    ("Jeux", "Games"),
    ("Amis", "Friends"),
    ("Général", "General"),
    ("Aide", "Help"),
    ("Paramètres > Accessibilité > Effets visuels > Effets d'animation", "Settings > Accessibility > Visual effects > Animation effects"),
    ("Réglages Système > Accessibilité > Affichage > Réduire les animations", "System Settings > Accessibility > Display > Reduce motion"),
    ("le réglage « Animations » de GNOME", "GNOME's “Animations” setting"),
    ("Un .exe ou un raccourci", "An .exe or a shortcut"),
    ("Une application (.app) ou un programme", "An app (.app) or a program"),
    ("Un programme ou un raccourci .desktop", "A program or a .desktop shortcut"),
    ("Roblox et Minecraft sont trouvés tout seuls.", "Roblox and Minecraft are found automatically."),
    ("Roblox et Minecraft sont trouvés tout seuls s'ils sont dans Applications.", "Roblox and Minecraft are found automatically if they are in Applications."),
    ("le Gestionnaire d'identification de Windows", "Windows Credential Manager"),
    ("le trousseau de macOS", "the macOS keychain"),
    ("le trousseau du bureau (secret-tool)", "the desktop keyring (secret-tool)"),
    ("décembre 2026", "December 2026"),
    ("12 décembre 2026", "12 December 2026"),
    ("11 décembre 2026", "11 December 2026"),
    ("15 novembre 2026", "15 November 2026"),
    ("10 novembre 2026", "10 November 2026"),
    ("Vrac en anglais", "Vrac in English"),
    ("Vrac s'affiche en français ou en anglais, selon la langue de ton ordinateur.", "Vrac now speaks English or French, depending on your computer's language."),
    ("Réglages > Général : tu peux choisir l'autre langue. Le changement est immédiat.", "Settings > General: you can pick the other language. It changes straight away."),
    ("Petites retouches", "Small touches"),
    ("L'icône des Réglages est redessinée.", "The Settings icon has been redrawn."),
    ("Le plein écran manette n'est proposé que si une manette est branchée.", "Controller full screen is only offered when a controller is connected."),
    ("Disposition Classique", "Classic layout"),
    ("Ton dernier jeu remplit la fenêtre à l'ouverture, avec une image deux fois plus fine sur Steam. Descends pour voir tous tes jeux.", "Your last game fills the window when you open Vrac, with an image twice as sharp on Steam. Scroll down to see all your games."),
    ("Un onglet ou un filtre mène droit aux jeux.", "A tab or a filter takes you straight to the games."),
    ("Corrigé", "Fixed"),
    ("Un jeu mis en favori reste aussi dans la liste de sa plateforme.", "A favourite game now also stays in its platform's list."),
    ("La croix des messages les ferme vraiment.", "The cross on messages really closes them."),
    ("Nouveau lanceur Epic Games", "New Epic Games launcher"),
    ("Tes jeux Epic sont de retour : Epic a refait son lanceur et rangé ses fichiers ailleurs.", "Your Epic games are back: Epic rebuilt its launcher and moved its files."),
    ("La liste « à installer » montre les jeux du compte Epic connecté.", "The “not installed” list shows the games of the signed-in Epic account."),
    ("Le temps de jeu et la dernière partie s'affichent aussi pour Epic.", "Play time and last session are shown for Epic too."),
    ("Mise à jour en un clic", "One-click updates"),
    ("Plus besoin de retourner sur GitHub : « Mettre à jour » télécharge la nouvelle version, la vérifie et relance Vrac.", "No need to go back to GitHub: “Update” downloads the new version, checks it and restarts Vrac."),
    ("Réglages > Général : Vrac peut aussi l'installer tout seul, pour le prochain lancement.", "Settings > General: Vrac can also install it by itself, for the next start."),
    ("Nouvelle apparence", "New look"),
    ("La barre de gauche a disparu : Jeux, Profil et Réglages sont en haut, et tes jeux prennent toute la largeur.", "The left bar is gone: Games, Profile and Settings are at the top, and your games use the full width."),
    ("La lumière du dernier jeu lancé éclaire toute la page.", "The colours of the last game you played light up the whole page."),
    ("Une seule ligne de boutons au-dessus des jeux. Le tri est dans un menu.", "A single row of buttons above the games. Sorting is in a menu."),
    ("Plus pratique", "Easier to use"),
    ("Les messages sont de vraies cartes, en haut à droite, avec la pochette du jeu ou la photo de ton ami.", "Messages are proper cards, top right, with the game's cover or your friend's picture."),
    ("Un bouton dans la carte : Jouer quand un ami lance un jeu, Annuler quand tu en masques un.", "A button on the card: Play when a friend starts a game, Cancel when you hide one."),
    ("Les Réglages sont rangés en cinq onglets, avec des boutons et des menus plus grands.", "Settings are sorted into five tabs, with bigger buttons and menus."),
    ("Quatre autres dispositions", "Four more layouts"),
    ("Bibliothèque : tous tes jeux dans une liste à gauche, par plateforme, et la page du jeu à droite.", "Library: all your games in a list on the left, by platform, and the game's page on the right."),
    ("Éventail : tes jeux en main, comme des cartes.", "Fan: your games in hand, like cards."),
    ("Scène : des boîtiers en relief, avec leur reflet.", "Stage: cases standing up, with their reflection."),
    ("Collage : un mur d'images de tailles différentes.", "Collage: a wall of pictures in different sizes."),
    ("Tu choisis dans Réglages > Apparence. Classique reste celle de départ.", "Choose in Settings > Appearance. Classic is still the default."),
    ("Tes jeux", "Your games"),
    ("La bibliothèque Steam complète est de retour : Steam avait changé le format de ses fichiers.", "The full Steam library is back: Steam had changed its file format."),
    ("Nouvelles boutiques : GOG, EA, Ubisoft, Battle.net, Xbox et Amazon.", "New stores: GOG, EA, Ubisoft, Battle.net, Xbox and Amazon."),
    ("Collections : clic droit sur un jeu pour le ranger dans tes propres listes.", "Collections: right-click a game to add it to your own lists."),
    ("Temps de jeu compté aussi hors Steam, pour les jeux lancés depuis Vrac.", "Play time is counted outside Steam too, for games started from Vrac."),
    ("Vrac te dit à l'ouverture quels jeux ont été mis à jour.", "Vrac tells you at startup which games were updated."),
    ("Réglages > Jeux : change leur ordre ou cache celles que tu veux.", "Settings > Games: reorder the stores or hide the ones you want."),
    ("Choisir et lancer", "Choose and play"),
    ("Manette Xbox, et plein écran avec de grandes pochettes (F11 ou bouton Menu).", "Xbox controller, and full screen with large covers (F11 or the Menu button)."),
    ("La recherche ignore les accents et comprend les initiales : « cs2 », « gta5 ».", "Search ignores accents and understands initials: “cs2”, “gta5”."),
    ("« Au hasard » choisit un jeu installé pour toi, et tu peux trier par taille.", "“Random” picks an installed game for you, and you can sort by size."),
    ("Amis Steam", "Steam friends"),
    ("Qui est en ligne et à quoi il joue, sans clé d'API.", "Who is online and what they are playing, without an API key."),
    ("Un bouton Jouer si tu as le même jeu, et des amis à épingler.", "A Play button if you own the same game, and friends you can pin."),
    ("Un message quand un ami lance un jeu.", "A message when a friend starts a game."),
    ("Si Vrac est réduit, ce message devient une notification de Windows.", "If Vrac is minimised, that message becomes a Windows notification."),
    ("Plus solide", "Sturdier"),
    ("Tes réglages ont une copie de secours.", "Your settings have a backup copy."),
    ("Vrac ne s'ouvre plus deux fois, et te prévient quand une nouvelle version existe.", "Vrac no longer opens twice, and tells you when there is a new version."),
    ("Lanceur s'appelle maintenant Vrac, avec un nouveau logo. Tes réglages sont repris.", "Lanceur is now called Vrac, with a new logo. Your settings carry over."),
    ("La flèche Rescanner fait un tour complet à chaque recherche.", "The Rescan arrow makes a full turn on every scan."),
    ("La flèche « installer » est lisible sur toutes les pochettes.", "The “install” arrow is readable on every cover."),
    ("Nouvelle présentation : barre d'icônes à gauche, onglets en pilules, dernier jeu lancé en grand.", "New layout: icon bar on the left, pill tabs, last played game shown large."),
    ("Amis Steam : avatars en haut à droite, liste et discussion en un clic.", "Steam friends: avatars top right, list and chat in one click."),
    ("Fond transparent, animations courtes et 12 couleurs au choix, ou n'importe quelle autre.", "Transparent background, short animations and 12 colours to choose from, or any other."),
    ("L'onglet Famille Steam est retiré : tous les jeux Steam sont dans l'onglet Steam.", "The Steam Family tab is gone: all Steam games are in the Steam tab."),
    ("Vrac marche aussi sous Linux et macOS.", "Vrac now works on Linux and macOS too."),
    ("Le thème sombre est toujours appliqué.", "The dark theme is always used."),
    ("Ouverture beaucoup plus rapide.", "Opens much faster."),
    ("Un double-clic ne lance le jeu qu'une fois, et refermer un menu ne lance plus rien.", "A double-click starts the game only once, and closing a menu no longer starts anything."),
    ("Roblox se lance correctement.", "Roblox starts properly."),
    ("Échap et la frappe marchent après une recherche sans résultat.", "Esc and typing work after a search with no results."),
    ("Première version publique : Steam, Epic, temps de jeu, tri, clic droit et clavier.", "First public version: Steam, Epic, play time, sorting, right-click and keyboard."),
];
