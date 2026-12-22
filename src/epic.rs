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
    let mut out = HashMap::new();
    let Ok(v) = serde_json::from_slice::<serde_json::Value>(bytes) else { return out };
    for e in v.as_array().into_iter().flatten() {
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
        if is_game && !item.app.is_empty() && !item.title.contains("Public Testing") {
            out.insert(s(&e["id"]), item);
        }
    }
    out
}

pub(crate) fn epic_art(c: &CatItem, app: &str) -> (Vec<Src>, Vec<Src>) {
    let hero = c.wide.clone().map(|u| Src::Url(u, format!("epic_{app}_hero.jpg"))).into_iter().collect();
    let logo = c.logo.clone().map(|u| Src::Url(u, format!("epic_{app}_logo.png"))).into_iter().collect();
    (hero, logo)
}

pub(crate) fn epic_title(t: &str) -> String {
    let c: Vec<char> = t.chars().collect();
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

pub(crate) fn scan_epic() -> Vec<Game> {
    let cat = epic_catalog();
    let mut out = vec![];
    let mut seen = HashSet::new();
    for e in fs::read_dir(epic_data().join("Manifests")).into_iter().flatten().flatten() {
        if e.path().extension().is_none_or(|x| x != "item") {
            continue;
        }
        let Some(v) = fs::read_to_string(e.path()).ok().and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok()) else { continue };
        let s = |k: &str| v[k].as_str().unwrap_or("").to_string();
        let is_game = v["AppCategories"].as_array().is_none_or(|a| a.iter().any(|c| c == "games"));
        let (name, app, ns, item) = (s("DisplayName"), s("AppName"), s("CatalogNamespace"), s("CatalogItemId"));
        if !is_game || name.is_empty() || app.is_empty() {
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
    for (item, c) in &cat {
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
