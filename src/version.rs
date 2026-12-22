//! Y a-t-il une version plus récente ? Une seule demande à GitHub, au démarrage, sans rien envoyer d'autre.
use crate::*;

pub(crate) const DERNIERE: &str = "https://github.com/Pierre-Dunand-Chatellet/Vrac/releases/latest";

/// « v0.12.0 », « 0.12 » : comparables entre elles.
pub(crate) fn numero(v: &str) -> Option<[u32; 3]> {
    let mut n = [0; 3];
    let mut morceaux = v.trim().trim_start_matches('v').split('.');
    for (i, c) in n.iter_mut().enumerate() {
        match morceaux.next() {
            Some(m) => *c = m.parse().ok()?,
            None if i > 0 => {}
            None => return None,
        }
    }
    morceaux.next().is_none().then_some(n)
}

/// L'adresse vers laquelle GitHub renvoie donne le numéro : `…/releases/tag/v0.12.0`.
pub(crate) fn plus_recente(adresse: &str, ici: &str) -> Option<String> {
    let v = adresse.trim().rsplit_once("/releases/tag/")?.1;
    (numero(v)? > numero(ici)?).then(|| v.trim_start_matches('v').to_string())
}

pub(crate) fn spawn_version(ctx: egui::Context) -> mpsc::Receiver<String> {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let nul = if cfg!(windows) { "NUL" } else { "/dev/null" };
        let adresse = std::env::var("VRAC_VERSION").unwrap_or_else(|_| {
            let out = plat::quiet(Command::new(plat::curl()).args(["-s", "-m", "10", "-o", nul, "-w", "%{redirect_url}", DERNIERE])).output();
            out.map(|o| String::from_utf8_lossy(&o.stdout).into_owned()).unwrap_or_default()
        });
        if let Some(v) = plus_recente(&adresse, env!("CARGO_PKG_VERSION")) {
            let _ = tx.send(v);
            ctx.request_repaint();
        }
    });
    rx
}
