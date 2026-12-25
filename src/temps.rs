//! Temps de jeu hors Steam. Au lancement d'un jeu, Vrac démarre une copie de lui-même sans fenêtre
//! (`--suivi`), qui regarde si le jeu tourne, note la durée, puis s'arrête avec lui. Vrac peut donc
//! se fermer pendant la partie. Un fichier par jeu : deux suivis ne s'écrasent jamais.
use crate::*;

/// Tous les combien on regarde les programmes ouverts.
const PAS: u64 = 10;
/// Attente du premier signe de vie du jeu (mise à jour, connexion…).
const ATTENTE: u64 = 15 * 60;
/// Un jeu qui se relance lui-même disparaît quelques secondes : ce n'est pas la fin de la partie.
const GRACE: u64 = 60;
const MINECRAFT: &str = "other:minecraft";

#[derive(Serialize, Deserialize, Default, Clone, PartialEq, Debug)]
#[serde(default)]
pub(crate) struct Temps {
    pub(crate) id: String,
    pub(crate) secondes: u64,
    pub(crate) dernier: u64,
}

fn dossier_temps() -> PathBuf {
    plat::config_dir().join("temps")
}

fn fichier(d: &Path, id: &str) -> PathBuf {
    // Deux identifiants proches ne doivent pas partager un fichier : le nom porte aussi une empreinte.
    let h = id.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3));
    let nom: String = id.chars().rev().take(40).collect::<Vec<_>>().into_iter().rev().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).collect();
    d.join(format!("{nom}_{h:016x}.json"))
}

pub(crate) fn temps_lus(d: &Path) -> HashMap<String, Temps> {
    fs::read_dir(d).into_iter().flatten().flatten().filter(|e| e.path().extension().is_some_and(|x| x == "json")).filter_map(|e| serde_json::from_slice::<Temps>(&fs::read(e.path()).ok()?).ok()).map(|t| (t.id.clone(), t)).collect()
}

pub(crate) fn ajoute_temps(games: &mut [Game]) {
    let lus = temps_lus(&dossier_temps());
    for g in games.iter_mut().filter(|g| g.store != Store::Steam) {
        if let Some(t) = lus.get(&g.id) {
            g.playtime = g.playtime.max((t.secondes / 60) as u32);
            g.last_played = g.last_played.max(t.dernier);
        }
    }
}

pub(crate) fn ajoute(d: &Path, id: &str, secondes: u64, quand: u64) {
    let f = fichier(d, id);
    let mut t: Temps = fs::read(&f).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
    (t.id, t.secondes, t.dernier) = (id.to_string(), t.secondes + secondes, quand);
    let _ = fs::create_dir_all(d);
    let tmp = f.with_extension("tmp");
    if fs::write(&tmp, serde_json::to_string(&t).unwrap_or_default()).is_ok() {
        let _ = fs::rename(&tmp, &f);
    }
}

/// Un dossier partagé par des programmes sans rapport : on n'y suit que le programme lui-même.
fn commun(d: &Path) -> bool {
    const NOMS: [&str; 18] = ["desktop", "bureau", "downloads", "téléchargements", "telechargements", "documents", "program files", "program files (x86)", "programs", "windows", "system32", "games", "jeux", "applications", "bin", "usr", "opt", "public"];
    let nom = d.file_name().map(|n| n.to_string_lossy().to_lowercase());
    nom.is_none_or(|n| NOMS.contains(&n.as_str())) || path_eq(d, &plat::home())
}
fn path_eq(a: &Path, b: &Path) -> bool {
    plat::path_key(a) == plat::path_key(b)
}

/// Ce qu'il faut surveiller : le dossier du jeu, ou son programme s'il est dans un dossier commun.
pub(crate) fn cible(g: &Game) -> Option<PathBuf> {
    match g.store {
        Store::Steam => None,
        _ if g.id == MINECRAFT => Some(PathBuf::from("minecraft")),
        Store::Other => {
            let p = PathBuf::from(&g.launch_url);
            let ext = p.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
            let p = match ext.as_str() {
                "lnk" => PathBuf::from(raccourci(&fs::read(&p).ok()?)?),
                "url" | "desktop" => return None,
                "app" => return Some(p),
                _ => p,
            };
            let d = p.parent()?.to_path_buf();
            p.is_file().then_some(if commun(&d) { p } else { d })
        }
        _ => g.dir.clone().filter(|d| !commun(d)),
    }
}

/// Ce programme ouvert fait-il partie du jeu ?
pub(crate) fn concerne(p: &Path, cible: &Path) -> bool {
    let cle = |p: &Path| plat::path_key(&plat::native_path(p));
    let (p, c) = (cle(p), cle(cible));
    if c == "minecraft" {
        // Le jeu Java tourne dans « java », rangé dans le dossier de Minecraft ; le lanceur seul ne compte pas.
        let nom = p.rsplit(['\\', '/']).next().unwrap_or("");
        return nom.starts_with("java") && (p.contains("minecraft") || p.contains("4297127d64ec6"));
    }
    p == c || p.strip_prefix(&c).is_some_and(|r| r.starts_with(['\\', '/']))
}

/// Le programme visé par un raccourci Windows (.lnk).
pub(crate) fn raccourci(b: &[u8]) -> Option<String> {
    let drapeaux = u32le(b, 0x14)?;
    if u32le(b, 0)? != 0x4c || drapeaux & 2 == 0 {
        return None;
    }
    let mut o = 0x4c;
    if drapeaux & 1 != 0 {
        o += 2 + u16::from_le_bytes(b.get(o..o + 2)?.try_into().ok()?) as usize;
    }
    if u32le(b, o + 4)? >= 0x24 {
        let debut = o + u32le(b, o + 28)? as usize;
        let t: Vec<u16> = b.get(debut..)?.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).take_while(|&c| c != 0).collect();
        return String::from_utf16(&t).ok().filter(|t| !t.is_empty());
    }
    let debut = o + u32le(b, o + 16)? as usize;
    let t: Vec<u8> = b.get(debut..)?.iter().copied().take_while(|&c| c != 0).collect();
    String::from_utf8(t).ok().filter(|t| !t.is_empty())
}

/// Démarre le suivi d'un jeu qu'on vient de lancer.
pub(crate) fn suis(g: &Game) {
    #[cfg(feature = "essais")]
    if std::env::var_os("VRAC_ESSAIS").is_some() {
        essais::note(&format!("suivre {} : {:?}", g.id, cible(g)));
        return;
    }
    if let (Some(c), Ok(moi)) = (cible(g), std::env::current_exe()) {
        let mut copie = Command::new(moi);
        if let Some(p) = plat::paquet() {
            copie.env(plat::PAQUET, p);
        }
        let _ = plat::quiet(copie.arg("--suivi").arg(&g.id).arg(c)).spawn();
    }
}

/// Le programme sans fenêtre : `vrac --suivi <identifiant> <dossier ou programme>`.
pub(crate) fn suivi(id: &str, cible: &Path) {
    let cle: String = fichier(Path::new(""), id).to_string_lossy().chars().filter(|c| c.is_ascii_alphanumeric()).collect();
    let Some(_seul) = plat::verrou(&format!("suivi_{cle}")) else { return };
    let d = dossier_temps();
    let (mut vu, mut absent, mut a_noter) = (false, 0, 0);
    let mut avant = std::time::Instant::now();
    loop {
        let ouvert = plat::programmes_ouverts().iter().any(|p| concerne(p, cible));
        // Après une mise en veille du PC, un tour dure des heures : il ne compte que pour deux tours.
        let dt = avant.elapsed().as_secs().min(2 * PAS);
        avant = std::time::Instant::now();
        if ouvert {
            a_noter += if vu && absent == 0 { dt } else { 0 };
            (vu, absent) = (true, 0);
        } else {
            absent += dt.max(1);
        }
        let fini = !ouvert && absent > if vu { GRACE } else { ATTENTE };
        if a_noter >= 60 || (a_noter > 0 && !ouvert) {
            ajoute(&d, id, a_noter, now());
            a_noter = 0;
        }
        if fini {
            return;
        }
        std::thread::sleep(std::time::Duration::from_secs(PAS));
    }
}
