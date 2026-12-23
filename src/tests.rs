use crate::bibliotheque::autre_section;
use crate::nouveautes::*;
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
    assert!(o.len() > 100);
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
    let c = fit(wide, false, 1);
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

/// Un morceau du cache de Steam de décembre 2026 (`appinfo_XX.vdf`), avec une fiche par jeu.
fn morceau(jeux: &[(u32, &str, &str)]) -> Vec<u8> {
    let cles = ["common", "type", "name", "library_assets_full", "library_capsule", "image", "english"];
    let k = |t: u8, n: u32| [vec![t], n.to_le_bytes().to_vec()].concat();
    let s = |n: u32, v: &str| [k(1, n), v.as_bytes().to_vec(), vec![0]].concat();
    let (mut index, mut data) = (vec![], vec![]);
    for (id, genre, nom) in jeux {
        let fiche = [vec![9; 20], k(0, 0), s(1, genre), s(2, nom), k(0, 3), k(0, 4), k(0, 5), s(6, "abc/library_capsule.jpg"), vec![8; 5]].concat();
        for n in [*id, data.len() as u32, fiche.len() as u32, 64] {
            index.extend(n.to_le_bytes());
        }
        index.extend([0; 64]);
        data.extend(fiche);
    }
    let table: Vec<u8> = cles.iter().flat_map(|c| [c.as_bytes(), &[0]].concat()).collect();
    let mut b = vec![];
    for n in [0x0756_442A, 1, 0, 256, jeux.len() as u32, index.len() as u32, cles.len() as u32, table.len() as u32, data.len() as u32, 0, 0] {
        b.extend(n.to_le_bytes());
    }
    [b, index, table, data].concat()
}

#[test]
fn cache_steam_en_morceaux() {
    let b = morceau(&[(10, "Game", "Premier"), (20, "Tool", "Outil"), (30, "game", "Deuxième"), (40, "game", "Pas à moi")]);
    let f = fiches_v42(&b, &HashSet::from([10, 20, 30])).unwrap();
    assert_eq!(f.iter().map(|f| (f.id, f.name.as_str())).collect::<Vec<_>>(), [(10, "Premier"), (30, "Deuxième")]);
    assert_eq!(f[0].images, [Some("abc/library_capsule.jpg".into()), None, None, None]);
    assert_eq!(fiches_v42(&morceau(&[]), &HashSet::new()), Some(vec![]));
    for n in 0..b.len() {
        fiches_v42(&b[..n], &HashSet::from([10, 30]));
    }
    assert!(fiches_v42(b"autre chose", &HashSet::new()).is_none());
}

#[test]
fn etats_des_jeux() {
    assert_eq!(etat(4), (true, false));
    assert_eq!(etat(4 + 64), (true, false), "un jeu ouvert n'est pas à mettre à jour");
    assert_eq!(etat(4 + 2), (true, true));
    assert_eq!(etat(4 + 1024), (true, true));
    assert_eq!(etat(1024 + 2), (false, false), "premier téléchargement");
}

#[test]
fn recherche_souple() {
    let trouve = |nom: &str, q: &str| score(nom, &plie(q));
    for (nom, q) in [("Pokémon Écarlate", "pokemon"), ("Counter-Strike 2", "cs2"), ("Grand Theft Auto V", "gta5"), ("Grand Theft Auto V", "gtav"), ("Marvel's Spider-Man 2", "spiderman"), ("R.E.P.O.", "repo"), ("Batman™: Arkham Knight", "knight batman"), ("Watch_Dogs 2", "watch dogs")] {
        assert!(trouve(nom, q).is_some(), "{q} ne trouve pas {nom}");
    }
    assert!(trouve("Among Us", "cs2").is_none());
    assert!(trouve("Portal 2", "port") < trouve("Transport Fever", "port"));
    assert_eq!(trouve("Steep", ""), Some(0));
}

#[test]
fn notification_des_amis() {
    let ami = |id, state, game: &str| Friend { id, name: format!("Ami {id}"), state, game: game.into(), ..Default::default() };
    let avant = [ami(1, Some(1), ""), ami(2, None, ""), ami(3, Some(1), "Steep"), ami(4, Some(1), "Steep")];
    let apres = [ami(1, Some(1), "Doom"), ami(2, Some(1), "Doom"), ami(3, Some(1), "Steep"), ami(4, Some(1), "Doom")];
    let j = viennent_de_jouer(&avant, &apres);
    assert_eq!(j.iter().map(|j| j.0.as_str()).collect::<Vec<_>>(), ["Ami 1", "Ami 4"], "ni un statut inconnu avant, ni le même jeu");
    assert_eq!(texte_notif(&j), Some(("2 amis jouent".into(), "Ami 1 : Doom\nAmi 4 : Doom".into())));
    assert_eq!(texte_notif(&j[..1]), Some(("Ami 1".into(), "Joue à Doom".into())));
    assert_eq!(texte_notif(&[]), None);
}

#[test]
fn collage_sans_trou_ni_chevauchement() {
    for colonnes in 1..9 {
        let tailles: Vec<(usize, usize)> = (0..60).map(|k| if k == 0 { (3, 2) } else if k % 6 == 3 { (2, 1) } else { (1, 1) }).collect();
        let cases = mosaique(&tailles, colonnes);
        assert_eq!(cases.len(), tailles.len());
        let mut pris = HashSet::new();
        for [x, y, w, h] in cases {
            assert!(x + w <= colonnes, "déborde");
            for c in (x..x + w).flat_map(|x| (y..y + h).map(move |y| (x, y))) {
                assert!(pris.insert(c), "deux images au même endroit");
            }
        }
        let bas = pris.iter().map(|c| c.1).max().unwrap();
        assert!((0..bas.saturating_sub(1)).all(|y| (0..colonnes).all(|x| pris.contains(&(x, y)))), "trou au milieu ({colonnes} colonnes)");
    }
}

#[test]
fn glisse_par_le_plus_court() {
    let mut g = Glisse::default();
    assert_eq!(g.avance(20, 1, true, false, 0.0), 1.0, "pas de mouvement à l'ouverture");
    g.avance(20, 19, true, false, 10.0);
    let milieu = g.avance(20, 19, true, false, 10.1);
    assert!((-1.0..1.0).contains(&milieu), "du 2e au dernier : par la gauche, pas en traversant la liste");
    assert_eq!(g.avance(20, 19, true, false, 11.0), -1.0);
    assert_eq!(g.avance(20, 5, true, true, 12.0), 5.0, "direct au clavier");
    assert_eq!(g.avance(3, 2, false, false, 13.0), 2.0, "autre liste : pas de glissement");
}

#[test]
fn souris_dans_une_carte() {
    let carre = [egui::pos2(0.0, 5.0), egui::pos2(5.0, 0.0), egui::pos2(10.0, 5.0), egui::pos2(5.0, 10.0)];
    assert!(dedans(&carre, egui::pos2(5.0, 5.0)));
    assert!(!dedans(&carre, egui::pos2(1.0, 1.0)), "le coin du cadre n'est pas dans la carte penchée");
}

#[test]
fn onglets_en_trop_ranges() {
    let l = [60.0; 6];
    assert_eq!(onglets_visibles(&l, 0, 400.0), [true; 6]);
    assert_eq!(onglets_visibles(&l, 0, 250.0), [true, true, false, false, false, true]);
    assert_eq!(onglets_visibles(&l, 3, 250.0), [true, false, false, true, false, true], "l'onglet ouvert reste");
    assert_eq!(onglets_visibles(&l, 2, 10.0), [false, false, true, false, false, true], "jamais moins que l'ouvert et Tout");
}

#[test]
fn quoi_de_neuf() {
    assert_eq!(HISTORIQUE[0].version, env!("CARGO_PKG_VERSION"), "ajouter la nouvelle version à l'historique");
    assert!(HISTORIQUE.windows(2).all(|v| numero(v[0].version) > numero(v[1].version)), "historique mal rangé");
    let e = |version| Etape { version, nom: None, date: "", blocs: &[] };
    let liste = [e("0.13.0"), e("0.12.0"), e("0.11.0")];
    assert_eq!(a_montrer("", false, &liste), None, "première installation");
    assert_eq!(a_montrer("", true, &liste), Some(Journal::Neuf(2)), "avant la 0.12, la version n'était pas notée");
    assert_eq!(a_montrer("0.12.0", true, &liste), Some(Journal::Neuf(1)));
    assert_eq!(a_montrer("0.13.0", true, &liste), None, "déjà vu");
    assert_eq!(a_montrer("0.14.0", true, &liste), None, "retour à une version plus ancienne");
    assert_eq!((pour_ici("W:a", true), pour_ici("W:a", false), pour_ici("b", false)), (Some("a"), None, Some("b")));
}

#[test]
fn jeux_mis_a_jour() {
    let jeu = |id: &str, version: &str| Game { id: id.into(), name: id.to_uppercase(), installed: true, version: version.into(), ..Default::default() };
    let mut st = State::default();
    let rien: (Vec<String>, Vec<String>) = (vec![], vec![]);
    assert_eq!(note_versions(&mut st, &[jeu("a", "1"), jeu("b", "")], 1000), rien, "premier passage : rien à annoncer");
    let attend = Game { update: true, ..jeu("a", "1") };
    assert_eq!(note_versions(&mut st, &[attend.clone()], 1010).1, ["A"]);
    assert_eq!(note_versions(&mut st, &[attend], 1020), rien, "une attente ne se dit qu'une fois");
    assert_eq!(note_versions(&mut st, &[jeu("a", "2")], 1030).0, ["A"]);
    assert_eq!(st.maj.get("a"), Some(&1030));
    assert_eq!(note_versions(&mut st, &[jeu("a", "2")], 1040), rien);
    st.hidden.insert("a".into());
    assert_eq!(note_versions(&mut st, &[jeu("a", "3")], 1050), rien, "un jeu masqué ne prévient pas");
    let parti = Game { installed: false, ..jeu("a", "") };
    note_versions(&mut st, &[parti], 1060);
    assert_eq!(note_versions(&mut st, &[jeu("a", "4")], 1070), rien, "réinstallé, pas mis à jour");
    let noms: Vec<String> = ["A", "B", "C", "D"].map(String::from).into();
    assert_eq!(enumere(&noms), "A, B et 2 autres");
    assert_eq!(enumere(&noms[..3]), "A, B et C");
}

#[test]
fn ordre_des_plateformes() {
    assert_eq!(ordre_plateformes(&[]), [0, 1, 4, 5, 6, 7, 8, 9, 2]);
    assert_eq!(ordre_plateformes(&[2, 2, 99, 1]), [2, 1, 0, 4, 5, 6, 7, 8, 9]);
}

#[test]
fn versions() {
    let u = |v: &str| format!("https://github.com/x/Vrac/releases/tag/{v}");
    assert_eq!(plus_recente(&u("v0.12.1"), "0.12.0").as_deref(), Some("0.12.1"));
    assert_eq!(plus_recente(&u("v0.12.0"), "0.12.0"), None);
    assert_eq!(plus_recente(&u("v0.9.9"), "0.12.0"), None);
    assert_eq!(plus_recente("", "0.12.0"), None);
    assert_eq!(plus_recente(&u("essai"), "0.12.0"), None);
}

#[test]
fn couleurs_visibles() {
    for c in [Color32::BLACK, Color32::from_rgb(0, 0, 90), Color32::from_rgb(60, 0, 0)] {
        assert!(contraste(lisible(c), SURFACE) >= 3.0);
    }
    assert_eq!(lisible(ACCENTS[2].0), ACCENTS[2].0, "une couleur déjà visible ne change pas");
}

#[test]
fn reglages_abimes() {
    let d = std::env::temp_dir().join(format!("vrac-reglages-{}", std::process::id()));
    fs::create_dir_all(&d).unwrap();
    let p = d.join("state.json");
    fs::write(&p, r#"{"favs":["steam:730"]}"#).unwrap();
    assert!(load_state_from(&p).favs.contains("steam:730"));
    fs::write(&p, r#"{"favs":["ste"#).unwrap();
    assert!(load_state_from(&p).favs.contains("steam:730"), "favoris perdus");
    assert!(d.join("state.json.abime").exists());
    fs::remove_dir_all(&d).unwrap();
}

#[test]
fn statut_public_des_amis() {
    let page = |classe: &str, suite: &str| format!(r#"<span class="persona {classe}">Léa</span>{suite}"#);
    assert_eq!(parse_mini(&page("offline", "")), Some((0, String::new(), String::new())));
    assert_eq!(parse_mini(&page("online", r#"<span class="friend_status_online">Online</span>"#)).unwrap().0, 1);
    assert_eq!(parse_mini(&page("online", r#"<span class="friend_status_online">Away</span>"#)).unwrap().0, 3);
    let jeu = r#"<div class="miniprofile_gamesection"><img src="https://x/apps/730/logo.jpg"><span class="miniprofile_game_name">Tom &amp; Jerry</span></div>"#;
    assert_eq!(parse_mini(&page("in-game", jeu)), Some((1, "Tom & Jerry".into(), "730".into())));
    assert_eq!(parse_mini("<html>Erreur</html>"), None);
    assert_eq!((periode(true, 0, true), periode(false, 0, false), periode(true, 2, false), periode(false, 2, true)), (Some(60), Some(120), None, Some(120)));
}

#[test]
fn boutons_de_manette() {
    use Bouton::*;
    assert_eq!(appuyes(0x1000 | 0x0200, 0, 0), [A, Rb]);
    assert_eq!(appuyes(0, -20_000, 20_000), [Haut, Gauche]);
    assert!(appuyes(0, 5_000, -5_000).is_empty());
    let mut r = Repetition::default();
    assert_eq!(r.nouveaux(&[A, Bas], 0.0), [A, Bas]);
    assert!(r.nouveaux(&[A, Bas], 0.2).is_empty());
    assert_eq!(r.nouveaux(&[A, Bas], 0.4), [Bas], "A tenu ne relance pas le jeu");
    r.nouveaux(&[], 0.5);
    assert_eq!(r.nouveaux(&[A], 0.6), [A]);
}

#[test]
fn xml_d_ea() {
    let x = r"<DiPManifest><contentIDs><contentID>194908</contentID></contentIDs><runtime><launcher><filePath>[HKEY_LOCAL_MACHINE\SOFTWARE\Respawn\Apex\Install Dir]r5apex_trial.exe</filePath></launcher><launcher><filePath>[HKEY_LOCAL_MACHINE\SOFTWARE\Respawn\Apex\Install Dir]bin\r5apex.exe</filePath></launcher></runtime></DiPManifest>";
    assert_eq!(installerdata(x), (Some("194908".into()), Some(r"bin\r5apex.exe".into())));
    assert_eq!(installerdata("<filePath>]..\\x.exe</filePath>"), (None, None));
}

#[test]
#[cfg(windows)]
fn boutiques_dans_le_registre() {
    use winreg::{enums::HKEY_CURRENT_USER, RegKey};
    let d = std::env::temp_dir().join(format!("vrac-boutiques-{}", std::process::id()));
    for j in ["gog", "ubi", "ea/__Installer", "steamapps/ubi"] {
        fs::create_dir_all(d.join(j)).unwrap();
    }
    fs::write(d.join("gog/jeu.exe"), "").unwrap();
    fs::write(d.join("ea/fifa.exe"), "").unwrap();
    fs::write(d.join("ea/__Installer/installerdata.xml"), r"<contentID>77</contentID><filePath>[X\Install Dir]fifa.exe</filePath>").unwrap();
    let chemin = format!(r"Software\VracEssai{}", std::process::id());
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let (racine, _) = hkcu.create_subkey(&chemin).unwrap();
    let ecrit = |cle: &str, v: &[(&str, String)]| {
        let (k, _) = racine.create_subkey(cle).unwrap();
        v.iter().for_each(|(n, x)| k.set_value(n, x).unwrap());
    };
    let p = |j: &str| d.join(j).to_string_lossy().into_owned();
    ecrit(r"GOG.com\Games\1207", &[("gameName", "Jeu GOG".into()), ("path", p("gog")), ("exe", p("gog/jeu.exe"))]);
    ecrit(r"GOG.com\Games\1208", &[("gameName", "Extension".into()), ("path", p("gog")), ("exe", p("gog/jeu.exe")), ("dependsOn", "1207".into())]);
    ecrit(r"Ubisoft\Launcher\Installs\635", &[("InstallDir", p("ubi"))]);
    ecrit(r"Ubisoft\Launcher\Installs\636", &[("InstallDir", p("steamapps/ubi"))]);
    ecrit(r"Microsoft\Windows\CurrentVersion\Uninstall\Uplay Install 635", &[("DisplayName", "Jeu Ubisoft".into())]);
    ecrit(r"EA Games\FIFA", &[("Install Dir", p("ea"))]);
    ecrit(r"Microsoft\Windows\CurrentVersion\Uninstall\{fifa}", &[("DisplayName", "FIFA".into()), ("InstallLocation", p("ea"))]);
    fs::create_dir_all(d.join("bnet")).unwrap();
    fs::create_dir_all(d.join("ow")).unwrap();
    fs::write(d.join("bnet/Battle.net.exe"), "").unwrap();
    let retire = |uid: &str| format!(r"C:\ProgramData\Battle.net\Agent\Blizzard Uninstaller.exe --lang=frFR --uid={uid} --displayname=x");
    ecrit(r"Microsoft\Windows\CurrentVersion\Uninstall\Battle.net", &[("DisplayName", "Battle.net".into()), ("InstallLocation", p("bnet")), ("UninstallString", retire("battle.net"))]);
    ecrit(r"Microsoft\Windows\CurrentVersion\Uninstall\Overwatch", &[("DisplayName", "Overwatch".into()), ("InstallLocation", p("ow")), ("UninstallString", retire("prometheus"))]);
    let g = scan_registre(&[racine]);
    hkcu.delete_subkey_all(&chemin).unwrap();
    let mut vu: Vec<(&str, &str, usize)> = g.iter().map(|g| (g.id.as_str(), g.name.as_str(), g.group())).collect();
    vu.sort();
    assert_eq!(vu, [("battlenet:prometheus", "Overwatch", 7), ("ea:77", "FIFA", 5), ("gog:1207", "Jeu GOG", 4), ("ubisoft:635", "Jeu Ubisoft", 6)]);
    assert!(g.iter().any(|g| g.launch_url.ends_with("Battle.net.exe\u{1f}--exec=\"launch Pro\"")));
    assert!(g.iter().any(|g| g.launch_url.ends_with("fifa.exe")) && g.iter().any(|g| g.launch_url == "uplay://launch/635/0"));
    fs::remove_dir_all(&d).unwrap();
}

#[test]
fn statut_garde_si_une_lecture_manque() {
    let mut f = Friend { id: 7, state: Some(1), game: "Steep".into(), ..Default::default() };
    let mut rates = HashMap::new();
    for _ in 0..RATES_MAX {
        note_rate(&mut f, &mut rates);
        assert_eq!((f.state, f.game.as_str()), (Some(1), "Steep"));
    }
    note_rate(&mut f, &mut rates);
    assert_eq!((f.state, f.game.as_str()), (None, ""), "un vieux statut finit par s'effacer");
}

#[test]
fn temps_de_jeu_hors_steam() {
    let d = std::env::temp_dir().join(format!("vrac-temps-{}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    ajoute(&d, "epic:a", 90, 5);
    ajoute(&d, "epic:a", 60, 9);
    ajoute(&d, "epic_a", 30, 7);
    let t = temps_lus(&d);
    assert_eq!((t["epic:a"].secondes, t["epic:a"].dernier, t["epic_a"].secondes, t.len()), (150, 9, 30, 2));
    fs::remove_dir_all(&d).unwrap();
    let c = |p: &str, c: &str| concerne(Path::new(p), Path::new(c));
    assert!(c("/jeux/Doom/bin/doom.exe", "/jeux/Doom") && c("/jeux/x.exe", "/jeux/x.exe"));
    assert!(!c("/jeux/Doom 2/doom.exe", "/jeux/Doom"));
    assert!(c(r"C:\Jeux\Doom\doom.exe", "c:/jeux/doom") || !cfg!(windows));
    assert!(c("/p/Microsoft.4297127D64EC6_8/runtime/bin/javaw.exe", "minecraft") || !cfg!(windows));
    assert!(!c("/apps/Minecraft/Minecraft.exe", "minecraft") && !c("/usr/bin/java", "minecraft"));
}

#[test]
#[cfg(windows)]
fn raccourci_windows() {
    let d = std::env::temp_dir().join(format!("vrac-lnk-{}", std::process::id()));
    fs::create_dir_all(&d).unwrap();
    let l = d.join("essai.lnk");
    let s = format!("$s=(New-Object -ComObject WScript.Shell).CreateShortcut('{}'); $s.TargetPath='C:\\Windows\\System32\\winver.exe'; $s.Save()", l.display());
    assert!(plat::quiet(Command::new("powershell").args(["-NoProfile", "-Command", &s])).status().unwrap().success());
    let vise = raccourci(&fs::read(&l).unwrap()).unwrap();
    assert!(vise.eq_ignore_ascii_case(r"C:\Windows\System32\winver.exe"), "{vise}");
    fs::remove_dir_all(&d).unwrap();
    assert_eq!(raccourci(b"pas un raccourci"), None);
}

#[test]
fn jeux_battlenet_et_xbox() {
    assert_eq!(uid_blizzard(r#""C:\ProgramData\Battle.net\Agent\Blizzard Uninstaller.exe" --lang=frFR --uid=prometheus --displayname="Overwatch""#).as_deref(), Some("prometheus"));
    assert_eq!(uid_blizzard(r"C:\Autre\uninstall.exe --uid=x"), None);
    assert_eq!(famille("Editeur.Jeu_1.2.3.0_x64__8wekyb3d8bbwe").as_deref(), Some("Editeur.Jeu_8wekyb3d8bbwe"));
    let d = std::env::temp_dir().join(format!("vrac-xbox-{}", std::process::id()));
    fs::create_dir_all(&d).unwrap();
    fs::write(d.join("MicrosoftGame.config"), "<Game><!-- <StoreId>FAUX</StoreId> --><ShellVisuals DefaultDisplayName=\"ms-resource:x\"\n Square480x480Logo=\"l.png\"/><StoreId>9ABC</StoreId></Game>").unwrap();
    fs::write(d.join("AppxManifest.xml"), "<Package><Properties><DisplayName>Chats &amp; Chiens</DisplayName></Properties><Application Executable=\"a.exe\" Id=\"Game\"></Application></Package>").unwrap();
    let g = xbox("E.J_1.0_x64__abc", &d).unwrap();
    assert_eq!((g.id.as_str(), g.name.as_str(), g.launch_url.as_str(), g.covers.len()), ("xbox:E.J_abc", "Chats & Chiens", r"shell:AppsFolder\E.J_abc!Game", 2));
    fs::remove_dir_all(&d).unwrap();
    let v = serde_json::json!({"Products":[{"LocalizedProperties":[{"Images":[{"ImagePurpose":"Logo","Uri":"//a/l"},{"ImagePurpose":"Poster","Uri":"//a/p"}]}]}]});
    assert_eq!(image_microsoft(&v, "Poster").as_deref(), Some("https://a/p?w=1920"));
}

#[test]
fn collections_et_plein_ecran() {
    let c = [Collection { nom: "À finir".into(), jeux: HashSet::new() }];
    assert!(nom_libre(&c, "Coop") && !nom_libre(&c, " a FINIR ") && !nom_libre(&c, "  "));
    assert_eq!([(0, 20), (5, 20), (19, 20), (3, 4)].map(|(s, n)| grand::premiere(s, n, 8)), [0, 3, 12, 0]);
}

#[test]
fn messages_ranges() {
    let m = |t: &str, reponse| Message { reponse, ..Message::new(Image::Jeu("a".into()), t, "") };
    let mut pile = vec![];
    for x in [m("ami", false), m("lancement", true), m("maj", false), m("masqué", true)] {
        range_message(&mut pile, x);
    }
    let titres: Vec<&str> = pile.iter().map(|m| m.titre.as_str()).collect();
    assert_eq!(titres, ["masqué", "ami", "maj"], "une réponse remplace la précédente et passe devant");
}

#[test]
fn croix_des_messages() {
    let parti = |fin: f64| fin < 11.0;
    assert!(parti(fin_message(f64::INFINITY, 10.0, true, true)), "la croix ferme, même avec la souris dessus et sans limite de temps");
    assert!(parti(fin_message(14.0, 10.0, true, true)));
    assert_eq!(fin_message(10.5, 10.0, false, true), 12.0, "sous la souris, la carte reste");
    assert_eq!(fin_message(10.1, 10.0, false, true), 10.1, "déjà en train de partir");
    assert_eq!(fin_message(14.0, 10.0, false, false), 14.0);
}

#[test]
fn plateforme_suivante() {
    // Le jeu 8 est un favori : il est en tête et dans sa plateforme.
    let ordre = [(100, 4), (100, 8), (0, 7), (0, 8), (0, 9), (1, 2)];
    assert_eq!(autre_section(&ordre, (100, 8), true), Some((0, 7)));
    assert_eq!(autre_section(&ordre, (0, 8), true), Some((1, 2)), "depuis la plateforme, pas depuis les favoris");
    assert_eq!(autre_section(&ordre, (1, 2), true), Some((1, 2)), "déjà dans la dernière");
    assert_eq!(autre_section(&ordre, (0, 9), false), Some((0, 7)), "d'abord le début de la sienne");
    assert_eq!(autre_section(&ordre, (0, 7), false), Some((100, 4)));
    assert_eq!(autre_section(&ordre, (100, 4), false), Some((100, 4)));
    assert_eq!(autre_section(&ordre, (5, 5), true), None, "dans une section repliée");
}

#[test]
fn choix_garde_avec_les_favoris() {
    assert_eq!(suit_favori(Some(7), 3, true), Some(8), "un favori de plus au-dessus");
    assert_eq!(suit_favori(Some(7), 3, false), Some(6));
    assert_eq!(suit_favori(Some(1), 3, true), Some(1));
    assert_eq!(suit_favori(None, 3, true), None);
}

#[test]
fn fichier_de_la_mise_a_jour() {
    let h = "AB".repeat(32);
    let r = |url: &str, digest: serde_json::Value, size: u64| serde_json::json!({"assets":[{"name":"autre.zip"},{"name":"v.zip","browser_download_url":url,"digest":digest,"size":size}]});
    let lis = |v| maj::fichier(&v, "v.zip", "https://bon/");
    let bon = format!("sha256:{h}");
    assert_eq!(lis(r("https://bon/v.zip", bon.clone().into(), 9)), Some(maj::Fichier { url: "https://bon/v.zip".into(), taille: 9, sha256: h.to_lowercase() }));
    assert_eq!(lis(r("https://mauvais/v.zip", bon.clone().into(), 9)), None, "une autre adresse");
    assert_eq!(lis(r("https://bon/v.zip", serde_json::Value::Null, 9)), None, "sans empreinte");
    assert_eq!(lis(r("https://bon/v.zip", "sha256:12".into(), 9)), None);
    assert_eq!(lis(r("https://bon/v.zip", bon.into(), 900_000_000)), None, "trop gros");
}

#[test]
fn remplace_le_programme() {
    let d = std::env::temp_dir().join(format!("vrac-maj-{}", std::process::id()));
    fs::create_dir_all(&d).unwrap();
    let (exe, neuf) = (d.join("Vrac.exe"), d.join("neuf"));
    fs::write(&exe, "ancien").unwrap();
    fs::write(&neuf, "abc").unwrap();
    assert_eq!(maj::empreinte(&neuf).unwrap(), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    assert!(maj::remplace(&exe, &d.join("absent")).is_err());
    assert_eq!(fs::read_to_string(&exe).unwrap(), "ancien", "raté : rien n'a bougé");
    maj::remplace(&exe, &neuf).unwrap();
    assert_eq!(fs::read_to_string(&exe).unwrap(), "abc");
    fs::write(d.join("Vrac.exe.ancienne-note.txt"), "à lui").unwrap();
    maj::nettoie(&exe);
    let mut reste: Vec<String> = fs::read_dir(&d).unwrap().map(|f| f.unwrap().file_name().to_string_lossy().into_owned()).collect();
    reste.sort();
    assert_eq!(reste, ["Vrac.exe", "Vrac.exe.ancienne-note.txt", "neuf"], "seuls les restes de Vrac partent");
    fs::remove_dir_all(&d).unwrap();
}

#[test]
fn nouveau_lanceur_epic() {
    let d = std::env::temp_dir().join(format!("vrac-epic-{}", std::process::id()));
    let ecris = |f: &str, t: &str| {
        let f = d.join(f);
        fs::create_dir_all(f.parent().unwrap()).unwrap();
        fs::write(f, t).unwrap();
    };
    assert!(scan_epic_neuf(&d).is_empty(), "ancien lanceur : rien à lire ici");
    ecris("installations.jsonl", r#"{"version":1,"entries":2}
{"installationId":"A","complete":false,"dir":"C:\\Jeux\\Un","namespace":"n1","itemId":"i1","artifactId":"Un","version":"1","pendingVersion":"2"}
{"installationId":"B","complete":true,"dir":"C:\\Jeux\\Parti","namespace":"n2","itemId":"i2","artifactId":"Parti","version":"1"}
{"installationId":"A","complete":true,"dir":"C:\\Jeux\\Un","namespace":"n1","itemId":"i1","artifactId":"Un","version":"2"}
{"installationId":"B","deleted":true}
{"installationId":"C","complete":true,"parentInstallationId":"A","dir":"C:\\Jeux\\Un","namespace":"n1","itemId":"i3","artifactId":"Extension","version":"1"}
{"installationId":"D","complete":true,"dir":"C:\\UE","namespace":"ue","itemId":"i4","artifactId":"UE_5.9","version":"1"}
{"installationId":"E","complete":false,"dir":"C:\\Jeux\\Sans fiche","namespace":"n5","itemId":"i5","artifactId":"Cinq"}
{"installationId":"F","complete":false,"dir":"C:\\Jeux\\Six","namespace":"n6","itemId":"i6","artifactId":"Six","version":"1"}
{"installationId":"A","comp"#);
    ecris("cache/prod/catalog-cache.json", r#"{"items":{"i1":{"item":{"id":"i1","namespace":"n1","title":"Le Un®","categories":[{"path":"games"}],"releaseInfo":[{"appId":"Un"}],"keyImages":[{"type":"DieselGameBoxTall","url":"https://e/1.jpg"}]}}}}"#);
    ecris("cache/prod/account/x/library-cache.json", r#"{"items":[
        {"appId":{"namespaceId":"n1","itemId":"i1","appName":"Un"},"recordType":"APPLICATION","title":"Le Un","owned":true},
        {"appId":{"namespaceId":"n7","itemId":"i7","appName":"Sept"},"recordType":"APPLICATION","title":"Sept","owned":true},
        {"appId":{"namespaceId":"n8","itemId":"i8","appName":"Huit"},"recordType":"APPLICATION","title":"Huit","owned":false}]}"#);
    ecris("cache/prod/account/x/playtime-cache.json", r#"{"items":[{"artifactId":"Un","totalTime":23435}]}"#);
    ecris("cache/disk-size-cache.json", r#"{"entries":[{"app_id":{"appName":"Un"},"bytes":500.0}]}"#);
    ecris("last-played.json", r#"{"x":{"n1:i1:Un":"2026-12-11T21:53:36.837+00:00"}}"#);
    let v = scan_epic_neuf(&d);
    let etat: Vec<_> = v.iter().map(|g| (g.id.as_str(), g.name.as_str(), g.installed, g.update, g.downloading)).collect();
    #[cfg(windows)]
    assert_eq!(etat, [("epic:Un", "Le Un", true, false, false), ("epic:Cinq", "Sans fiche", false, false, true), ("epic:Six", "Six", true, true, false), ("epic:Sept", "Sept", false, false, false)]);
    assert_eq!(etat.len(), 4);
    assert_eq!((v[0].version.as_str(), v[0].playtime, v[0].size, v[0].last_played), ("2", 390, 500, 1_797_026_016));
    assert_eq!(v[0].launch_url, "com.epicgames.launcher://apps/n1%3Ai1%3AUn?action=launch&silent=true");
    assert_eq!((date_iso("1970-01-01T00:00:00Z"), date_iso("2024-02-29T00:00:00Z"), date_iso("n'importe quoi")), (0, 1_709_164_800, 0));
    fs::remove_dir_all(&d).unwrap();
}

#[test]
fn langue_du_systeme() {
    for (code, attendu) in [("fr", true), ("fr-FR", true), ("fr_CA.UTF-8", true), ("en-US", false), ("C.UTF-8", false), ("fro", false), ("", false)] {
        assert_eq!(francais(code), attendu, "{code}");
    }
}

#[test]
fn tout_est_traduit() {
    let mut textes: Vec<&str> = vec![CLE_REFUSEE, plat::REGLAGE_ANIMATIONS, plat::PROGRAMME, plat::TROUVES_SEULS, plat::TROUSSEAU, "Autres"];
    textes.extend(ACCENTS.iter().map(|a| a.1));
    textes.extend(DISPOSITIONS.iter().flat_map(|d| [d.0, d.1]));
    for e in HISTORIQUE {
        textes.push(e.date);
        for (titre, lignes) in e.blocs {
            textes.push(titre);
            textes.extend(lignes.iter().filter_map(|t| pour_ici(t, true)));
        }
    }
    for t in textes.into_iter().filter(|t| !t.is_empty()) {
        assert!(traduction(t).is_some(), "pas de texte anglais pour : {t}");
    }
}
