//! GOG, EA, Ubisoft Connect, Battle.net, Xbox et Amazon : jeux installés, lus sur ce PC (registre
//! de Windows, fichiers des jeux Xbox, base locale d'Amazon Games).
#![cfg_attr(not(windows), allow(dead_code))]
use crate::*;

#[cfg(windows)]
pub(crate) fn scan_boutiques() -> Vec<Game> {
    use winreg::{enums::*, RegKey};
    let ouvre = |vue: u32| RegKey::predef(HKEY_LOCAL_MACHINE).open_subkey_with_flags("SOFTWARE", KEY_READ | vue).ok();
    let vues: Vec<RegKey> = [KEY_WOW64_32KEY, KEY_WOW64_64KEY].into_iter().filter_map(ouvre).chain(RegKey::predef(HKEY_CURRENT_USER).open_subkey("SOFTWARE")).collect();
    let mut g = scan_registre(&vues);
    g.extend(scan_xbox());
    g.extend(plat::amazon_installes().into_iter().filter_map(|(id, nom, d)| amazon(&id, &nom, &d)));
    g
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
    let programmes: Vec<(String, winreg::RegKey)> = vues.iter().flat_map(|v| cles(v, r"Microsoft\Windows\CurrentVersion\Uninstall")).collect();
    let client = programmes.iter().find(|(_, k)| uid_blizzard(&txt(k, "UninstallString")).is_some_and(|u| u == "battle.net")).map(|(_, k)| Path::new(&txt(k, "InstallLocation")).join("Battle.net.exe")).filter(|p| p.is_file());
    if let Some(client) = client {
        for (_, k) in &programmes {
            if let Some(uid) = uid_blizzard(&txt(k, "UninstallString")).filter(|u| u != "battle.net") {
                out.extend(battlenet(&uid, &txt(k, "DisplayName"), &txt(k, "InstallLocation"), &client).map(|g| Game { version: txt(k, "DisplayVersion"), ..g }));
            }
        }
    }
    for v in vues {
        for (id, k) in cles(v, r"GOG.com\Games") {
            // `dependsOn` rempli : une extension, pas un jeu.
            if txt(&k, "dependsOn").is_empty() {
                out.extend(gog(&id, &txt(&k, "gameName"), &txt(&k, "path"), &txt(&k, "exe")).map(|g| Game { version: txt(&k, "ver"), ..g }));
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

/// Le nom interne d'un jeu Blizzard, dans sa commande de désinstallation : `… Battle.net … --uid=prometheus …`.
pub(crate) fn uid_blizzard(commande: &str) -> Option<String> {
    let c = commande.to_lowercase();
    let uid = c.contains("battle.net").then(|| c.split("uid=").nth(1))??;
    let uid: String = uid.chars().take_while(|c| c.is_ascii_alphanumeric() || "._-".contains(*c)).collect();
    (!uid.is_empty()).then_some(uid)
}

/// Le code que Battle.net attend pour lancer un jeu (liste relevée dans l'extension Battle.net de Playnite).
fn code_blizzard(uid: &str) -> Option<&'static str> {
    const CODES: [(&str, &str); 27] = [
        ("wow", "WoW"), ("diablo3", "D3"), ("s2", "S2"), ("s1", "S1"), ("hs_beta", "WTCG"), ("heroes", "Hero"), ("prometheus", "Pro"),
        ("viper", "VIPR"), ("odin", "ODIN"), ("w3", "W3"), ("lazarus", "LAZR"), ("zeus", "ZEUS"), ("wlby", "WLBY"), ("osi", "OSI"),
        ("rtro", "RTRO"), ("fore", "FORE"), ("anbs", "ANBS"), ("auks", "AUKS"), ("fen", "Fen"), ("w1r", "W1R"), ("w2r", "W2R"),
        ("gryphon", "GRY"), ("aris", "ARIS"), ("scorpio", "SCOR"), ("arkansas", "ARK"), ("libra", "LBRA"), ("pinta", "PNTA"),
    ];
    CODES.iter().find(|c| c.0 == uid).map(|c| c.1)
}

fn battlenet(uid: &str, nom: &str, chemin: &str, client: &Path) -> Option<Game> {
    let dir = dossier(chemin)?;
    // Jeu inconnu de la liste : Battle.net s'ouvre sur sa page, il reste à cliquer sur Jouer.
    let args = code_blizzard(uid).map_or_else(|| format!("--game={uid}"), |c| format!("--exec=\"launch {c}\""));
    Some(Game { id: format!("battlenet:{uid}"), name: nom_ou_dossier(nom, &dir), store: Store::BattleNet, installed: true, launch_url: format!("{}{}{args}", client.display(), plat::ARGS), covers: vec![Src::Dir(dir.clone())], dir: Some(dir), ..Default::default() })
}

fn amazon(id: &str, nom: &str, chemin: &str) -> Option<Game> {
    let dir = dossier(chemin)?;
    let propre = !id.is_empty() && id.chars().all(|c| c.is_ascii_alphanumeric() || ".-_".contains(c));
    propre.then(|| Game { id: format!("amazon:{id}"), name: nom_ou_dossier(nom, &dir), store: Store::Amazon, installed: true, launch_url: format!("amazon-games://play/{id}"), covers: vec![Src::Dir(dir.clone())], dir: Some(dir), ..Default::default() })
}

/// Les jeux du Microsoft Store et du Game Pass : les applications installées qui ont un `MicrosoftGame.config`.
#[cfg(windows)]
fn scan_xbox() -> Vec<Game> {
    use winreg::{enums::HKEY_CURRENT_USER, RegKey};
    const PAQUETS: &str = r"Software\Classes\Local Settings\Software\Microsoft\Windows\CurrentVersion\AppModel\Repository\Packages";
    let mut g: Vec<Game> = cles(&RegKey::predef(HKEY_CURRENT_USER), PAQUETS).iter().filter_map(|(nom, k)| xbox(nom, Path::new(&k.get_value::<String, _>("PackageRootFolder").ok()?))).collect();
    // Pendant une mise à jour, deux versions du même jeu peuvent être là.
    let mut vus = HashSet::new();
    g.retain(|g| vus.insert(g.id.clone()));
    g
}

/// « Editeur.Jeu_1.2.3.0_x64__8wekyb3d8bbwe » -> « Editeur.Jeu_8wekyb3d8bbwe ».
pub(crate) fn famille(paquet: &str) -> Option<String> {
    let (nom, reste) = paquet.split_once('_')?;
    Some(format!("{nom}_{}", reste.rsplit_once('_')?.1))
}

pub(crate) fn xbox(paquet: &str, dir: &Path) -> Option<Game> {
    let famille = famille(paquet)?;
    // Le lanceur de Minecraft est déjà dans « Autres ».
    if famille.starts_with("Microsoft.4297127D64EC6_") {
        return None;
    }
    let config = sans_commentaires(&fs::read_to_string(dir.join("MicrosoftGame.config")).ok()?);
    let manifeste = sans_commentaires(&fs::read_to_string(dir.join("AppxManifest.xml")).ok()?);
    let app = attribut(&manifeste, "<Application ", "Id")?;
    let nom = [attribut(&config, "<ShellVisuals", "DefaultDisplayName"), balise_xml(&manifeste, "DisplayName")].into_iter().flatten().find(|n| !n.starts_with("ms-resource") && !n.is_empty())?;
    let numero = balise_xml(&config, "StoreId").filter(|s| s.chars().all(|c| c.is_ascii_alphanumeric()) && !s.is_empty());
    let api = |role, suffixe: &str| numero.iter().map(|n| Src::Json(format!("https://displaycatalog.mp.microsoft.com/v7.0/products?bigIds={n}&market=FR&languages=fr-FR"), role, format!("xbox_{n}{suffixe}.jpg"))).collect::<Vec<_>>();
    let mut covers = api("?Poster", "");
    covers.extend(["Square480x480Logo", "Square150x150Logo"].iter().filter_map(|a| attribut(&config, "<ShellVisuals", a)).filter(|f| !f.contains("..")).map(|f| Src::File(dir.join(f))));
    Some(Game {
        id: format!("xbox:{famille}"),
        name: nom,
        store: Store::Xbox,
        installed: true,
        version: paquet.split('_').nth(1).unwrap_or("").to_string(),
        launch_url: format!(r"shell:AppsFolder\{famille}!{app}"),
        covers,
        hero: api("?SuperHeroArt", "_hero"),
        dir: Some(dir.to_path_buf()),
        ..Default::default()
    })
}

fn sans_commentaires(xml: &str) -> String {
    let mut m = xml.split("<!--");
    let premier = m.next().unwrap_or("").to_string();
    m.fold(premier, |a, s| a + s.split_once("-->").map_or("", |s| s.1))
}
fn balise_xml(xml: &str, nom: &str) -> Option<String> {
    let s = xml.split_once(&format!("<{nom}>"))?.1;
    Some(texte_xml(s.split_once("</")?.0))
}
fn attribut(xml: &str, balise: &str, nom: &str) -> Option<String> {
    let s = xml.split_once(balise)?.1;
    // L'espace devant évite de prendre « XId » pour « Id ».
    let s = s.split_once('>')?.0.replace(['\n', '\r', '\t'], " ");
    let s = format!(" {s}");
    let v = s.split_once(&format!(" {nom}=\""))?.1;
    Some(texte_xml(v.split_once('"')?.0))
}
fn texte_xml(s: &str) -> String {
    s.trim().replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&apos;", "'").replace("&amp;", "&").replace(['™', '®'], "")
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
