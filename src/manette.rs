//! Manette Xbox (ou compatible XInput) sous Windows. Lue seulement quand Vrac est au premier plan :
//! rien ne tourne pendant une partie.
#![cfg_attr(not(windows), allow(dead_code))]
use crate::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Bouton {
    Haut,
    Bas,
    Gauche,
    Droite,
    A,
    B,
    X,
    Y,
    Lb,
    Rb,
    Menu,
}

/// Une manette est branchée : le plein écran montre ses boutons plutôt que les touches du clavier.
pub(crate) static MANETTE: AtomicBool = AtomicBool::new(false);

impl Bouton {
    /// La touche du clavier qui fait la même chose, s'il y en a une.
    pub(crate) fn touche(self) -> Option<egui::Key> {
        Some(match self {
            Bouton::Haut => egui::Key::ArrowUp,
            Bouton::Bas => egui::Key::ArrowDown,
            Bouton::Gauche => egui::Key::ArrowLeft,
            Bouton::Droite => egui::Key::ArrowRight,
            Bouton::A => egui::Key::Enter,
            Bouton::B => egui::Key::Escape,
            _ => return None,
        })
    }
}

/// Croix ou stick gauche, puis A, B, X, Y et les gâchettes hautes.
pub(crate) fn appuyes(masque: u16, x: i16, y: i16) -> Vec<Bouton> {
    const SEUIL: i16 = 16_000;
    let b = |bit: u16| masque & bit != 0;
    [
        (b(0x0001) || y > SEUIL, Bouton::Haut),
        (b(0x0002) || y < -SEUIL, Bouton::Bas),
        (b(0x0004) || x < -SEUIL, Bouton::Gauche),
        (b(0x0008) || x > SEUIL, Bouton::Droite),
        (b(0x1000), Bouton::A),
        (b(0x2000), Bouton::B),
        (b(0x4000), Bouton::X),
        (b(0x8000), Bouton::Y),
        (b(0x0100), Bouton::Lb),
        (b(0x0200), Bouton::Rb),
        (b(0x0010), Bouton::Menu),
    ]
    .into_iter()
    .filter(|(on, _)| *on)
    .map(|(_, b)| b)
    .collect()
}

/// Un appui compte une fois ; une direction tenue se répète après 0,35 s, puis toutes les 0,11 s.
#[derive(Default)]
pub(crate) struct Repetition {
    tenus: Vec<(Bouton, f64)>,
}
impl Repetition {
    pub(crate) fn nouveaux(&mut self, bas: &[Bouton], t: f64) -> Vec<Bouton> {
        self.tenus.retain(|(b, _)| bas.contains(b));
        let mut out = vec![];
        for &b in bas {
            let direction = matches!(b, Bouton::Haut | Bouton::Bas | Bouton::Gauche | Bouton::Droite);
            match self.tenus.iter_mut().find(|(c, _)| *c == b) {
                None => {
                    self.tenus.push((b, t + 0.35));
                    out.push(b);
                }
                Some((_, suite)) if direction && t >= *suite => {
                    *suite = t + 0.11;
                    out.push(b);
                }
                Some(_) => {}
            }
        }
        out
    }
}

pub(crate) fn spawn_manette(ctx: egui::Context) -> mpsc::Receiver<Bouton> {
    let (tx, rx) = mpsc::channel();
    #[cfg(windows)]
    std::thread::spawn(move || {
        let Some(lire) = plat::xinput() else { return };
        let (t0, mut rep, mut ignore) = (std::time::Instant::now(), Repetition::default(), true);
        loop {
            if VEILLE.load(Relaxed) != 0 {
                ignore = true;
                std::thread::sleep(std::time::Duration::from_millis(250));
                continue;
            }
            let Some((masque, x, y)) = (0..4).find_map(&lire) else {
                if !cfg!(feature = "essais") && MANETTE.swap(false, Relaxed) {
                    ctx.request_repaint();
                }
                std::thread::sleep(std::time::Duration::from_secs(2));
                continue;
            };
            if !MANETTE.swap(true, Relaxed) {
                ctx.request_repaint();
            }
            let bas = appuyes(masque, x, y);
            let nouveaux = rep.nouveaux(&bas, t0.elapsed().as_secs_f64());
            // Un bouton encore tenu en revenant d'un jeu ne doit rien lancer.
            ignore &= !bas.is_empty();
            if !ignore && !nouveaux.is_empty() {
                for b in nouveaux {
                    if tx.send(b).is_err() {
                        return;
                    }
                }
                ctx.request_repaint();
            }
            std::thread::sleep(std::time::Duration::from_millis(16));
        }
    });
    #[cfg(not(windows))]
    let _ = (tx, ctx);
    rx
}
