//! GOG, EA et Ubisoft Connect : jeux installés, lus dans le registre de Windows.
#![cfg_attr(not(windows), allow(dead_code))]
use crate::*;

#[cfg(windows)]
pub(crate) fn scan_boutiques() -> Vec<Game> {
    use winreg::{enums::*, RegKey};
    let ouvre = |vue: u32| RegKey::predef(HKEY_LOCAL_MACHINE).open_subkey_with_flags("SOFTWARE", KEY_READ | vue).ok();
    let vues: Vec<RegKey> = [KEY_WOW64_32KEY, KEY_WOW64_64KEY].into_iter().filter_map(ouvre).chain(RegKey::predef(HKEY_CURRENT_USER).open_subkey("SOFTWARE")).collect();
    scan_registre(&vues)
}
#[cfg(not(windows))]
pub(crate) fn scan_boutiques() -> Vec<Game> {
    vec![]
}

#[cfg(windows)]
fn cles(racine: &winreg::RegKey, chemin: &str) -> Vec<(String, winreg::RegKey)> {
    let Ok(k) = racine.open_subkey(chemin) else { return vec![] };
    k.enum_keys().flatten().filter_map(|n| k.open_subkey(&n).ok().map(|s| (n, s))).collect()
}

#[cfg(windows)]
pub(crate) fn scan_registre(vues: &[winreg::RegKey]) -> Vec<Game> {
    let txt = |k: &winreg::RegKey, n: &str| k.get_value::<String, _>(n).unwrap_or_default().trim().to_string();
    let mut out: Vec<Game> = vec![];
    for v in vues {
        for (id, k) in cles(v, r"GOG.com\Games") {
            // `dependsOn` rempli : une extension, pas un jeu.
            if txt(&k, "dependsOn").is_empty() {
                out.extend(gog(&id, &txt(&k, "gameName"), &txt(&k, "path"), &txt(&k, "exe")));
            }
        }
        let desinstall = cles(v, r"Microsoft\Windows\CurrentVersion\Uninstall");
        for (id, k) in cles(v, r"Ubisoft\Launcher\Installs") {
            let cle = format!("Uplay Install {id}");
            let nom = vues.iter().find_map(|v| v.open_subkey(format!(r"Microsoft\Windows\CurrentVersion\Uninstall\{cle}")).ok()).map(|k| txt(&k, "DisplayName")).unwrap_or_default();
            out.extend(ubisoft(&id, &nom, &txt(&k, "InstallDir")));
        }
        for (nom, k) in cles(v, "EA Games").into_iter().chain(cles(v, "Electronic Arts")) {
            out.extend(ea(&nom, &txt(&k, "Install Dir")));
        }
        for (_, k) in desinstall {
            out.extend(ea(&txt(&k, "DisplayName"), &txt(&k, "InstallLocation")));
        }
    }
    let mut vus = HashSet::new();
    out.retain(|g| vus.insert((g.store as u8, g.dir.as_deref().map(plat::path_key))));
    out
}

/// Un dossier qui existe et qui n'appartient pas à Steam (ces jeux-là sont déjà dans l'onglet Steam).
fn dossier(p: &str) -> Option<PathBuf> {
    let d = backslashes(Path::new(p.trim().trim_matches('"')));
    (!p.trim().is_empty() && d.is_dir() && !d.to_string_lossy().to_lowercase().contains("steamapps")).then_some(d)
}

fn nom_ou_dossier(nom: &str, d: &Path) -> String {
    if nom.is_empty() { d.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default() } else { nom.replace(['™', '®'], "") }
}

fn gog(id: &str, nom: &str, chemin: &str, exe: &str) -> Option<Game> {
    let dir = dossier(chemin)?;
    let exe = Some(backslashes(Path::new(exe))).filter(|e| e.is_file())?;
    let api = |chemin, suffixe: &str| Src::Json(format!("https://api.gog.com/v2/games/{id}"), chemin, format!("gog_{id}{suffixe}.jpg"));
    let numero = id.chars().all(|c| c.is_ascii_digit());
    let mut covers: Vec<Src> = if numero { vec![api("/_links/boxArtImage/href", "")] } else { vec![] };
    covers.push(Src::Dir(dir.clone()));
    Some(Game {
        id: format!("gog:{id}"),
        name: nom_ou_dossier(nom, &dir),
        store: Store::Gog,
        installed: true,
        launch_url: exe.to_string_lossy().into_owned(),
        covers,
        hero: if numero { vec![api("/_links/galaxyBackgroundImage/href", "_hero")] } else { vec![] },
        dir: Some(dir),
        ..Default::default()
    })
}

fn ubisoft(id: &str, nom: &str, chemin: &str) -> Option<Game> {
    let dir = dossier(chemin)?;
    Some(Game { id: format!("ubisoft:{id}"), name: nom_ou_dossier(nom, &dir), store: Store::Ubisoft, installed: true, launch_url: format!("uplay://launch/{id}/0"), covers: vec![Src::Dir(dir.clone())], dir: Some(dir), ..Default::default() })
}

fn ea(nom: &str, chemin: &str) -> Option<Game> {
    let dir = dossier(chemin)?;
    let xml = fs::read(dir.join("__Installer").join("installerdata.xml")).ok()?;
    let (id, exe) = installerdata(&String::from_utf8_lossy(&xml));
    let id = id?;
    let exe = exe.map(|e| backslashes(&dir.join(e))).filter(|e| e.is_file());
    let launch_url = exe.map_or_else(|| format!("origin2://game/launch?offerIds={id}"), |e| e.to_string_lossy().into_owned());
    Some(Game { id: format!("ea:{id}"), name: nom_ou_dossier(nom, &dir), store: Store::Ea, installed: true, launch_url, covers: vec![Src::Dir(dir.clone())], dir: Some(dir), ..Default::default() })
}

/// (numéro du jeu, programme relatif au dossier) d'un `installerdata.xml` d'EA.
pub(crate) fn installerdata(xml: &str) -> (Option<String>, Option<String>) {
    let balises = |nom: &str| -> Vec<String> {
        let (a, b) = (format!("<{nom}>"), format!("</{nom}>"));
        xml.split(&a).skip(1).filter_map(|s| s.split(&b).next()).map(|s| s.trim().to_string()).collect()
    };
    let id = balises("contentID").into_iter().find(|i| !i.is_empty() && i.chars().all(|c| c.is_ascii_alphanumeric() || ".-_".contains(c)));
    // « [HKEY_LOCAL_MACHINE\SOFTWARE\…\Install Dir]jeu.exe »
    let exe = balises("filePath").into_iter().map(|p| p.rsplit(']').next().unwrap_or("").trim_start_matches(['\\', '/']).to_string()).find(|p| p.to_lowercase().ends_with(".exe") && !p.to_lowercase().contains("trial") && !p.contains(".."));
    (id, exe)
}
