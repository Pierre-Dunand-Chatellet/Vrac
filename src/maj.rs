//! Mettre Vrac à jour depuis Vrac : télécharger la nouvelle version sur GitHub, la vérifier, prendre la place
//! de l'ancienne, puis se relancer. À la moindre anomalie, le programme en place n'est pas touché.
//! Sous macOS (une application est un dossier signé), on ouvre seulement la page de téléchargement.
use crate::*;
use sha2::{Digest, Sha256};
use std::{io::Read, process::Stdio, time::Duration};

/// Celle du Microsoft Store est mise à jour par le Store, jamais par Vrac.
pub(crate) fn possible() -> bool {
    cfg!(any(windows, target_os = "linux")) && plat::paquet().is_none()
}
/// Le nouveau programme attend que l'ancien soit fermé.
pub(crate) const RELANCE: &str = "--apres-maj";
const DEPOT: &str = "https://github.com/Pierre-Dunand-Chatellet/Vrac/releases/download/";
const API: &str = "https://api.github.com/repos/Pierre-Dunand-Chatellet/Vrac/releases/tags/";
const ARCHIVE: &str = if cfg!(windows) { "Vrac-windows.zip" } else { "Vrac-linux-x86_64.tar.gz" };
const PROGRAMME: &str = if cfg!(windows) { "Vrac.exe" } else { "Vrac" };
const TROP_GROS: u64 = 80_000_000;

pub(crate) enum Avance {
    /// Part téléchargée, de 0 à 1.
    Recu(f32),
    Installee,
    Ratee(String),
}

/// Une mise à jour en cours. `seule` : lancée sans clic, elle ne montre rien avant d'être finie.
pub(crate) struct Maj {
    pub(crate) version: String,
    pub(crate) recu: f32,
    pub(crate) seule: bool,
    pub(crate) rx: mpsc::Receiver<Avance>,
}

#[derive(Debug, PartialEq)]
pub(crate) struct Fichier {
    pub(crate) url: String,
    pub(crate) taille: u64,
    pub(crate) sha256: String,
}

/// Le fichier de ce système dans la réponse de GitHub. Une adresse hors du dépôt ou une empreinte absente : rien.
pub(crate) fn fichier(release: &serde_json::Value, nom: &str, depot: &str) -> Option<Fichier> {
    let a = release["assets"].as_array()?.iter().find(|a| a["name"] == nom)?;
    let url = a["browser_download_url"].as_str().filter(|u| u.starts_with(depot) && !u.contains(['"', '\n', '\\']))?;
    let sha256 = a["digest"].as_str()?.strip_prefix("sha256:").filter(|h| h.len() == 64 && h.bytes().all(|c| c.is_ascii_hexdigit()))?;
    let taille = a["size"].as_u64().filter(|t| (1..TROP_GROS).contains(t))?;
    Some(Fichier { url: url.into(), taille, sha256: sha256.to_lowercase() })
}

pub(crate) fn empreinte(f: &Path) -> std::io::Result<String> {
    let mut lu = fs::File::open(f)?;
    let mut h = Sha256::new();
    let mut bloc = [0; 65536];
    loop {
        match lu.read(&mut bloc)? {
            0 => break,
            n => h.update(&bloc[..n]),
        }
    }
    Ok(h.finalize().iter().map(|o| format!("{o:02x}")).collect())
}

fn voisin(exe: &Path, suffixe: &str) -> PathBuf {
    let mut nom = exe.file_name().unwrap_or_default().to_os_string();
    nom.push(suffixe);
    exe.with_file_name(nom)
}

/// Met `neuf` à la place de `exe`. Windows refuse d'effacer un programme ouvert, mais accepte de le renommer.
pub(crate) fn remplace(exe: &Path, neuf: &Path) -> std::io::Result<()> {
    let (pret, ancien) = (voisin(exe, ".nouveau"), voisin(exe, &format!(".ancien-{}", std::process::id())));
    // Copié d'abord à côté : l'échange n'est ensuite que deux renommages dans le même dossier.
    let r = fs::copy(neuf, &pret).and_then(|_| fs::rename(exe, &ancien)).and_then(|_| {
        fs::rename(&pret, exe).inspect_err(|_| {
            let _ = fs::rename(&ancien, exe);
        })
    });
    if r.is_err() {
        let _ = fs::remove_file(&pret);
    }
    r
}

/// Les restes d'une mise à jour. Un ancien programme encore ouvert (suivi d'une partie) partira la fois d'après.
pub(crate) fn nettoie(exe: &Path) {
    let (Some(nom), Some(d)) = (exe.file_name().map(|n| n.to_string_lossy().into_owned()), exe.parent()) else { return };
    for f in fs::read_dir(d).into_iter().flatten().flatten() {
        let n = f.file_name().to_string_lossy().into_owned();
        if n.strip_prefix(&nom).is_some_and(|r| r == ".nouveau" || r.strip_prefix(".ancien-").is_some_and(|p| !p.is_empty() && p.bytes().all(|c| c.is_ascii_digit()))) {
            let _ = fs::remove_file(f.path());
        }
    }
}

fn attend(c: &mut std::process::Child, secondes: u64, mut fait: impl FnMut()) -> bool {
    let fin = std::time::Instant::now() + Duration::from_secs(secondes);
    loop {
        match c.try_wait() {
            Ok(Some(s)) => return s.success(),
            Ok(None) if std::time::Instant::now() < fin => {}
            _ => {
                let _ = c.kill();
                let _ = c.wait();
                return false;
            }
        }
        fait();
        std::thread::sleep(Duration::from_millis(100));
    }
}

fn sources() -> (String, String) {
    #[cfg(feature = "essais")]
    if let Ok(s) = std::env::var("VRAC_SOURCE") {
        return (format!("{s}/api/"), format!("{s}/"));
    }
    (API.into(), DEPOT.into())
}

fn installe(version: &str, exe: &Path, dossier: &Path, recu: impl Fn(f32)) -> Result<(), String> {
    let droits = voisin(exe, ".nouveau");
    fs::write(&droits, b"").map_err(|_| ln("Vrac n'a pas le droit d'écrire dans son dossier.", "Vrac isn't allowed to write to its own folder.").to_string())?;
    let _ = fs::remove_file(&droits);
    let _ = fs::remove_dir_all(dossier);
    fs::create_dir_all(dossier).map_err(|e| e.to_string())?;

    let (api, depot) = sources();
    let v: serde_json::Value = curl_get(&format!("{api}v{version}")).ok().and_then(|t| serde_json::from_str(&t).ok()).ok_or(ln("GitHub ne répond pas.", "GitHub isn't responding."))?;
    let f = fichier(&v, ARCHIVE, &depot).ok_or(ln("Pas encore prête pour ton système.", "Not ready for your system yet."))?;
    let archive = dossier.join(ARCHIVE);
    let https = if depot.starts_with("https:") { "=https" } else { "=http" };
    let max = f.taille.to_string();
    let mut c = plat::quiet(Command::new(plat::curl()).args(["-s", "-f", "-L", "--proto", https, "--proto-redir", https, "-m", "600", "--max-filesize", &max, "-o"]).arg(&archive).arg(&f.url))
        .stdin(Stdio::null())
        .spawn()
        .map_err(|_| ln("curl introuvable.", "curl not found."))?;
    if !attend(&mut c, 620, || recu(fs::metadata(&archive).map_or(0.0, |m| m.len() as f32 / f.taille as f32).min(1.0))) {
        return Err(ln("Le téléchargement s'est arrêté.", "The download stopped.").into());
    }
    if empreinte(&archive).ok() != Some(f.sha256) {
        return Err(ln("Le fichier reçu est abîmé.", "The downloaded file is damaged.").into());
    }

    // Windows 10 et 11 ont leur propre tar, qui ouvre aussi les .zip.
    let tar = if cfg!(windows) { PathBuf::from(std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into())).join(r"System32\tar.exe") } else { "tar".into() };
    let ouvert = plat::quiet(Command::new(tar).arg("-xf").arg(&archive).arg("-C").arg(dossier).arg(PROGRAMME)).stdin(Stdio::null()).stderr(Stdio::null()).status();
    let neuf = dossier.join(PROGRAMME);
    if !ouvert.is_ok_and(|s| s.success()) || !neuf.is_file() {
        return Err(ln("Le fichier reçu ne s'ouvre pas.", "The downloaded file won't open.").into());
    }
    // Il doit démarrer ici, et être bien la version annoncée.
    let mut c = plat::quiet(Command::new(&neuf).arg("--version")).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().map_err(|_| ln("La nouvelle version ne démarre pas sur ce PC.", "The new version doesn't start on this PC."))?;
    let bon = attend(&mut c, 15, || {});
    let mut dit = String::new();
    let _ = c.stdout.take().map(|mut s| s.read_to_string(&mut dit));
    if !bon || dit.trim() != version {
        return Err(ln("La nouvelle version ne démarre pas sur ce PC.", "The new version doesn't start on this PC.").into());
    }
    remplace(exe, &neuf).map_err(|_| ln("Impossible de remplacer l'ancien programme.", "The old program couldn't be replaced.").to_string())
}

fn programme() -> Option<PathBuf> {
    // Linux ajoute « (deleted) » au nom d'un programme déjà remplacé : on garde le nom du départ.
    static MOI: std::sync::OnceLock<Option<PathBuf>> = std::sync::OnceLock::new();
    MOI.get_or_init(|| std::env::current_exe().ok()).clone()
}

/// Au démarrage : retient où est Vrac et efface les restes de la dernière mise à jour.
pub(crate) fn au_demarrage() {
    if let Some(moi) = programme().filter(|_| possible()) {
        nettoie(&moi);
    }
}

impl App {
    pub(crate) fn mets_a_jour(&mut self, ctx: &egui::Context, version: String, seule: bool) {
        if !possible() {
            open_url(DERNIERE);
            return;
        }
        if let Some(m) = &mut self.maj {
            // Cliquée pendant qu'elle se faisait toute seule : on la montre.
            if !seule && m.seule {
                m.seule = false;
                self.annonce(carte_maj(&version));
            }
            return;
        }
        let (tx, rx) = mpsc::channel();
        let (v, ctx) = (version.clone(), ctx.clone());
        std::thread::spawn(move || {
            let dit = |a| {
                let _ = tx.send(a);
                ctx.request_repaint();
            };
            let dossier = plat::cache_dir().join("maj");
            let fin = programme().ok_or(ln("Le programme de Vrac est introuvable.", "Vrac's program file can't be found.").to_string()).and_then(|moi| installe(&v, &moi, &dossier, |r| dit(Avance::Recu(r))));
            let _ = fs::remove_dir_all(&dossier);
            dit(fin.map_or_else(Avance::Ratee, |_| Avance::Installee));
        });
        if !seule {
            self.annonce(carte_maj(&version));
        }
        self.maj = Some(Maj { version, recu: 0.0, seule, rx });
    }

    pub(crate) fn suit_maj(&mut self, ctx: &egui::Context) {
        let Some(m) = &mut self.maj else { return };
        let mut fin = None;
        for a in m.rx.try_iter() {
            match a {
                Avance::Recu(r) => m.recu = r,
                a => fin = Some(a),
            }
        }
        let Some(fin) = fin else { return };
        let m = self.maj.take().unwrap();
        self.messages.retain(|x| !x.progres);
        match fin {
            Avance::Installee => {
                self.version = None;
                if m.seule {
                    let c = Message::new(Image::Signe(signe_fait, EN_JEU), lf!("Vrac {} est installée", "Vrac {} is installed", m.version), ln("Relance Vrac pour en profiter.", "Restart Vrac to use it."));
                    self.annonce(Message { duree: 15.0, ..c }.bouton(ln("Relancer", "Restart"), Geste::Relancer));
                } else {
                    self.relance(ctx);
                }
            }
            Avance::Ratee(e) => {
                // Toute seule : elle réessaiera au prochain démarrage, la carte habituelle suffit.
                if m.seule {
                    self.annonce_version(m.version);
                } else {
                    let c = Message::new(Image::Signe(signe_alerte, rgb(0xdc2626)), ln("Mise à jour ratée", "Update failed"), e);
                    self.annonce(Message { duree: 20.0, ..c }.bouton(ln("Voir GitHub", "Open GitHub"), Geste::Page));
                }
            }
            Avance::Recu(_) => {}
        }
    }

    pub(crate) fn relance(&mut self, ctx: &egui::Context) {
        save_state(&self.st);
        if programme().is_some_and(|moi| Command::new(moi).arg(RELANCE).spawn().is_ok()) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        } else {
            self.rate(ln("Vrac ne s'est pas relancé", "Vrac didn't restart"), ln("La mise à jour est installée : ferme Vrac et rouvre-le.", "The update is installed: close Vrac and open it again."));
        }
    }
}

fn carte_maj(version: &str) -> Message {
    let m = Message::new(Image::Signe(draw_download_plein, Color32::WHITE), lf!("Mise à jour vers la {version}", "Updating to {version}"), "");
    Message { duree: f64::INFINITY, progres: true, ..m }
}
