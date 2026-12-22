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

pub(crate) fn steam_owned(root: &Path) -> Vec<(u32, String)> {
    let (Ok(a), Ok(q)) = (fs::read(root.join("appcache/appinfo.vdf")), fs::read(root.join("appcache/packageinfo.vdf"))) else {
        LIBRARY_UNREADABLE.store(true, Relaxed);
        return vec![];
    };
    let r = owned_inner(&a, &q);
    LIBRARY_UNREADABLE.store(r.is_none(), Relaxed);
    r.unwrap_or_default()
}
pub(crate) fn owned_inner(a: &[u8], q: &[u8]) -> Option<Vec<(u32, String)>> {
    if u32le(a, 0)? != 0x0756_4429 {
        return None;
    }
    let st_off = u64::from_le_bytes(a.get(8..16)?.try_into().ok()?) as usize;
    let n = u32le(a, st_off)? as usize;
    let mut o = st_off + 4;
    let mut st = Vec::with_capacity(n);
    for _ in 0..n {
        st.push(cstr(a, &mut o)?);
    }
    let mut games: HashMap<u32, String> = HashMap::new();
    let mut o = 16;
    loop {
        let aid = u32le(a, o)?;
        if aid == 0 {
            break;
        }
        let size = u32le(a, o + 4)? as usize;
        let body = a.get(o + 8..o + 8 + size)?;
        let mut p = 60;
        if let Some(r) = kv(body, &mut p, Some(&st)) {
            let c = r.get("appinfo").unwrap_or(&r).get("common");
            let ty = c.and_then(|c| c.get("type")).and_then(V::s).unwrap_or("").to_lowercase();
            if let (true, Some(name)) = (ty == "game", c.and_then(|c| c.get("name")).and_then(V::s)) {
                games.insert(aid, name.to_string());
            }
        }
        o += 8 + size;
    }
    let mut owned = HashSet::new();
    let mut o = 8;
    loop {
        let pid = u32le(q, o)?;
        if pid == u32::MAX {
            break;
        }
        o += 4 + 20 + 4 + 8;
        let d = kv(q, &mut o, None)?;
        if let Some(V::M(ids)) = d.get(&pid.to_string()).unwrap_or(&d).get("appids") {
            owned.extend(ids.iter().filter_map(|(_, v)| v.n()).map(|n| n as u32));
        }
    }
    let mut out: Vec<_> = games.into_iter().filter(|(id, _)| owned.contains(id)).collect();
    out.sort();
    Some(out)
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

pub(crate) fn steam_covers(root: &Path, id: &str, dir: Option<&Path>) -> Vec<Src> {
    let cdn = |f: &str| format!("https://cdn.cloudflare.steamstatic.com/steam/apps/{id}/{f}");
    let cache = |n: &'static str| Src::Cache(root.to_path_buf(), id.to_string(), n);
    let mut v = vec![cache("library_600x900.jpg")];
    v.push(Src::Url(cdn("library_600x900.jpg"), format!("steam_{id}_p.jpg")));
    v.extend(dir.map(|d| Src::Dir(d.to_path_buf())));
    v.extend([cache("header.jpg"), cache("library_header.jpg")]);
    v.push(Src::Url(cdn("header.jpg"), format!("steam_{id}_h.jpg")));
    v.extend(steam_hero(root, id));
    v
}

pub(crate) fn steam_hero(root: &Path, id: &str) -> Vec<Src> {
    let url = format!("https://cdn.cloudflare.steamstatic.com/steam/apps/{id}/library_hero.jpg");
    vec![Src::Cache(root.to_path_buf(), id.to_string(), "library_hero.jpg"), Src::Url(url, format!("steam_{id}_hero.jpg"))]
}

pub(crate) fn steam_logo(root: &Path, id: &str) -> Vec<Src> {
    let url = format!("https://cdn.cloudflare.steamstatic.com/steam/apps/{id}/logo.png");
    vec![Src::Cache(root.to_path_buf(), id.to_string(), "logo.png"), Src::Url(url, format!("steam_{id}_logo.png"))]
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
            for l in t.lines() {
                let q = quoted(l);
                if q.len() == 2 {
                    match q[0].as_str() {
                        "StateFlags" => flags = q[1].parse().unwrap_or(4),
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
            out.insert(
                format!("steam:{id}"),
                Game {
                    id: format!("steam:{id}"),
                    covers: steam_covers(&root, &id, Some(&folder)),
                    hero: steam_hero(&root, &id),
                    logo: steam_logo(&root, &id),
                    launch_url: format!("steam://rungameid/{id}"),
                    install_url: format!("steam://install/{id}"),
                    name,
                    store: Store::Steam,
                    installed: true,
                    update: flags != 4,
                    last_played: last.max(lp),
                    playtime: pt,
                    dir: Some(folder),
                    size,
                },
            );
        }
    }
    let skip = ["Test Server", "Dedicated Server", "Playtest", "SDK"];
    for (aid, name) in steam_owned(&root) {
        let key = format!("steam:{aid}");
        if aid == 480 || out.contains_key(&key) || skip.iter().any(|s| name.contains(s)) {
            continue;
        }
        let id = aid.to_string();
        let (pt, lp) = played.get(&id).copied().unwrap_or((0, 0));
        out.insert(
            key.clone(),
            Game {
                id: key,
                covers: steam_covers(&root, &id, None),
                hero: steam_hero(&root, &id),
                logo: steam_logo(&root, &id),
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
