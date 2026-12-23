//! Ce qui a changé d'une version à l'autre : la fenêtre « Quoi de neuf », montrée une seule fois après
//! une mise à jour, et l'historique complet, dans les Réglages.
use crate::*;

pub(crate) struct Etape {
    /// Numéro du programme : c'est lui qui dit si une version est plus récente.
    pub(crate) version: &'static str,
    /// Nom annoncé, s'il est différent du numéro.
    pub(crate) nom: Option<&'static str>,
    pub(crate) date: &'static str,
    /// (titre, changements). Un changement qui commence par « W: » n'existe que sous Windows.
    pub(crate) blocs: &'static [(&'static str, &'static [&'static str])],
}

/// De la plus récente à la plus ancienne. À compléter à chaque version : un test vérifie que la première est la bonne.
pub(crate) const HISTORIQUE: &[Etape] = &[
    Etape {
        version: "2.5.0",
        nom: None,
        date: "décembre 2026",
        blocs: &[
            ("Vrac en anglais", &[
                "Vrac s'affiche en français ou en anglais, selon la langue de ton ordinateur.",
                "Réglages > Général : tu peux choisir l'autre langue. Le changement est immédiat.",
            ]),
        ],
    },
    Etape {
        version: "2.4.1",
        nom: None,
        date: "décembre 2026",
        blocs: &[
            ("Petites retouches", &[
                "L'icône des Réglages est redessinée.",
                "W:Le plein écran manette n'est proposé que si une manette est branchée.",
            ]),
        ],
    },
    Etape {
        version: "2.3.4",
        nom: None,
        date: "décembre 2026",
        blocs: &[
            ("Disposition Classique", &[
                "Ton dernier jeu remplit la fenêtre à l'ouverture, avec une image deux fois plus fine sur Steam. Descends pour voir tous tes jeux.",
                "Un onglet ou un filtre mène droit aux jeux.",
            ]),
            ("Corrigé", &[
                "Un jeu mis en favori reste aussi dans la liste de sa plateforme.",
                "La croix des messages les ferme vraiment.",
            ]),
        ],
    },
    Etape {
        version: "2.3.1",
        nom: None,
        date: "décembre 2026",
        blocs: &[
            ("Nouveau lanceur Epic Games", &[
                "Tes jeux Epic sont de retour : Epic a refait son lanceur et rangé ses fichiers ailleurs.",
                "La liste « à installer » montre les jeux du compte Epic connecté.",
                "Le temps de jeu et la dernière partie s'affichent aussi pour Epic.",
            ]),
        ],
    },
    Etape {
        version: "2.1.0",
        nom: None,
        date: "décembre 2026",
        blocs: &[
            ("Mise à jour en un clic", &[
                "Plus besoin de retourner sur GitHub : « Mettre à jour » télécharge la nouvelle version, la vérifie et relance Vrac.",
                "Réglages > Général : Vrac peut aussi l'installer tout seul, pour le prochain lancement.",
            ]),
        ],
    },
    Etape {
        version: "2.0.0",
        nom: None,
        date: "décembre 2026",
        blocs: &[
            ("Nouvelle apparence", &[
                "La barre de gauche a disparu : Jeux, Profil et Réglages sont en haut, et tes jeux prennent toute la largeur.",
                "La lumière du dernier jeu lancé éclaire toute la page.",
                "Une seule ligne de boutons au-dessus des jeux. Le tri est dans un menu.",
            ]),
            ("Plus pratique", &[
                "Les messages sont de vraies cartes, en haut à droite, avec la pochette du jeu ou la photo de ton ami.",
                "Un bouton dans la carte : Jouer quand un ami lance un jeu, Annuler quand tu en masques un.",
                "Les Réglages sont rangés en cinq onglets, avec des boutons et des menus plus grands.",
            ]),
            ("Quatre autres dispositions", &[
                "Bibliothèque : tous tes jeux dans une liste à gauche, par plateforme, et la page du jeu à droite.",
                "Éventail : tes jeux en main, comme des cartes.",
                "Scène : des boîtiers en relief, avec leur reflet.",
                "Collage : un mur d'images de tailles différentes.",
                "Tu choisis dans Réglages > Apparence. Classique reste celle de départ.",
            ]),
        ],
    },
    Etape {
        version: "0.12.0",
        nom: Some("0.5"),
        date: "décembre 2026",
        blocs: &[
            ("Tes jeux", &[
                "La bibliothèque Steam complète est de retour : Steam avait changé le format de ses fichiers.",
                "W:Nouvelles boutiques : GOG, EA, Ubisoft, Battle.net, Xbox et Amazon.",
                "Collections : clic droit sur un jeu pour le ranger dans tes propres listes.",
                "W:Temps de jeu compté aussi hors Steam, pour les jeux lancés depuis Vrac.",
                "Vrac te dit à l'ouverture quels jeux ont été mis à jour.",
                "Réglages > Jeux : change leur ordre ou cache celles que tu veux.",
            ]),
            ("Choisir et lancer", &[
                "W:Manette Xbox, et plein écran avec de grandes pochettes (F11 ou bouton Menu).",
                "La recherche ignore les accents et comprend les initiales : « cs2 », « gta5 ».",
                "« Au hasard » choisit un jeu installé pour toi, et tu peux trier par taille.",
            ]),
            ("Amis Steam", &[
                "Qui est en ligne et à quoi il joue, sans clé d'API.",
                "Un bouton Jouer si tu as le même jeu, et des amis à épingler.",
                "Un message quand un ami lance un jeu.",
                "W:Si Vrac est réduit, ce message devient une notification de Windows.",
            ]),
            ("Plus solide", &[
                "Tes réglages ont une copie de secours.",
                "Vrac ne s'ouvre plus deux fois, et te prévient quand une nouvelle version existe.",
            ]),
        ],
    },
    Etape {
        version: "0.11.0",
        nom: None,
        date: "12 décembre 2026",
        blocs: &[("", &[
            "Lanceur s'appelle maintenant Vrac, avec un nouveau logo. Tes réglages sont repris.",
            "La flèche Rescanner fait un tour complet à chaque recherche.",
            "La flèche « installer » est lisible sur toutes les pochettes.",
        ])],
    },
    Etape {
        version: "0.10.0",
        nom: None,
        date: "11 décembre 2026",
        blocs: &[("", &[
            "Nouvelle présentation : barre d'icônes à gauche, onglets en pilules, dernier jeu lancé en grand.",
            "Amis Steam : avatars en haut à droite, liste et discussion en un clic.",
            "Fond transparent, animations courtes et 12 couleurs au choix, ou n'importe quelle autre.",
            "L'onglet Famille Steam est retiré : tous les jeux Steam sont dans l'onglet Steam.",
        ])],
    },
    Etape { version: "0.9.0", nom: None, date: "15 novembre 2026", blocs: &[("", &["Vrac marche aussi sous Linux et macOS.", "Le thème sombre est toujours appliqué."])] },
    Etape {
        version: "0.8.1",
        nom: None,
        date: "15 novembre 2026",
        blocs: &[("", &[
            "Ouverture beaucoup plus rapide.",
            "Un double-clic ne lance le jeu qu'une fois, et refermer un menu ne lance plus rien.",
            "Roblox se lance correctement.",
            "Échap et la frappe marchent après une recherche sans résultat.",
        ])],
    },
    Etape { version: "0.8.0", nom: None, date: "10 novembre 2026", blocs: &[("", &["Première version publique : Steam, Epic, temps de jeu, tri, clic droit et clavier."])] },
];

/// La fenêtre ouverte : les nouveautés depuis une ancienne version, ou tout l'historique.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Journal {
    /// Nombre de versions à montrer.
    Neuf(usize),
    Tout,
}

/// Combien de versions sont nouvelles pour cette personne ? Rien à la première installation.
/// Avant la 0.12, la version n'était pas notée : on part alors de la 0.11.
pub(crate) fn a_montrer(vue: &str, deja_installe: bool, liste: &[Etape]) -> Option<Journal> {
    let vue = numero(if vue.is_empty() { "0.11.0" } else { vue })?;
    let n = liste.iter().take_while(|e| numero(e.version) > Some(vue)).count();
    (deja_installe && n > 0).then_some(Journal::Neuf(n))
}

/// Le changement tel qu'on l'affiche, ou rien s'il ne concerne pas ce système.
pub(crate) fn pour_ici(t: &'static str, windows: bool) -> Option<&'static str> {
    match t.strip_prefix("W:") {
        Some(t) => windows.then_some(t),
        None => Some(t),
    }
}

/// « 0.12.0 » -> « 0.12 », « 0.8.1 » reste.
fn court(v: &str) -> &str {
    v.strip_suffix(".0").unwrap_or(v)
}

fn etape(ui: &mut egui::Ui, e: &Etape, avec_version: bool, accent: Color32) {
    if avec_version {
        ui.horizontal(|ui| {
            let titre = e.nom.map_or_else(|| format!("Vrac {}", court(e.version)), |n| lf!("Mise à jour {n}", "Update {n}"));
            ui.label(RichText::new(titre).font(FontId::new(17.0, gras())).color(Color32::WHITE));
            let detail = if e.nom.is_some() { format!("Vrac {}, {}", court(e.version), tr(e.date)) } else { tr(e.date).to_string() };
            ui.label(RichText::new(detail).color(DOUX));
        });
        ui.add_space(2.0);
    }
    for (titre, lignes) in e.blocs {
        let lignes: Vec<&'static str> = lignes.iter().filter_map(|t| pour_ici(t, cfg!(windows))).collect();
        if lignes.is_empty() {
            continue;
        }
        if !titre.is_empty() {
            ui.add_space(6.0);
            ui.label(RichText::new(tr(titre)).font(FontId::new(15.0, gras())).color(Color32::WHITE));
        }
        for t in lignes {
            ui.horizontal_top(|ui| {
                let (r, _) = ui.allocate_exact_size(Vec2::new(10.0, 18.0), Sense::hover());
                ui.painter().circle_filled(r.center(), 2.5, accent);
                ui.add(egui::Label::new(RichText::new(tr(t)).size(14.0).color(Color32::from_gray(215))).wrap());
            });
        }
    }
    ui.add_space(12.0);
}

impl App {
    /// La fenêtre « Quoi de neuf » ou l'historique. Vrai s'il faut enregistrer.
    pub(crate) fn fenetre_journal(&mut self, ctx: &egui::Context, accent: Color32) -> bool {
        let Some(j) = self.journal else { return false };
        let boutons = std::mem::take(&mut self.boutons);
        let touche = |k| ctx.input(|i| i.key_pressed(k));
        let libre = ctx.memory(|m| m.focused().is_none());
        let mut ferme = boutons.iter().any(|b| matches!(b, Bouton::A | Bouton::B)) || (libre && touche(egui::Key::Enter));
        let pas = |haut: bool, bouton: Bouton, k| if touche(k) || boutons.contains(&bouton) { if haut { 80.0 } else { -80.0 } } else { 0.0 };
        let defile: f32 = pas(true, Bouton::Haut, egui::Key::ArrowUp) + pas(false, Bouton::Bas, egui::Key::ArrowDown);
        let ecran = ctx.input(|i| i.viewport_rect());
        let cadre = egui::Frame::popup(&ctx.global_style()).inner_margin(24.0).corner_radius(14.0);
        let r = egui::Modal::new(egui::Id::unique("journal")).frame(cadre).show(ctx, |ui| {
            ui.set_width(540.0);
            let (titre, sous) = match j {
                Journal::Neuf(_) => (lf!("Quoi de neuf dans la mise à jour {}", "What's new in update {}", HISTORIQUE[0].nom.unwrap_or(court(HISTORIQUE[0].version))), ln("Vrac a été mis à jour. Tes réglages et tes favoris n'ont pas bougé.", "Vrac has been updated. Your settings and favourites are unchanged.")),
                Journal::Tout => (ln("Historique des mises à jour", "Update history").to_string(), ln("Tout ce qui a changé depuis la première version.", "Everything that changed since the first version.")),
            };
            ui.label(RichText::new(titre).font(FontId::new(24.0, gras())).color(Color32::WHITE));
            ui.label(RichText::new(sous).size(14.0).color(DOUX));
            ui.add_space(12.0);
            // Une position de défilement par vue : l'historique s'ouvre en haut.
            egui::ScrollArea::vertical().id_salt(("journal", j == Journal::Tout)).max_height((ecran.height() - 230.0).clamp(140.0, 620.0)).auto_shrink([false, true]).show(ui, |ui| {
                if defile != 0.0 {
                    ui.scroll_with_delta(Vec2::new(0.0, defile));
                }
                let n = if let Journal::Neuf(n) = j { n } else { HISTORIQUE.len() };
                for e in &HISTORIQUE[..n] {
                    etape(ui, e, n > 1, accent);
                }
            });
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                let t = if j == Journal::Tout { ln("Fermer", "Close") } else { ln("C'est parti", "Let's go") };
                let b = egui::Button::new(RichText::new(t).font(FontId::new(15.0, gras())).color(FOND)).fill(Color32::WHITE).corner_radius(19.0).min_size(Vec2::new(130.0, 38.0));
                ferme |= ui.add(b).clicked();
                if j != Journal::Tout {
                    ui.add_space(8.0);
                    if ui.link(RichText::new(ln("Voir tout l'historique", "See the full history")).size(14.0)).clicked() {
                        self.journal = Some(Journal::Tout);
                    }
                }
            });
        });
        ferme |= r.should_close();
        // Rien ne doit agir derrière la fenêtre.
        ctx.input_mut(|i| i.events.retain(|e| !matches!(e, egui::Event::Key { .. } | egui::Event::Text(_) | egui::Event::MouseWheel { .. })));
        if ferme {
            self.journal = None;
            self.st.version_vue = env!("CARGO_PKG_VERSION").into();
            return true;
        }
        false
    }
}
