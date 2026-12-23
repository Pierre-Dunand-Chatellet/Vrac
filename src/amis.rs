use crate::*;

pub(crate) const STEAM64: u64 = 76_561_197_960_265_728;

#[derive(Clone, Default, PartialEq, Debug)]
pub(crate) struct Friend {
    pub(crate) id: u64,
    pub(crate) name: String,
    pub(crate) avatar: String,
    pub(crate) state: Option<u8>,
    pub(crate) game: String,
    /// Numéro Steam du jeu en cours, quand Steam le donne.
    pub(crate) appid: String,
}

/// 0 : Vrac est au premier plan, 1 : derrière, 2 : réduit.
pub(crate) static VEILLE: AtomicU8 = AtomicU8::new(0);

/// Réglages « Prévenir quand un ami lance un jeu » : dans Vrac, et dans Windows quand Vrac est réduit.
pub(crate) static ANNONCE: AtomicBool = AtomicBool::new(false);
pub(crate) static ANNONCE_REDUIT: AtomicBool = AtomicBool::new(false);

/// Les amis qui viennent de lancer un jeu entre deux lectures : (nom, jeu).
pub(crate) fn viennent_de_jouer(avant: &[Friend], apres: &[Friend]) -> Vec<(String, String)> {
    let joue = |f: &&Friend| f.state.is_some_and(|s| s > 0) && !f.game.is_empty();
    apres.iter().filter(joue).filter(|f| avant.iter().any(|a| a.id == f.id && a.state.is_some() && a.game != f.game)).map(|f| (f.name.clone(), f.game.clone())).collect()
}

/// (titre, texte) de la notification de Windows.
pub(crate) fn texte_notif(joueurs: &[(String, String)]) -> Option<(String, String)> {
    match joueurs {
        [] => None,
        [(nom, jeu)] => Some((nom.clone(), lf!("Joue à {jeu}", "Playing {jeu}"))),
        _ => Some((lf!("{} amis jouent", "{} friends are playing", joueurs.len()), joueurs.iter().map(|(n, j)| lf!("{n} : {j}", "{n}: {j}")).collect::<Vec<_>>().join("\n"))),
    }
}

/// Secondes entre deux lectures du statut des amis. Fenêtre réduite : rien, sauf pour prévenir dans Windows.
pub(crate) fn periode(cle: bool, veille: u8, prevenir: bool) -> Option<u64> {
    match (veille, cle) {
        (0, true) => Some(60),
        (0, false) => Some(120),
        (1, _) => Some(300),
        _ if prevenir => Some(120),
        _ => None,
    }
}

impl Friend {
    pub(crate) fn status(&self) -> Option<String> {
        let st = self.state?;
        Some(match st {
            0 => ln("Hors ligne", "Offline").into(),
            _ if !self.game.is_empty() => lf!("Joue à {}", "Playing {}", self.game),
            2 => ln("Occupé", "Busy").into(),
            3 | 4 => ln("Absent", "Away").into(),
            _ => ln("En ligne", "Online").into(),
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
        .map_err(|_| ln("curl introuvable", "curl not found").to_string())?;
    if let Some(mut i) = c.stdin.take() {
        let _ = i.write_all(format!("url = \"{url}\"\n").as_bytes());
    }
    let out = c.wait_with_output().map_err(|e| e.to_string())?;
    let t = String::from_utf8_lossy(&out.stdout).into_owned();
    let (body, code) = t.rsplit_once('\n').unwrap_or(("", t.as_str()));
    match code.trim() {
        "200" => Ok(body.to_string()),
        "401" | "403" => Err(lf!("{} : vérifie-la dans les réglages.", "{}: check it in the settings.", tr(CLE_REFUSEE))),
        "429" => Err(ln("Steam limite les demandes : nouvel essai dans une minute.", "Steam is limiting requests: trying again in a minute.").into()),
        "000" | "" => Err(ln("Steam injoignable (pas de connexion ?)", "Can't reach Steam (no connection?)").into()),
        c => Err(lf!("Steam a répondu avec l'erreur {c}.", "Steam replied with error {c}.")),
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
                appid: p["gameid"].as_str().unwrap_or("").to_string(),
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

/// Au-delà, trop de demandes à Steam d'un coup : il faut une clé.
const MAX_SANS_CLE: usize = 40;

fn balise<'a>(t: &'a str, debut: &str) -> Option<&'a str> {
    t.split_once(debut)?.1.split_once('>')?.1.split('<').next().map(str::trim).filter(|s| !s.is_empty())
}

fn html(s: &str) -> String {
    s.replace("&#039;", "'").replace("&#39;", "'").replace("&quot;", "\"").replace("&lt;", "<").replace("&gt;", ">").replace("&amp;", "&")
}

/// Mini-profil public de Steam (celui qui s'affiche au survol d'un nom sur leur site) : (statut, jeu, numéro du jeu).
pub(crate) fn parse_mini(t: &str) -> Option<(u8, String, String)> {
    let classe = t.split_once("class=\"persona ")?.1.split('"').next()?;
    if classe.contains("in-game") {
        let nom = balise(t, "class=\"miniprofile_game_name").map(html).unwrap_or_default();
        let suite = t.split_once("miniprofile_game").map_or("", |x| x.1);
        let id: String = suite.split_once("/apps/").map_or("", |x| x.1).chars().take_while(|c| c.is_ascii_digit()).collect();
        return Some((1, nom, id));
    }
    let absent = ["Away", "Snooze"].iter().any(|a| balise(t, "class=\"friend_status_online").is_some_and(|s| s.starts_with(a)));
    match classe.trim() {
        "online" => Some((if absent { 3 } else { 1 }, String::new(), String::new())),
        "offline" => Some((0, String::new(), String::new())),
        _ => None,
    }
}

/// Plusieurs adresses avec un seul curl. Une réponse vide pour chaque échec.
fn curl_lot(urls: &[String]) -> Vec<String> {
    use std::io::Write;
    use std::process::Stdio;
    const FIN: &str = "\n@@vrac ";
    let c = plat::quiet(Command::new(plat::curl()).args(["-s", "--connect-timeout", "8", "-m", "15", "-w", "\n@@vrac %{http_code}\n", "--config", "-"])).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn();
    let Ok(mut c) = c else { return vec![] };
    if let Some(mut i) = c.stdin.take() {
        let _ = i.write_all(urls.iter().map(|u| format!("url = \"{u}\"\n")).collect::<String>().as_bytes());
    }
    let Ok(out) = c.wait_with_output() else { return vec![] };
    let t = String::from_utf8_lossy(&out.stdout).into_owned();
    let mut v = vec![];
    let mut reste = t.as_str();
    while let Some((corps, suite)) = reste.split_once(FIN) {
        let (code, apres) = suite.split_once('\n').unwrap_or((suite, ""));
        v.push(if code.trim() == "200" { corps.to_string() } else { String::new() });
        reste = apres;
    }
    v
}

/// Statut des amis sans clé. Rien si Steam ne répond à aucune demande.
/// Une fiche peut manquer (Steam ralentit les demandes trop rapprochées) : on garde alors le dernier statut
/// connu de cet ami, mais pas plus de `RATES_MAX` lectures de suite, pour ne pas afficher un vieux statut.
pub(crate) const RATES_MAX: u8 = 3;
pub(crate) fn note_rate(f: &mut Friend, rates: &mut HashMap<u64, u8>) {
    let n = rates.entry(f.id).or_default();
    *n = n.saturating_add(1);
    if *n > RATES_MAX {
        (f.state, f.game, f.appid) = Default::default();
    }
}

fn public_friends(mut amis: Vec<Friend>, rates: &mut HashMap<u64, u8>) -> Option<Vec<Friend>> {
    let base = std::env::var("VRAC_MINI").unwrap_or_else(|_| "https://steamcommunity.com/miniprofile".into());
    let n = amis.len().min(MAX_SANS_CLE);
    let urls: Vec<String> = amis[..n].iter().map(|f| format!("{base}/{}", f.id.saturating_sub(STEAM64))).collect();
    let mut lus = 0;
    let textes = curl_lot(&urls);
    for (i, f) in amis.iter_mut().take(n).enumerate() {
        let t = textes.get(i).map_or("", String::as_str);
        let Some((etat, jeu, appid)) = parse_mini(t) else {
            note_rate(f, rates);
            continue;
        };
        lus += 1;
        rates.remove(&f.id);
        (f.state, f.game, f.appid) = (Some(etat), jeu, appid);
        if t.contains("class=\"persona in-game") && f.game.is_empty() {
            let v: serde_json::Value = curl_lot(&[format!("{base}/{}/json", f.id.saturating_sub(STEAM64))]).first().and_then(|t| serde_json::from_str(t).ok()).unwrap_or_default();
            f.game = v["in_game"]["name"].as_str().filter(|s| !s.is_empty()).unwrap_or(ln("un jeu", "a game")).to_string();
        }
    }
    amis.sort_by_key(|f| (f.rank(), f.name.to_lowercase()));
    (lus > 0).then_some(amis)
}

pub(crate) enum FriendsMsg {
    List(Vec<Friend>, bool),
    Jouent(Vec<(String, String)>),
    Error(String),
}

pub(crate) fn spawn_friends(ctx: egui::Context, key: String, sans_cle: bool, generation: Arc<AtomicUsize>) -> mpsc::Receiver<FriendsMsg> {
    let (tx, rx) = mpsc::channel();
    let mine = generation.load(Relaxed);
    std::thread::spawn(move || {
        let send = |m: FriendsMsg| {
            let ok = tx.send(m).is_ok();
            ctx.request_repaint();
            ok
        };
        let locaux = local_friends();
        if !send(FriendsMsg::List(locaux.clone(), false)) || (key.is_empty() && (!sans_cle || locaux.is_empty())) {
            return;
        }
        if !key.is_empty() && !valid_key(&key) {
            send(FriendsMsg::Error(ln("Une clé d'API Steam fait 32 caractères (chiffres et lettres de A à F).", "A Steam API key is 32 characters long (digits and letters A to F).").into()));
            return;
        }
        let Some(me) = steam_root().and_then(|r| my_id64(&r)) else {
            send(FriendsMsg::Error(ln("Aucun compte Steam connecté : statut des amis indisponible.", "No Steam account signed in: friends' status unavailable.").into()));
            return;
        };
        let (mut connus, mut rates) = (locaux, HashMap::new());
        while generation.load(Relaxed) == mine {
            let lu = if key.is_empty() { public_friends(connus.clone(), &mut rates).ok_or_else(|| ln("Statut des amis indisponible : Steam ne répond pas.", "Friends' status unavailable: Steam isn't responding.").to_string()) } else { api_friends(&key, me) };
            let (m, stop) = match lu {
                Ok(v) => {
                    // Décidé ici : une fenêtre réduite ne redessine plus rien.
                    let joueurs = viennent_de_jouer(&connus, &v);
                    if plat::fenetre_reduite() {
                        if let Some((titre, texte)) = texte_notif(&joueurs).filter(|_| ANNONCE_REDUIT.load(Relaxed)) {
                            #[cfg(feature = "essais")]
                            essais::note(&format!("notification {titre} / {texte}"));
                            plat::notifie(titre, texte);
                        }
                    } else if ANNONCE.load(Relaxed) && !joueurs.is_empty() {
                        send(FriendsMsg::Jouent(joueurs));
                    }
                    connus = v.clone();
                    (FriendsMsg::List(v, true), false)
                }
                Err(e) => {
                    let refused = e.starts_with(tr(CLE_REFUSEE));
                    (FriendsMsg::Error(e), refused)
                }
            };
            if !send(m) || stop {
                return;
            }
            let mut attente = 0;
            while periode(!key.is_empty(), if plat::fenetre_reduite() { 2 } else { VEILLE.load(Relaxed) }, ANNONCE_REDUIT.load(Relaxed)).is_none_or(|p| attente < p) {
                if generation.load(Relaxed) != mine {
                    return;
                }
                std::thread::sleep(std::time::Duration::from_secs(1));
                attente += if cfg!(feature = "essais") { 10 } else { 1 };
            }
        }
    });
    rx
}
