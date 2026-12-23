use crate::*;

pub(crate) fn setup_lines() -> Vec<(bool, String)> {
    let mut v = vec![];
    match steam_root() {
        Some(r) => {
            let (id, name) = steam_user(&r).unwrap_or_default();
            v.push((true, lf!("Steam trouvé : {}", "Steam found: {}", backslashes(&r).display())));
            v.push((!id.is_empty(), if id.is_empty() { ln("Aucun compte Steam connecté (ouvre Steam et connecte-toi)", "No Steam account signed in (open Steam and sign in)").to_string() } else { lf!("Compte Steam : {}", "Steam account: {}", if name.is_empty() { &id } else { &name }) }));
            if LIBRARY_UNREADABLE.load(Relaxed) {
                v.push((false, ln("Bibliothèque Steam illisible : seuls les jeux installés sont listés", "Steam library unreadable: only installed games are listed").to_string()));
            }
        }
        None => v.push((false, ln("Steam introuvable", "Steam not found").to_string())),
    }
    if !cfg!(all(unix, not(target_os = "macos"))) {
        let epic = epic_data().join("Manifests").exists() || plat::epic_neuf().join("installations.jsonl").exists();
        v.push((epic, if epic { ln("Epic Games Launcher trouvé", "Epic Games Launcher found") } else { ln("Epic Games Launcher introuvable", "Epic Games Launcher not found") }.to_string()));
    }
    v
}

pub(crate) fn scan_other(custom: &[(String, String)]) -> Vec<Game> {
    let other = |id: String, name: &str, target: String, dir: Option<PathBuf>| Game {
        id,
        name: name.to_string(),
        store: Store::Other,
        installed: true,
        launch_url: target,
        dir,
        ..Default::default()
    };
    let mut out = vec![];
    for (id, name, target) in plat::autres_jeux() {
        let dir = Path::new(&target).parent().filter(|_| !target.starts_with("shell:")).map(Path::to_path_buf);
        out.push(other(id.into(), name, target, dir));
    }
    for (name, path) in custom {
        out.push(other(format!("other:{path}"), name, path.clone(), Path::new(path).parent().map(Path::to_path_buf)));
    }
    out
}

pub(crate) fn scan_all(custom: &[(String, String)]) -> Vec<Game> {
    let mut g = scan_steam();
    g.extend(scan_epic());
    g.extend(scan_boutiques());
    g.extend(scan_other(custom));
    ajoute_temps(&mut g);
    g
}

pub(crate) fn open_url(url: &str) {
    plat::open(url);
}

pub(crate) fn pick_file(what: Pick, tx: mpsc::Sender<(Pick, String)>, ctx: egui::Context) {
    std::thread::spawn(move || {
        match plat::choose_file(matches!(what, Pick::Cover(_))) {
            Ok(Some(path)) => drop(tx.send((what, path))),
            Ok(None) => return,
            Err(message) => drop(tx.send((Pick::Message, message))),
        }
        ctx.request_repaint();
    });
}
pub(crate) enum Pick {
    Cover(String),
    AddGame,
    Message,
}
pub(crate) fn custom_cover(id: &str) -> PathBuf {
    let safe: String = id.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).collect();
    plat::cache_dir().join("covers").join(format!("custom_{safe}"))
}
