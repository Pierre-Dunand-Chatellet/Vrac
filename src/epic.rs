use crate::*;

pub(crate) struct CatItem {
    pub(crate) title: String,
    pub(crate) ns: String,
    pub(crate) app: String,
    pub(crate) image: Option<String>,
    pub(crate) wide: Option<String>,
    pub(crate) logo: Option<String>,
}

pub(crate) fn epic_data() -> PathBuf {
    let c = plat::epic_candidates();
    c.iter().find(|p| p.join("Manifests").is_dir() || p.join("Catalog").is_dir()).or(c.first()).cloned().unwrap_or_default()
}

pub(crate) fn epic_catalog() -> HashMap<String, CatItem> {
    use base64::Engine;
    let Ok(raw) = fs::read(epic_data().join(r"Catalog\catcache.bin")) else { return HashMap::new() };
    let Ok(bytes) = base64::engine::general_purpose::STANDARD.decode(raw.iter().copied().filter(|c| !c.is_ascii_whitespace()).collect::<Vec<_>>()) else { return HashMap::new() };
    parse_catalog(&bytes)
}

pub(crate) fn parse_catalog(bytes: &[u8]) -> HashMap<String, CatItem> {
    let Ok(v) = serde_json::from_slice::<serde_json::Value>(bytes) else { return HashMap::new() };
    v.as_array().into_iter().flatten().filter_map(cat_item).collect()
}

/// Une fiche du catalogue, si c'est bien un jeu.
fn cat_item(e: &serde_json::Value) -> Option<(String, CatItem)> {
    let is_game = e["categories"].as_array().is_some_and(|a| a.iter().any(|c| c["path"] == "games"));
    let s = |x: &serde_json::Value| x.as_str().unwrap_or("").to_string();
    let imgs = e["keyImages"].as_array();
    let img = |t: &str| imgs.and_then(|a| a.iter().find(|k| k["type"] == t)).map(|k| s(&k["url"]));
    let item = CatItem {
        title: epic_title(&s(&e["title"])),
        ns: s(&e["namespace"]),
        app: s(&e["releaseInfo"][0]["appId"]),
        image: img("DieselGameBoxTall").or_else(|| img("DieselGameBox")),
        wide: img("DieselStoreFrontWide").or_else(|| img("OfferImageWide")).or_else(|| img("DieselGameBox")),
        logo: img("DieselGameBoxLogo"),
    };
    (is_game && !item.app.is_empty() && !item.title.contains("Public Testing")).then(|| (s(&e["id"]), item))
}

pub(crate) fn epic_art(c: &CatItem, app: &str) -> (Vec<Src>, Vec<Src>) {
    let hero = c.wide.clone().map(|u| Src::Url(u, format!("epic_{app}_hero.jpg"))).into_iter().collect();
    let logo = c.logo.clone().map(|u| Src::Url(u, format!("epic_{app}_logo.png"))).into_iter().collect();
    (hero, logo)
}

pub(crate) fn epic_title(t: &str) -> String {
    let c: Vec<char> = t.chars().filter(|c| !matches!(c, '®' | '™')).collect();
    let mut out = String::new();
    for (i, &ch) in c.iter().enumerate() {
        if ch == '?' && i > 0 && c[i - 1].is_alphanumeric() {
            match c.get(i + 1) {
                None | Some(' ' | ':' | ',') => continue,
                Some(n) if n.is_uppercase() => {
                    out.push(' ');
                    continue;
                }
                _ => {}
            }
        }
        out.push(ch);
    }
    out
}

pub(crate) fn epic_url(ns: &str, item: &str, app: &str, action: &str) -> String {
    format!("com.epicgames.launcher://apps/{ns}%3A{item}%3A{app}?action={action}&silent=true")
}

/// L'état actuel des installations. Le fichier est un journal : la dernière ligne d'un jeu dit où il en est.
pub(crate) fn installations(t: &str) -> Vec<serde_json::Value> {
    let mut v: Vec<serde_json::Value> = vec![];
    // Une ligne illisible est peut-être en train d'être écrite : les autres restent bonnes.
    for l in t.lines().filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok()).filter(|l| l["installationId"].is_string()) {
        v.retain(|x| x["installationId"] != l["installationId"]);
        if l["deleted"] != true {
            v.push(l);
        }
    }
    v
}

fn json(f: PathBuf) -> serde_json::Value {
    fs::read(f).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

/// Le compte connecté en dernier : celui dont la bibliothèque a été relue le plus récemment.
fn compte(d: &Path) -> PathBuf {
    let date = |p: &PathBuf| fs::metadata(p.join("library-cache.json")).and_then(|m| m.modified()).ok();
    fs::read_dir(d.join("cache/prod/account")).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| date(p).is_some()).max_by_key(date).unwrap_or_default()
}

/// Les jeux du nouveau lanceur Epic : installés, puis possédés mais pas installés.
pub(crate) fn scan_epic_neuf(d: &Path) -> Vec<Game> {
    let Ok(journal) = fs::read_to_string(d.join("installations.jsonl")) else { return vec![] };
    let fiches = json(d.join("cache/prod/catalog-cache.json"));
    let compte = compte(d);
    let s = |v: &serde_json::Value| v.as_str().unwrap_or("").to_string();

    let mut temps: HashMap<String, u32> = HashMap::new();
    for t in json(compte.join("playtime-cache.json"))["items"].as_array().into_iter().flatten() {
        temps.insert(s(&t["artifactId"]), (t["totalTime"].as_u64().unwrap_or(0) / 60) as u32);
    }
    let mut tailles: HashMap<String, u64> = HashMap::new();
    for t in json(d.join("cache/disk-size-cache.json"))["entries"].as_array().into_iter().flatten() {
        tailles.insert(s(&t["app_id"]["appName"]), t["bytes"].as_f64().unwrap_or(0.0) as u64);
    }
    // « espace:fiche:jeu » → date
    let mut dates: HashMap<String, u64> = HashMap::new();
    for (cle, date) in json(d.join("last-played.json")).as_object().into_iter().flat_map(|o| o.values()).filter_map(|v| v.as_object()).flatten() {
        let (app, date) = (cle.rsplit(':').next().unwrap_or("").to_string(), date_iso(date.as_str().unwrap_or("")));
        let vu = dates.entry(app).or_default();
        *vu = date.max(*vu);
    }

    let jeu = |ns: &str, item: &str, app: &str, titre: String| -> Option<Game> {
        // Une fiche connue qui n'est pas un jeu (moteur Unreal, extension) ne donne rien.
        let e = &fiches["items"][item]["item"];
        let fiche = cat_item(e).map(|(_, c)| c);
        if (e.is_object() && fiche.is_none()) || ns == "ue" || e["mainGameItem"].is_object() {
            return None;
        }
        let name = fiche.as_ref().map(|c| c.title.clone()).filter(|t| !t.is_empty()).unwrap_or(titre);
        let (hero, logo) = fiche.as_ref().map(|c| epic_art(c, app)).unwrap_or_default();
        (!app.is_empty() && !name.is_empty()).then(|| Game {
            id: format!("epic:{app}"),
            launch_url: epic_url(ns, item, app, "launch"),
            install_url: epic_url(ns, item, app, "install"),
            name,
            store: Store::Epic,
            covers: fiche.and_then(|c| c.image).map(|u| Src::Url(u, format!("epic_{app}.jpg"))).into_iter().collect(),
            hero,
            logo,
            playtime: temps.get(app).copied().unwrap_or(0),
            last_played: dates.get(app).copied().unwrap_or(0),
            ..Default::default()
        })
    };

    let mut out: Vec<Game> = vec![];
    for i in installations(&journal).iter().filter(|i| i["parentInstallationId"].is_null()) {
        let (app, dir) = (s(&i["artifactId"]), backslashes(Path::new(&s(&i["dir"]))));
        // Le lanceur garde la fiche des jeux repris de l'ancien, avec leur titre.
        let vieux = json(d.join("import-scan/v1-items").join(format!("{}.item", s(&i["installationId"]))));
        let titre = Some(epic_title(&s(&vieux["DisplayName"]))).filter(|t| !t.is_empty()).or_else(|| Some(dir.file_name()?.to_string_lossy().into_owned())).unwrap_or_default();
        let Some(mut g) = jeu(&s(&i["namespace"]), &s(&i["itemId"]), &app, titre) else { continue };
        let version = s(&i["version"]);
        // Pas « complete » : premier téléchargement, ou mise à jour en attente s'il y a déjà une version.
        let complet = i["complete"] == true;
        g.installed = complet || !version.is_empty();
        g.update = !complet && !version.is_empty();
        g.downloading = !g.installed;
        g.version = version;
        g.size = tailles.get(&app).copied().or_else(|| vieux["InstallSize"].as_u64()).unwrap_or(0);
        if !dir.as_os_str().is_empty() {
            g.covers.push(Src::Dir(dir.clone()));
            g.dir = Some(dir);
        }
        out.push(g);
    }
    for j in json(compte.join("library-cache.json"))["items"].as_array().into_iter().flatten().filter(|j| j["owned"] == true && j["recordType"] == "APPLICATION") {
        let a = &j["appId"];
        out.extend(jeu(&s(&a["namespaceId"]), &s(&a["itemId"]), &s(&a["appName"]), epic_title(&s(&j["title"]))));
    }
    let mut vus = HashSet::new();
    out.retain(|g| vus.insert(g.id.clone()));
    out
}

/// « 2026-12-11T21:53:36.837+00:00 » en secondes depuis 1970. Epic écrit toujours en temps universel.
pub(crate) fn date_iso(t: &str) -> u64 {
    let n: Vec<i64> = t.get(..19).unwrap_or("").split(['-', 'T', ':']).filter_map(|x| x.parse().ok()).collect();
    let &[a, m, j, h, min, sec] = n.as_slice() else { return 0 };
    let (a, m) = if m < 3 { (a - 1, m + 9) } else { (a, m - 3) };
    let jours = 365 * a + a / 4 - a / 100 + a / 400 + (153 * m + 2) / 5 + j - 719_469;
    (jours * 86400 + h * 3600 + min * 60 + sec).max(0) as u64
}

pub(crate) fn scan_epic() -> Vec<Game> {
    let mut out = scan_epic_neuf(&plat::epic_neuf());
    let neuf = !out.is_empty();
    let cat = epic_catalog();
    let mut seen: HashSet<String> = out.iter().filter_map(|g| Some(g.id.strip_prefix("epic:")?.to_string())).collect();
    for e in fs::read_dir(epic_data().join("Manifests")).into_iter().flatten().flatten() {
        if e.path().extension().is_none_or(|x| x != "item") {
            continue;
        }
        let Some(v) = fs::read_to_string(e.path()).ok().and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok()) else { continue };
        let s = |k: &str| v[k].as_str().unwrap_or("").to_string();
        let is_game = v["AppCategories"].as_array().is_none_or(|a| a.iter().any(|c| c == "games"));
        let (name, app, ns, item) = (s("DisplayName"), s("AppName"), s("CatalogNamespace"), s("CatalogItemId"));
        if !is_game || name.is_empty() || app.is_empty() || seen.contains(&app) {
            continue;
        }
        let dir = Some(backslashes(Path::new(&s("InstallLocation")))).filter(|d| !d.as_os_str().is_empty());
        let mut covers: Vec<Src> = cat.get(&item).and_then(|c| c.image.clone()).map(|u| Src::Url(u, format!("epic_{app}.jpg"))).into_iter().collect();
        covers.extend(dir.clone().map(Src::Dir));
        let (hero, logo) = cat.get(&item).map(|c| epic_art(c, &app)).unwrap_or_default();
        seen.insert(app.clone());
        out.push(Game {
            id: format!("epic:{app}"),
            launch_url: epic_url(&ns, &item, &app, "launch"),
            install_url: epic_url(&ns, &item, &app, "install"),
            name,
            store: Store::Epic,
            installed: true,
            version: s("AppVersionString"),
            covers,
            dir,
            size: v["InstallSize"].as_u64().unwrap_or(0),
            hero,
            logo,
            ..Default::default()
        });
    }
    // Le nouveau lanceur sait ce que le compte possède : mieux que ce catalogue.
    for (item, c) in cat.iter().filter(|_| !neuf) {
        if seen.contains(&c.app) {
            continue;
        }
        seen.insert(c.app.clone());
        out.push(Game {
            id: format!("epic:{}", c.app),
            launch_url: epic_url(&c.ns, item, &c.app, "launch"),
            install_url: epic_url(&c.ns, item, &c.app, "install"),
            name: c.title.clone(),
            store: Store::Epic,
            covers: c.image.clone().map(|u| Src::Url(u, format!("epic_{}.jpg", c.app))).into_iter().collect(),
            hero: epic_art(c, &c.app).0,
            logo: epic_art(c, &c.app).1,
            ..Default::default()
        });
    }
    let norm = |s: &str| s.chars().filter(|c| c.is_alphanumeric()).collect::<String>().to_lowercase();
    let mut titles = HashSet::new();
    out.retain(|g| titles.insert(norm(&g.name)));
    out
}
