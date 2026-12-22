use crate::*;

pub(crate) const STEAM64: u64 = 76_561_197_960_265_728;

#[derive(Clone, Default, PartialEq, Debug)]
pub(crate) struct Friend {
    pub(crate) id: u64,
    pub(crate) name: String,
    pub(crate) avatar: String,
    pub(crate) state: Option<u8>,
    pub(crate) game: String,
}

impl Friend {
    pub(crate) fn status(&self) -> Option<String> {
        let st = self.state?;
        Some(match st {
            0 => "Hors ligne".into(),
            _ if !self.game.is_empty() => format!("Joue à {}", self.game),
            2 => "Occupé".into(),
            3 | 4 => "Absent".into(),
            _ => "En ligne".into(),
        })
    }
    pub(crate) fn rank(&self) -> u8 {
        match self.state {
            None | Some(0) => 3,
            Some(_) if !self.game.is_empty() => 0,
            Some(3 | 4) => 2,
            Some(_) => 1,
        }
    }
    pub(crate) fn online(&self) -> bool {
        self.rank() < 3
    }
    pub(crate) fn avatar_hash(&self) -> Option<&str> {
        Some(self.avatar.as_str()).filter(|h| h.len() >= 20 && h.chars().all(|c| c.is_ascii_hexdigit()) && !h.trim_matches('0').is_empty())
    }
}

pub(crate) fn friend_id(key: &str) -> Option<u64> {
    if key.is_empty() || !key.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    match key.len() {
        17 if key.starts_with("7656119") => key.parse().ok(),
        1..=10 => key.parse::<u32>().ok().filter(|&n| n > 0).map(|n| n as u64 + STEAM64),
        _ => None,
    }
}

pub(crate) fn parse_friends(t: &str, me: u64) -> Vec<Friend> {
    let mut out: Vec<Friend> = vec![];
    let (mut stack, mut last): (Vec<String>, String) = (vec![], String::new());
    for l in t.lines() {
        let s = l.trim();
        if s == "{" {
            stack.push(std::mem::take(&mut last));
        } else if s == "}" {
            stack.pop();
        } else {
            let q = quoted(s);
            if q.len() == 1 {
                last = q[0].clone();
            } else if q.len() == 2 && stack.len() == 3 && stack[1].eq_ignore_ascii_case("friends") && (q[0] == "name" || q[0] == "avatar") {
                let Some(id) = friend_id(&stack[2]).filter(|&id| id != me) else { continue };
                let i = match out.iter().position(|f| f.id == id) {
                    Some(i) => i,
                    None => {
                        out.push(Friend { id, ..Default::default() });
                        out.len() - 1
                    }
                };
                if q[0] == "name" {
                    out[i].name = q[1].clone();
                } else {
                    out[i].avatar = q[1].clone();
                }
            }
        }
    }
    out.retain(|f| !f.name.trim().is_empty());
    out.sort_by_key(|f| f.name.to_lowercase());
    out
}

pub(crate) fn my_id64(root: &Path) -> Option<u64> {
    steam_id(root)?.parse().ok()
}

pub(crate) fn local_friends() -> Vec<Friend> {
    let Some(root) = steam_root() else { return vec![] };
    let me = my_id64(&root).unwrap_or(0);
    let mut out: Vec<Friend> = vec![];
    for u in user_dirs(&root) {
        if let Ok(b) = fs::read(u.join("config/localconfig.vdf")) {
            for f in parse_friends(&String::from_utf8_lossy(&b), me) {
                if !out.iter().any(|o| o.id == f.id) {
                    out.push(f);
                }
            }
        }
    }
    out.sort_by_key(|f| f.name.to_lowercase());
    out
}

pub(crate) const CLE_REFUSEE: &str = "Steam a refusé la clé";

pub(crate) fn valid_key(k: &str) -> bool {
    k.len() == 32 && k.chars().all(|c| c.is_ascii_hexdigit())
}

pub(crate) fn curl_get(url: &str) -> Result<String, String> {
    use std::io::Write;
    use std::process::Stdio;
    let mut c = plat::quiet(Command::new(plat::curl()).args(["-s", "-m", "15", "-w", "\n%{http_code}", "--config", "-"]))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| "curl introuvable".to_string())?;
    if let Some(mut i) = c.stdin.take() {
        let _ = i.write_all(format!("url = \"{url}\"\n").as_bytes());
    }
    let out = c.wait_with_output().map_err(|e| e.to_string())?;
    let t = String::from_utf8_lossy(&out.stdout).into_owned();
    let (body, code) = t.rsplit_once('\n').unwrap_or(("", t.as_str()));
    match code.trim() {
        "200" => Ok(body.to_string()),
        "401" | "403" => Err(format!("{CLE_REFUSEE} : vérifie-la dans les réglages.")),
        "429" => Err("Steam limite les demandes : nouvel essai dans une minute.".into()),
        "000" | "" => Err("Steam injoignable (pas de connexion ?)".into()),
        c => Err(format!("Steam a répondu avec l'erreur {c}.")),
    }
}

pub(crate) fn parse_friend_list(t: &str) -> Vec<String> {
    let v: serde_json::Value = serde_json::from_str(t).unwrap_or_default();
    v["friendslist"]["friends"].as_array().into_iter().flatten().filter_map(|f| f["steamid"].as_str().map(str::to_string)).filter(|s| friend_id(s).is_some()).collect()
}

pub(crate) fn parse_summaries(t: &str) -> Vec<Friend> {
    let v: serde_json::Value = serde_json::from_str(t).unwrap_or_default();
    v["response"]["players"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|p| {
            Some(Friend {
                id: p["steamid"].as_str()?.parse().ok()?,
                name: p["personaname"].as_str().unwrap_or("").to_string(),
                avatar: p["avatarhash"].as_str().unwrap_or("").to_string(),
                state: Some(p["personastate"].as_u64().unwrap_or(0).min(9) as u8),
                game: p["gameextrainfo"].as_str().unwrap_or("").to_string(),
            })
        })
        .collect()
}

pub(crate) fn api_friends(key: &str, me: u64) -> Result<Vec<Friend>, String> {
    let base = std::env::var("VRAC_API").unwrap_or_else(|_| "https://api.steampowered.com".into()) + "/ISteamUser";
    let ids = parse_friend_list(&curl_get(&format!("{base}/GetFriendList/v1/?key={key}&steamid={me}&relationship=friend"))?);
    let mut out = vec![];
    for chunk in ids.chunks(100) {
        out.extend(parse_summaries(&curl_get(&format!("{base}/GetPlayerSummaries/v2/?key={key}&steamids={}", chunk.join(",")))?));
    }
    out.retain(|f| f.id != me);
    out.sort_by_key(|f| (f.rank(), f.name.to_lowercase()));
    Ok(out)
}

pub(crate) enum FriendsMsg {
    List(Vec<Friend>, bool),
    Error(String),
}

pub(crate) fn spawn_friends(ctx: egui::Context, key: String, generation: Arc<AtomicUsize>) -> mpsc::Receiver<FriendsMsg> {
    let (tx, rx) = mpsc::channel();
    let mine = generation.load(Relaxed);
    std::thread::spawn(move || {
        let send = |m: FriendsMsg| {
            let ok = tx.send(m).is_ok();
            ctx.request_repaint();
            ok
        };
        if !send(FriendsMsg::List(local_friends(), false)) || key.is_empty() {
            return;
        }
        if !valid_key(&key) {
            send(FriendsMsg::Error("Une clé d'API Steam fait 32 caractères (chiffres et lettres de A à F).".into()));
            return;
        }
        let Some(me) = steam_root().and_then(|r| my_id64(&r)) else {
            send(FriendsMsg::Error("Aucun compte Steam connecté : statut des amis indisponible.".into()));
            return;
        };
        while generation.load(Relaxed) == mine {
            let (m, stop) = match api_friends(&key, me) {
                Ok(v) => (FriendsMsg::List(v, true), false),
                Err(e) => {
                    let refused = e.starts_with(CLE_REFUSEE);
                    (FriendsMsg::Error(e), refused)
                }
            };
            if !send(m) || stop {
                return;
            }
            for _ in 0..60 {
                if generation.load(Relaxed) != mine {
                    return;
                }
                std::thread::sleep(std::time::Duration::from_secs(1));
            }
        }
    });
    rx
}
