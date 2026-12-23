use crate::*;

pub(crate) enum V {
    S(String),
    N(i64),
    M(Vec<(String, V)>),
}
impl V {
    pub(crate) fn get(&self, k: &str) -> Option<&V> {
        match self {
            V::M(m) => m.iter().find(|(a, _)| a == k).map(|(_, v)| v),
            _ => None,
        }
    }
    pub(crate) fn s(&self) -> Option<&str> {
        if let V::S(s) = self { Some(s) } else { None }
    }
    pub(crate) fn n(&self) -> Option<i64> {
        if let V::N(n) = self { Some(*n) } else { None }
    }
}
pub(crate) fn u32le(b: &[u8], o: usize) -> Option<u32> {
    Some(u32::from_le_bytes(b.get(o..o + 4)?.try_into().ok()?))
}
pub(crate) fn cstr(b: &[u8], o: &mut usize) -> Option<String> {
    let e = b.get(*o..)?.iter().position(|&c| c == 0)?;
    let s = String::from_utf8_lossy(&b[*o..*o + e]).into_owned();
    *o += e + 1;
    Some(s)
}
pub(crate) fn kv(b: &[u8], o: &mut usize, st: Option<&[String]>) -> Option<V> {
    let mut m = vec![];
    loop {
        let t = *b.get(*o)?;
        *o += 1;
        if t == 8 {
            return Some(V::M(m));
        }
        let key = match st {
            Some(st) => {
                let i = u32le(b, *o)? as usize;
                *o += 4;
                st.get(i)?.clone()
            }
            None => cstr(b, o)?,
        };
        let v = match t {
            0 => kv(b, o, st)?,
            1 => V::S(cstr(b, o)?),
            2 | 3 | 4 | 6 => {
                let v = u32le(b, *o)? as i32;
                *o += 4;
                V::N(v as i64)
            }
            5 => {
                while !(*b.get(*o)? == 0 && *b.get(*o + 1)? == 0) {
                    *o += 2;
                }
                *o += 2;
                V::N(0)
            }
            7 | 10 => {
                let v = u64::from_le_bytes(b.get(*o..*o + 8)?.try_into().ok()?);
                *o += 8;
                V::N(v as i64)
            }
            _ => return None,
        };
        m.push((key, v));
    }
}

/// Ce que Steam sait d'un jeu : son nom et le chemin de ses images (pochette, grande image, logo).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Fiche {
    pub(crate) id: u32,
    pub(crate) name: String,
    /// En dernier : la grande image en 3840 × 1240, quand elle existe.
    pub(crate) images: [Option<String>; 4],
}

fn fiche(id: u32, r: &V) -> Option<Fiche> {
    let c = r.get("appinfo").unwrap_or(r).get("common")?;
    if !c.get("type").and_then(V::s)?.eq_ignore_ascii_case("game") {
        return None;
    }
    let img = |k: &str, taille: &str| {
        let i = c.get("library_assets_full")?.get(k)?.get(taille)?;
        i.get(ln("french", "english")).or_else(|| i.get("english"))?.s().filter(|s| !s.contains("..")).map(str::to_string)
    };
    Some(Fiche { id, name: c.get("name")?.s()?.to_string(), images: [img("library_capsule", "image"), img("library_hero", "image"), img("library_logo", "image"), img("library_hero", "image2x")] })
}

/// Les jeux du compte. Depuis décembre 2026, Steam range ses fiches dans `appcache/appinfo/appinfo_00..ff.vdf` ;
/// avant, dans le seul fichier `appcache/appinfo.vdf`.
pub(crate) fn steam_owned(root: &Path) -> Vec<Fiche> {
    let lis = || {
        let owned = owned_ids(&fs::read(root.join("appcache/packageinfo.vdf")).ok()?)?;
        let mut parts: Vec<PathBuf> = fs::read_dir(root.join("appcache/appinfo")).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "vdf")).collect();
        parts.sort();
        let mut out = if parts.is_empty() {
            fiches_v29(&fs::read(root.join("appcache/appinfo.vdf")).ok()?, &owned)?
        } else {
            // Steam réécrit ces fichiers pendant qu'il tourne : un morceau illisible ne doit pas cacher les autres.
            // Lus à plusieurs : la première ouverture de 256 fichiers prend plus de 2 s un par un.
            let owned = &owned;
            let lis_lot = |lot: &[PathBuf]| lot.iter().filter_map(|p| fiches_v42(&fs::read(p).ok()?, owned)).collect::<Vec<_>>();
            let lus: Vec<_> = std::thread::scope(|s| {
                let fils: Vec<_> = parts.chunks(parts.len().div_ceil(8)).map(|lot| s.spawn(move || lis_lot(lot))).collect();
                fils.into_iter().flat_map(|f| f.join().unwrap_or_default()).collect()
            });
            if lus.is_empty() {
                return None;
            }
            lus.into_iter().flatten().collect()
        };
        out.sort_by_key(|f| f.id);
        Some(out)
    };
    let r = lis();
    LIBRARY_UNREADABLE.store(r.is_none(), Relaxed);
    r.unwrap_or_default()
}

pub(crate) fn fiches_v29(a: &[u8], owned: &HashSet<u32>) -> Option<Vec<Fiche>> {
    if u32le(a, 0)? != 0x0756_4429 {
        return None;
    }
    let st_off = u64::from_le_bytes(a.get(8..16)?.try_into().ok()?) as usize;
    let st = chaines(a, st_off.checked_add(4)?, u32le(a, st_off)? as usize)?;
    let mut out = vec![];
    let mut o = 16;
    loop {
        let id = u32le(a, o)?;
        if id == 0 {
            return Some(out);
        }
        let size = u32le(a, o + 4)? as usize;
        let body = a.get(o + 8..o + 8 + size)?;
        if owned.contains(&id) {
            out.extend(kv(body, &mut 60, Some(&st)).and_then(|r| fiche(id, &r)));
        }
        o += 8 + size;
    }
}

/// En-tête de 44 octets, index (appid, décalage, taille, longueur du reste, reste), noms des clés,
/// puis les données : une empreinte SHA-1 (20 octets) et le contenu de chaque fiche.
pub(crate) fn fiches_v42(b: &[u8], owned: &HashSet<u32>) -> Option<Vec<Fiche>> {
    if u32le(b, 0)? != 0x0756_442A {
        return None;
    }
    let (n, index, nb, longueur) = (u32le(b, 16)?, u32le(b, 20)? as usize, u32le(b, 24)? as usize, u32le(b, 28)? as usize);
    let table = 44 + index;
    let st = chaines(b, table, nb)?;
    let data = b.get(table + longueur..)?;
    let (mut o, mut out) = (44, vec![]);
    for _ in 0..n {
        let (id, debut, taille, reste) = (u32le(b, o)?, u32le(b, o + 4)? as usize, u32le(b, o + 8)? as usize, u32le(b, o + 12)? as usize);
        o += 16 + reste;
        if owned.contains(&id) {
            let corps = data.get(debut + 20..debut + taille);
            out.extend(corps.and_then(|c| kv(c, &mut 0, Some(&st))).and_then(|r| fiche(id, &r)));
        }
    }
    Some(out)
}

fn chaines(b: &[u8], mut o: usize, n: usize) -> Option<Vec<String>> {
    let mut st = Vec::with_capacity(n.min(b.len()));
    for _ in 0..n {
        st.push(cstr(b, &mut o)?);
    }
    Some(st)
}

pub(crate) fn owned_ids(q: &[u8]) -> Option<HashSet<u32>> {
    let mut owned = HashSet::new();
    let mut o = 8;
    loop {
        let pid = u32le(q, o)?;
        if pid == u32::MAX {
            return Some(owned);
        }
        o += 4 + 20 + 4 + 8;
        let d = kv(q, &mut o, None)?;
        if let Some(V::M(ids)) = d.get(&pid.to_string()).unwrap_or(&d).get("appids") {
            owned.extend(ids.iter().filter_map(|(_, v)| v.n()).map(|n| n as u32));
        }
    }
}

/// `StateFlags` d'un manifeste : (jouable, mise à jour en attente). C'est une somme de drapeaux :
/// 4 installé, 2 mise à jour demandée, 64 en cours d'exécution, 256/512/1024 mise à jour en cours ou en pause.
pub(crate) fn etat(flags: u32) -> (bool, bool) {
    let installe = flags & 4 != 0;
    (installe, installe && flags & (2 | 256 | 512 | 1024) != 0)
}

pub(crate) fn quoted(line: &str) -> Vec<String> {
    let (mut out, mut cur, mut inside, mut esc) = (vec![], String::new(), false, false);
    for c in line.chars() {
        if !inside {
            inside = c == '"';
        } else if esc {
            cur.push(match c {
                'n' => '\n',
                't' => '\t',
                c => c,
            });
            esc = false;
        } else if c == '\\' {
            esc = true;
        } else if c == '"' {
            inside = false;
            out.push(std::mem::take(&mut cur));
        } else {
            cur.push(c);
        }
    }
    out
}

pub(crate) fn backslashes(p: &Path) -> PathBuf {
    plat::native_path(p)
}

pub(crate) fn steam_root() -> Option<PathBuf> {
    if let Some(p) = std::env::var_os("VRAC_STEAM").or_else(|| std::env::var_os("LANCEUR_STEAM")) {
        return Some(PathBuf::from(p)).filter(|p| p.exists());
    }
    plat::steam_default()
}

pub(crate) fn cache_file(root: &Path, id: &str, name: &str) -> Option<PathBuf> {
    let cache = root.join("appcache").join("librarycache");
    let flat = cache.join(format!("{id}_{name}"));
    if flat.exists() {
        return Some(flat);
    }
    for e in fs::read_dir(cache.join(id)).into_iter().flatten().flatten() {
        let p = e.path();
        let f = if p.is_dir() { p.join(name) } else { p };
        if f.file_name().is_some_and(|n| n == name) && f.exists() {
            return Some(f);
        }
    }
    None
}

pub(crate) fn folder_image(dir: &Path) -> Option<PathBuf> {
    let hints = ["cover", "poster", "key_art", "keyart", "splash", "banner", "box", "logo", "icon"];
    let mut best: Option<(u64, PathBuf)> = None;
    let mut stack = vec![(dir.to_path_buf(), 0)];
    while let Some((d, depth)) = stack.pop() {
        for e in fs::read_dir(&d).into_iter().flatten().flatten() {
            if e.file_type().is_ok_and(|t| t.is_dir()) {
                if depth < 2 {
                    stack.push((e.path(), depth + 1));
                }
                continue;
            }
            let n = e.file_name().to_string_lossy().to_lowercase();
            if !(n.ends_with(".jpg") || n.ends_with(".jpeg") || n.ends_with(".png")) || !hints.iter().any(|h| n.contains(h)) {
                continue;
            }
            let len = e.metadata().map(|m| m.len()).unwrap_or(0);
            if (8_000..8_000_000).contains(&len) && best.as_ref().is_none_or(|b| len > b.0) {
                best = Some((len, e.path()));
            }
        }
    }
    best.map(|b| b.1)
}

fn cdn(id: &str, f: &str) -> String {
    format!("https://shared.steamstatic.com/store_item_assets/steam/apps/{id}/{f}")
}

/// L'image citée par la fiche du jeu, sinon l'ancien nom, le même pour tous les jeux.
fn du_cdn(id: &str, img: Option<&String>, ancien: &str, nom: &str) -> Vec<Src> {
    let ext = ancien.rsplit('.').next().unwrap_or("jpg");
    let mut v: Vec<Src> = img.filter(|i| *i != ancien).map(|i| Src::Url(cdn(id, i), format!("steam_{id}_{nom}2.{ext}"))).into_iter().collect();
    v.push(Src::Url(cdn(id, ancien), format!("steam_{id}_{nom}.{ext}")));
    v
}

/// (pochette, grande image, logo, grande image deux fois plus fine)
pub(crate) fn steam_images(root: &Path, id: &str, dir: Option<&Path>, images: &[Option<String>; 4]) -> [Vec<Src>; 4] {
    let cache = |n: &'static str| Src::Cache(root.to_path_buf(), id.to_string(), n);
    let mut hero = vec![cache("library_hero.jpg")];
    hero.extend(du_cdn(id, images[1].as_ref(), "library_hero.jpg", "hero"));
    let mut logo = vec![cache("logo.png")];
    logo.extend(du_cdn(id, images[2].as_ref(), "logo.png", "logo"));
    let mut v = vec![cache("library_600x900.jpg"), cache("library_capsule.jpg")];
    v.extend(du_cdn(id, images[0].as_ref(), "library_600x900.jpg", "p"));
    v.extend(dir.map(|d| Src::Dir(d.to_path_buf())));
    v.extend([cache("header.jpg"), cache("library_header.jpg")]);
    v.push(Src::Url(cdn(id, "header.jpg"), format!("steam_{id}_h.jpg")));
    v.extend(hero.iter().cloned());
    let affiche = images[3].iter().map(|i| Src::Url(cdn(id, i), format!("steam_{id}_affiche.jpg"))).collect();
    [v, hero, logo, affiche]
}

pub(crate) fn steam_user(root: &Path) -> Option<(String, String)> {
    parse_users(&String::from_utf8_lossy(&fs::read(root.join("config/loginusers.vdf")).ok()?))
}
pub(crate) fn parse_users(t: &str) -> Option<(String, String)> {
    let mut users: Vec<(String, String, bool)> = vec![];
    for q in t.lines().map(quoted) {
        if q.len() == 1 && q[0].len() == 17 && q[0].chars().all(|c| c.is_ascii_digit()) {
            users.push((q[0].clone(), String::new(), false));
        } else if let (Some(u), 2) = (users.last_mut(), q.len()) {
            match q[0].as_str() {
                "PersonaName" => u.1 = q[1].clone(),
                "MostRecent" => u.2 = q[1] == "1",
                _ => {}
            }
        }
    }
    let i = users.iter().position(|u| u.2).unwrap_or(0);
    users.into_iter().nth(i).map(|u| (u.0, u.1))
}
pub(crate) fn steam_id(root: &Path) -> Option<String> {
    steam_user(root).map(|u| u.0)
}

pub(crate) fn user_dirs(root: &Path) -> Vec<PathBuf> {
    let base = root.join("userdata");
    let mine = steam_id(root).and_then(|s| s.parse::<u64>().ok()).map(|n| base.join(n.saturating_sub(76_561_197_960_265_728).to_string())).filter(|p| p.exists());
    mine.map(|p| vec![p]).unwrap_or_else(|| fs::read_dir(&base).into_iter().flatten().flatten().map(|e| e.path()).collect())
}

pub(crate) fn steam_profile() -> (String, Option<PathBuf>) {
    let Some(root) = steam_root() else { return (String::new(), None) };
    let (id, name) = steam_user(&root).unwrap_or_default();
    let avatar = Some(root.join("config/avatarcache").join(format!("{id}.png"))).filter(|p| !id.is_empty() && p.exists());
    (name, avatar)
}

pub(crate) fn steam_playtime(root: &Path) -> HashMap<String, (u32, u64)> {
    let mut out = HashMap::new();
    for u in user_dirs(root) {
        if let Ok(b) = fs::read(u.join("config/localconfig.vdf")) {
            parse_playtime(&String::from_utf8_lossy(&b), &mut out);
        }
    }
    out
}
pub(crate) fn parse_playtime(t: &str, out: &mut HashMap<String, (u32, u64)>) {
    let (mut stack, mut last): (Vec<String>, String) = (vec![], String::new());
    for l in t.lines() {
        let s = l.trim();
        if s == "{" {
            stack.push(std::mem::take(&mut last));
        } else if s == "}" {
            stack.pop();
        } else {
            let q = quoted(s);
            let n = stack.len();
            if q.len() == 1 {
                last = q[0].clone();
            } else if q.len() == 2 && n >= 2 && stack[n - 2].eq_ignore_ascii_case("apps") && (q[0] == "Playtime" || q[0] == "LastPlayed") {
                let e = out.entry(stack[n - 1].clone()).or_insert((0, 0));
                if q[0] == "Playtime" {
                    e.0 = e.0.max(q[1].parse().unwrap_or(0));
                } else {
                    e.1 = e.1.max(q[1].parse().unwrap_or(0));
                }
            }
        }
    }
}
pub(crate) fn scan_steam() -> Vec<Game> {
    let Some(root) = steam_root() else { return vec![] };
    let played = steam_playtime(&root);
    let fiches = steam_owned(&root);
    let aucune = [None, None, None, None];
    let mut libs = vec![];
    if let Ok(t) = fs::read_to_string(root.join("steamapps/libraryfolders.vdf")) {
        for l in t.lines() {
            let q = quoted(l);
            if q.len() == 2 && q[0] == "path" {
                libs.push(backslashes(Path::new(&q[1])));
            }
        }
    }
    libs.push(backslashes(&root));
    let mut seen = HashSet::new();
    libs.retain(|l| seen.insert(plat::path_key(l)));
    let mut out: HashMap<String, Game> = HashMap::new();
    for lib in libs {
        let Ok(rd) = fs::read_dir(lib.join("steamapps")) else { continue };
        for e in rd.flatten() {
            let n = e.file_name().to_string_lossy().to_string();
            if !(n.starts_with("appmanifest_") && n.ends_with(".acf")) {
                continue;
            }
            let Ok(t) = fs::read_to_string(e.path()) else { continue };
            let (mut id, mut name, mut last, mut dir) = (String::new(), String::new(), 0u64, String::new());
            let mut flags = 4u32;
            let mut size = 0u64;
            let mut version = String::new();
            for l in t.lines() {
                let q = quoted(l);
                if q.len() == 2 {
                    match q[0].as_str() {
                        "StateFlags" => flags = q[1].parse().unwrap_or(4),
                        "buildid" => version = q[1].clone(),
                        "SizeOnDisk" => size = q[1].parse().unwrap_or(0),
                        "appid" => id = q[1].clone(),
                        "name" => name = q[1].clone(),
                        "installdir" => dir = q[1].clone(),
                        "LastPlayed" => last = q[1].parse().unwrap_or(0),
                        _ => {}
                    }
                }
            }
            let skip = ["Steamworks Common", "Proton", "Steam Linux Runtime", "Redistributable"];
            if id.is_empty() || name.is_empty() || skip.iter().any(|s| name.contains(s)) {
                continue;
            }
            let folder = lib.join("steamapps").join("common").join(&dir);
            let (pt, lp) = played.get(&id).copied().unwrap_or((0, 0));
            let images = id.parse().ok().and_then(|n: u32| fiches.iter().find(|f| f.id == n)).map_or(&aucune, |f| &f.images);
            let [covers, hero, logo, affiche] = steam_images(&root, &id, Some(&folder), images);
            let (installed, update) = etat(flags);
            out.insert(
                format!("steam:{id}"),
                Game {
                    id: format!("steam:{id}"),
                    covers,
                    hero,
                    logo,
                    affiche,
                    launch_url: format!("steam://rungameid/{id}"),
                    install_url: format!("steam://install/{id}"),
                    name,
                    store: Store::Steam,
                    installed,
                    update,
                    version,
                    downloading: !installed,
                    last_played: last.max(lp),
                    playtime: pt,
                    dir: Some(folder),
                    size,
                },
            );
        }
    }
    let skip = ["Test Server", "Dedicated Server", "Playtest", "SDK"];
    for Fiche { id: aid, name, images } in fiches {
        let key = format!("steam:{aid}");
        if aid == 480 || out.contains_key(&key) || skip.iter().any(|s| name.contains(s)) {
            continue;
        }
        let id = aid.to_string();
        let (pt, lp) = played.get(&id).copied().unwrap_or((0, 0));
        let [covers, hero, logo, affiche] = steam_images(&root, &id, None, &images);
        out.insert(
            key.clone(),
            Game {
                id: key,
                covers,
                hero,
                logo,
                affiche,
                launch_url: format!("steam://rungameid/{id}"),
                install_url: format!("steam://install/{id}"),
                name,
                last_played: lp,
                playtime: pt,
                ..Default::default()
            },
        );
    }
    out.into_values().collect()
}
