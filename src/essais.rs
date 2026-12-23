//! Seulement avec `--features essais` : pilote l'appli depuis un fichier de commandes, sans toucher
//! à la vraie souris ni au clavier, et n'ouvre aucun jeu. Jamais dans les versions publiées.
use crate::*;
use std::collections::VecDeque;

#[derive(Default)]
pub(crate) struct Essais {
    file: VecDeque<String>,
    attente: u32,
    pub(crate) boutons: Vec<Bouton>,
    /// Messages à montrer : « ami Nom;Jeu », « maj Jeu;Jeu », « attente Jeu », « rate Titre;Texte ».
    pub(crate) annonces: Vec<String>,
}

fn dossier() -> Option<PathBuf> {
    std::env::var_os("VRAC_ESSAIS").map(PathBuf::from)
}

pub(crate) fn note(quoi: &str) {
    use std::io::Write;
    if let Some(mut f) = dossier().and_then(|d| fs::OpenOptions::new().create(true).append(true).open(d.join("journal.txt")).ok()) {
        let _ = writeln!(f, "{quoi}");
    }
}

impl Essais {
    pub(crate) fn avance(&mut self, ctx: &egui::Context, raw: &mut egui::RawInput) {
        let Some(d) = dossier() else { return };
        if self.attente > 0 {
            self.attente -= 1;
            return;
        }
        if self.file.is_empty() {
            let f = d.join("commandes.txt");
            if let Ok(t) = fs::read_to_string(&f) {
                let _ = fs::remove_file(&f);
                self.file = t.lines().map(str::to_string).collect();
            }
        }
        let Some(l) = self.file.pop_front() else { return };
        let mots: Vec<&str> = l.split(' ').collect();
        let pos = || egui::pos2(mots[1].parse().unwrap_or(0.0), mots[2].parse().unwrap_or(0.0));
        let bouton = |pos, button, pressed| egui::Event::PointerButton { pos, button, pressed, modifiers: Default::default() };
        match mots[0] {
            "souris" => raw.events.push(egui::Event::PointerMoved(pos())),
            "clic" | "clicdroit" => {
                raw.events.push(egui::Event::PointerMoved(pos()));
                self.file.push_front(l.replacen("clic", "appuie", 1));
            }
            "appuie" | "appuiedroit" => {
                raw.events.push(bouton(pos(), if mots[0] == "appuie" { egui::PointerButton::Primary } else { egui::PointerButton::Secondary }, true));
                self.file.push_front(l.replacen("appuie", "lache", 1));
            }
            "lache" | "lachedroit" => raw.events.push(bouton(pos(), if mots[0] == "lache" { egui::PointerButton::Primary } else { egui::PointerButton::Secondary }, false)),
            "molette" => raw.events.push(egui::Event::MouseWheel { unit: egui::MouseWheelUnit::Point, delta: Vec2::new(0.0, mots[1].parse().unwrap_or(0.0)), phase: egui::TouchPhase::Move, source: egui::MouseWheelSource::Unknown, modifiers: Default::default() }),
            "texte" => raw.events.push(egui::Event::Text(l[6..].to_string())),
            "touche" => {
                if let Some(key) = egui::Key::from_name(mots[1]) {
                    raw.events.extend([true, false].map(|pressed| egui::Event::Key { key, physical_key: None, pressed, repeat: false, modifiers: Default::default() }));
                }
            }
            "bouton" => self.boutons.extend(match mots[1] {
                "haut" => Some(Bouton::Haut),
                "bas" => Some(Bouton::Bas),
                "gauche" => Some(Bouton::Gauche),
                "droite" => Some(Bouton::Droite),
                "A" => Some(Bouton::A),
                "B" => Some(Bouton::B),
                "X" => Some(Bouton::X),
                "Y" => Some(Bouton::Y),
                "LB" => Some(Bouton::Lb),
                "RB" => Some(Bouton::Rb),
                "menu" => Some(Bouton::Menu),
                _ => None,
            }),
            "annonce" => self.annonces.push(l[8..].to_string()),
            "manette" => MANETTE.store(mots[1] == "oui", Relaxed),
            "attends" => self.attente = mots[1].parse().unwrap_or(1),
            "photo" => {
                let p = l[6..].to_string();
                self.attente = 20;
                ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::ScreenshotCallback::new(move |image| {
                    let [w, h] = image.resolution();
                    let octets: Vec<u8> = image.pixels().iter().flat_map(|c| [c.r(), c.g(), c.b(), 255]).collect();
                    let _ = image::save_buffer(&p, &octets, w as u32, h as u32, image::ColorType::Rgba8);
                    note(&format!("photo {p}"));
                })));
            }
            "reduit" => ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true)),
            "ferme" => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            _ => note(&format!("commande inconnue : {l}")),
        }
    }
}
