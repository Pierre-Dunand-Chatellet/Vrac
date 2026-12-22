use super::*;
use std::time::Instant;
#[test]
fn reglages_effets() {
    // Ancien fichier : « motion » à null voulait dire « comme le système » ; on repart sur Douces.
    let st: State = serde_json::from_str(r#"{"motion":null}"#).unwrap();
    assert_eq!((st.motion, st.effects, st.transparence), (Some(0), true, 0.5));
    let st: State = serde_json::from_str(r#"{"animations":null,"effects":false,"transparence":1.0}"#).unwrap();
    assert_eq!((st.motion, st.effects, st.transparence), (None, false, 1.0));
    assert_eq!(niveau(&st, 0), 2, "effets désactivés : aucune animation");
    let json = serde_json::to_string(&State::default()).unwrap();
    assert!(json.contains(r#""animations":0"#) && !json.contains("motion"), "{json}");
}

#[test]
#[ignore = "dépend de l'installation Steam/Epic de ce PC"]
fn scan_timing() {
    let t = Instant::now();
    let root = steam_root().unwrap();
    let o = steam_owned(&root);
    println!("owned {} en {:?}", o.len(), t.elapsed());
    let t = Instant::now();
    let s = scan_steam();
    println!("steam {} ({} installés) en {:?}", s.len(), s.iter().filter(|g| g.installed).count(), t.elapsed());
    let t = Instant::now();
    let e = scan_epic();
    println!("epic {} en {:?}", e.len(), t.elapsed());
    let titles: HashSet<_> = e.iter().map(|g| g.name.to_lowercase()).collect();
    assert_eq!(titles.len(), e.len(), "doublons Epic");
    println!("à mettre à jour: {:?}", s.iter().filter(|g| g.update).map(|g| &g.name).collect::<Vec<_>>());
    assert!(s.iter().all(|g| g.installed || !g.update), "mise à jour sur un jeu non installé");
    assert!(o.len() > 100 && !e.is_empty());
    println!("avec temps de jeu: {} ; total {}", s.iter().filter(|g| g.playtime > 0).count(), fmt_time(s.iter().map(|g| g.playtime).sum()));
    let heroes = s.iter().filter(|g| g.installed && cache_file(&root, g.id.trim_start_matches("steam:"), "library_hero.jpg").is_some()).count();
    let logos = s.iter().filter(|g| g.installed && cache_file(&root, g.id.trim_start_matches("steam:"), "logo.png").is_some()).count();
    println!("images en cache pour les installés : {heroes} library_hero.jpg, {logos} logo.png");
    println!("autres: {:?}", scan_other(&[]).iter().map(|g| (&g.name, &g.launch_url)).collect::<Vec<_>>());
    println!("profil: {:?}", steam_profile());
    println!("compte: {:?}", steam_user(&root));
    let me = my_id64(&root).expect("compte connecté");
    let amis = local_friends();
    println!("amis lus en local : {} ; sans avatar : {}", amis.len(), amis.iter().filter(|f| f.avatar_hash().is_none()).count());
    assert!(amis.iter().all(|f| f.id != me), "mon propre compte est dans les amis");
    assert!(steam_user(&root).is_some_and(|u| u.0.len() == 17), "compte connecté introuvable");
    println!("lignes: {:?} ; illisible: {}", setup_lines(), LIBRARY_UNREADABLE.load(Relaxed));
    assert!(!LIBRARY_UNREADABLE.load(Relaxed));
}

#[test]
fn two_accounts_take_most_recent() {
    let t = "\"users\"\n{\n\t\"76561190000000001\"\n\t{\n\t\t\"AccountName\"\t\t\"ami\"\n\t\t\"PersonaName\"\t\t\"Ami\"\n\t\t\"MostRecent\"\t\t\"0\"\n\t}\n\t\"76561190000000002\"\n\t{\n\t\t\"PersonaName\"\t\t\"Moi\"\n\t\t\"MostRecent\"\t\t\"1\"\n\t}\n}\n";
    assert_eq!(parse_users(t), Some(("76561190000000002".into(), "Moi".into())));
    assert_eq!(parse_users(&t.replace("\"MostRecent\"\t\t\"1\"", "\"MostRecent\"\t\t\"0\"")), Some(("76561190000000001".into(), "Ami".into())));
    assert_eq!(parse_users("rien"), None);
}

#[test]
fn friends_from_localconfig() {
    let me = 76561197960265728u64 + 1000;
    let vdf = "\"UserLocalConfigStore\"\n{\n\t\"friends\"\n\t{\n\t\t\"1000\"\n\t\t{\n\t\t\t\"name\"\t\t\"Moi\"\n\t\t\t\"avatar\"\t\t\"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\"\n\t\t}\n\t\t\"2000\"\n\t\t{\n\t\t\t\"name\"\t\t\"Zoé\"\n\t\t\t\"avatar\"\t\t\"fef49e7fa7e1997310d705b2a6158ff8dc1cdfeb\"\n\t\t\t\"NameHistory\"\n\t\t\t{\n\t\t\t\t\"0\"\t\t\"Ancien nom\"\n\t\t\t}\n\t\t}\n\t\t\"76561197960268728\"\n\t\t{\n\t\t\t\"name\"\t\t\"Alex\"\n\t\t\t\"avatar\"\t\t\"0000000000000000000000000000000000000000\"\n\t\t}\n\t\t\"103582791429521412\"\n\t\t{\n\t\t\t\"name\"\t\t\"Un groupe\"\n\t\t}\n\t\t\"3000\"\n\t\t{\n\t\t\t\"tag\"\t\t\"\"\n\t\t}\n\t\t\"PersonaName\"\t\t\"Moi\"\n\t}\n\t\"apps\"\n\t{\n\t\t\"4000\"\n\t\t{\n\t\t\t\"name\"\t\t\"Pas un ami\"\n\t\t}\n\t}\n}\n";
    let f = parse_friends(vdf, me);
    assert_eq!(f.iter().map(|f| f.name.as_str()).collect::<Vec<_>>(), vec!["Alex", "Zoé"], "ni moi, ni un groupe, ni une entrée sans nom, ni hors du bloc friends");
    assert_eq!(f[1].id, 76561197960265728 + 2000, "numéro de compte converti en SteamID 64 bits");
    assert_eq!(f[1].avatar_hash(), Some("fef49e7fa7e1997310d705b2a6158ff8dc1cdfeb"));
    assert_eq!(f[0].avatar_hash(), None, "avatar vide de Steam");
    assert_eq!(f[0].status(), None, "sans clé : pas de statut inventé");
}

#[test]
fn friends_from_api() {
    let list = r#"{"friendslist":{"friends":[{"steamid":"76561197960265729","relationship":"friend"},{"steamid":"x"}]}}"#;
    assert_eq!(parse_friend_list(list), vec!["76561197960265729".to_string()]);
    let sum = r#"{"response":{"players":[{"steamid":"76561197960265729","personaname":"Léa","avatarhash":"ab","personastate":1,"gameextrainfo":"Apex Legends"},{"steamid":"76561197960265730","personaname":"Tom","personastate":0}]}}"#;
    let p = parse_summaries(sum);
    assert_eq!(p[0].status().as_deref(), Some("Joue à Apex Legends"));
    assert_eq!(p[1].status().as_deref(), Some("Hors ligne"));
    assert!(p[0].rank() < p[1].rank());
    assert!(valid_key("0123456789ABCDEF0123456789abcdef"));
    assert!(!valid_key("0123456789ABCDEF0123456789abcde\""), "pas de guillemet dans la config de curl");
    assert!(!valid_key(""));
}

#[test]
fn wide_cover_fills_bands() {
    let wide = image::DynamicImage::ImageRgba8(image::RgbaImage::from_pixel(460, 215, image::Rgba([200, 100, 0, 255])));
    let c = fit(wide, false);
    assert_eq!(c.dimensions(), (TEX_W, TEX_H));
    assert_eq!(c.get_pixel(TEX_W / 2, TEX_H / 2).0, [200, 100, 0, 255], "l'image entière au milieu");
    assert_eq!(c.get_pixel(5, 5).0, [90, 45, 0, 255], "la bande du haut : la même couleur, assombrie");
}

#[test]
fn hero_crop() {
    let r = egui::Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(1000.0, 470.0));
    let uv = cover_uv(Vec2::new(1920.0, 620.0), r);
    assert!((uv.width() * 1920.0 / (uv.height() * 620.0) - 1000.0 / 470.0).abs() < 0.01, "même proportion que la zone");
    assert!(uv.min.x > 0.0 && uv.max.x < 1.0 && uv.height() == 1.0);
    assert_eq!(cap("il y a 3 jours"), "Il y a 3 jours");
    assert_eq!(fmt_go(76_400_000_000), "76,4 Go");
}

#[test]
fn vdf_quotes_and_paths() {
    assert_eq!(quoted("\t\"path\"\t\t\"E:\\\\04_Apps\\\\Steam\""), vec!["path", "E:\\04_Apps\\Steam"]);
    assert_eq!(quoted("\t\"PersonaName\"\t\t\"Le \\\"Boss\\\"\""), vec!["PersonaName", "Le \"Boss\""]);
    assert_eq!(quoted("\t\"730\""), vec!["730"]);
    assert_eq!(quoted("{"), Vec::<String>::new());
    #[cfg(windows)]
    assert_eq!(backslashes(Path::new("c:/program files (x86)/steam")), PathBuf::from("c:\\program files (x86)\\steam"));
    #[cfg(not(windows))]
    assert_eq!(backslashes(Path::new("/home/moi/.steam")), PathBuf::from("/home/moi/.steam"));
    assert_eq!(plat::path_key(Path::new("/a/b/")), plat::path_key(Path::new("/a/b")), "un même dossier écrit avec ou sans « / » final");
}

#[test]
fn epic_images() {
    let j = br#"[{"id":"abc","title":"Jeu","namespace":"ns","categories":[{"path":"games"}],"releaseInfo":[{"appId":"App1"}],
        "keyImages":[{"type":"DieselGameBoxTall","url":"https://e/tall.jpg"},{"type":"DieselGameBox","url":"https://e/box.jpg"},{"type":"DieselGameBoxLogo","url":"https://e/logo.png"}]}]"#;
    let cat = parse_catalog(j);
    let c = &cat["abc"];
    assert_eq!(c.image.as_deref(), Some("https://e/tall.jpg"));
    assert_eq!(c.wide.as_deref(), Some("https://e/box.jpg"));
    let (hero, logo) = epic_art(c, "App1");
    assert!(matches!(&hero[..], [Src::Url(u, f)] if u == "https://e/box.jpg" && f == "epic_App1_hero.jpg"));
    assert!(matches!(&logo[..], [Src::Url(u, f)] if u == "https://e/logo.png" && f == "epic_App1_logo.png"));
}

#[test]
fn epic_titles() {
    assert_eq!(epic_title("Apex?Legends?"), "Apex Legends");
    assert_eq!(epic_title("Rocket League?"), "Rocket League");
    assert_eq!(epic_title("Dragon?Age?: Inquisition"), "Dragon Age: Inquisition");
    assert_eq!(epic_title("Fall Guys"), "Fall Guys");
    assert_eq!(epic_title("l'ann?e"), "l'ann?e", "un accent perdu ne se devine pas");
}

#[test]
fn calendar_days() {
    let minuit = 1_700_006_400;
    assert_eq!(days_between(minuit + 9 * 3600, minuit - 3600, 0), 1, "hier à 23 h, vu à 9 h : hier");
    assert_eq!(days_between(minuit + 9 * 3600, minuit + 3600, 0), 0);
    assert_eq!(days_between(minuit + 1800, minuit - 1800, 3600), 0, "à UTC+1, 23 h 30 et 0 h 30 UTC sont le même jour");
    assert_eq!(days_between(minuit, minuit + 5, 0), 0, "horloge en retard : jamais négatif");
    assert!((-14 * 3600..=14 * 3600).contains(&plat::local_offset()));
}

#[test]
fn fleche_rescanner() {
    for scan in [0.0, 0.05, 0.4, 0.62, 3.0] {
        let a = fleche_tourne(scan);
        let (mut avant, mut t) = (a, 0.0);
        while let Some(x) = fleche_finit(a, t) {
            assert!(x >= avant - 1e-3, "la flèche recule");
            (avant, t) = (x, t + 0.005);
        }
        let tours = avant / TAU;
        assert!(tours > 0.99 && (tours - tours.round()).abs() < 0.01, "arrêt de travers après {scan} s : {tours} tour(s)");
        assert!(t < 1.8, "trop long à s'arrêter : {t} s");
    }
}

#[test]
fn playtime_and_format() {
    let vdf = "\"UserLocalConfigStore\"\n{\n\t\"Software\"\n\t{\n\t\t\"Valve\"\n\t\t{\n\t\t\t\"Steam\"\n\t\t\t{\n\t\t\t\t\"apps\"\n\t\t\t\t{\n\t\t\t\t\t\"730\"\n\t\t\t\t\t{\n\t\t\t\t\t\t\"LastPlayed\"\t\t\"1700000000\"\n\t\t\t\t\t\t\"Playtime\"\t\t\"1537\"\n\t\t\t\t\t}\n\t\t\t\t\t\"10\"\n\t\t\t\t\t{\n\t\t\t\t\t\t\"cloud\"\n\t\t\t\t\t\t{\n\t\t\t\t\t\t\t\"Playtime\"\t\t\"9\"\n\t\t\t\t\t\t}\n\t\t\t\t\t}\n\t\t\t\t}\n\t\t\t}\n\t\t}\n\t}\n\t\"apps\"\n\t{\n\t\t\"99\"\n\t\t{\n\t\t\t\"Playtime\"\t\t\"5\"\n\t\t}\n\t}\n}\n";
    let mut m = HashMap::new();
    parse_playtime(vdf, &mut m);
    assert_eq!(m.get("730"), Some(&(1537, 1700000000)));
    assert!(!m.contains_key("10"), "Playtime d'un sous-bloc pris pour celui du jeu");
    assert_eq!(fmt_time(45), "45 min");
    assert_eq!(fmt_time(90), "1,5 h");
    assert_eq!(fmt_time(1537), "26 h");
}
