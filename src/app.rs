use crate::*;

pub(crate) const PAGE_JEUX: usize = 0;
pub(crate) const PAGE_PROFIL: usize = 1;
pub(crate) const PAGE_REGLAGES: usize = 2;
pub(crate) const BARRE_H: f32 = 76.0;
pub(crate) const MARGE: f32 = 32.0;

pub(crate) struct App {
    pub(crate) games: Vec<Game>,
    pub(crate) tex: HashMap<String, TextureHandle>,
    pub(crate) requested: HashMap<String, f64>,
    pub(crate) missing: HashSet<String>,
    pub(crate) jobs: mpsc::Sender<Job>,
    pub(crate) rx: mpsc::Receiver<(String, Option<ColorImage>)>,
    pub(crate) popup_at_press: bool,
    pub(crate) last_play: Option<(String, f64)>,
    pub(crate) scan_rx: Option<mpsc::Receiver<Vec<Game>>>,
    pub(crate) last_scan: f64,
    pub(crate) was_focused: bool,
    pub(crate) pick_tx: mpsc::Sender<(Pick, String)>,
    pub(crate) pick_rx: mpsc::Receiver<(Pick, String)>,
    pub(crate) query: String,
    pub(crate) focus_search: bool,
    pub(crate) sel: Option<usize>,
    pub(crate) sel_moved: bool,
    pub(crate) filter: Filter,
    pub(crate) st: State,
    pub(crate) messages: Vec<Message>,
    pub(crate) numero: u64,
    /// Le jeu ouvert dans la disposition « Bibliothèque ».
    pub(crate) choisi: Option<String>,
    /// La section où il a été choisi : un favori est aussi dans sa plateforme.
    pub(crate) section: Option<usize>,
    /// LB ou RB : la plateforme d'avant ou d'après dans la liste.
    pub(crate) saut: Option<bool>,
    /// Onglet ouvert dans les Réglages.
    pub(crate) reglages: usize,
    pub(crate) persona: String,
    pub(crate) avatar: Option<TextureHandle>,
    pub(crate) diag: Vec<(bool, String)>,
    pub(crate) friends: Vec<Friend>,
    pub(crate) friends_live: bool,
    pub(crate) friends_err: Option<String>,
    pub(crate) friends_rx: mpsc::Receiver<FriendsMsg>,
    pub(crate) friends_gen: Arc<AtomicUsize>,
    pub(crate) friends_open: bool,
    pub(crate) key_edit: String,
    pub(crate) api_key: String,
    pub(crate) key_stored: bool,
    pub(crate) key_rx: Option<mpsc::Receiver<(String, bool)>>,
    pub(crate) view: Option<(usize, usize, String, u8, usize, Option<String>)>,
    pub(crate) shown: HashMap<String, f64>,
    pub(crate) kbd_at: f64,
    pub(crate) fade_t0: f64,
    pub(crate) hero_t0: f64,
    pub(crate) hero_id: Option<String>,
    pub(crate) fade_all: bool,
    pub(crate) scan_t0: f64,
    pub(crate) spin_stop: Option<(f32, f64)>,
    pub(crate) spin_from: f32,
    pub(crate) bandeau: Option<String>,
    pub(crate) tried: HashSet<String>,
    pub(crate) sys_motion: u8,
    pub(crate) motion_rx: mpsc::Receiver<u8>,
    /// Fenêtre native (HWND sous Windows), pour le flou Acrylique.
    pub(crate) fenetre: isize,
    pub(crate) flou: bool,
    /// Dernier affichage de chaque image, pour libérer celles qu'on ne voit plus.
    pub(crate) vues: HashMap<String, f64>,
    pub(crate) menage: f64,
    pub(crate) manette_rx: mpsc::Receiver<Bouton>,
    pub(crate) boutons: Vec<Bouton>,
    pub(crate) version_rx: Option<mpsc::Receiver<String>>,
    pub(crate) version: Option<String>,
    pub(crate) maj: Option<Maj>,
    pub(crate) hasard: Option<String>,
    pub(crate) remonte: bool,
    /// Réglage « Ouvrir en plein écran » : au démarrage, laisse un instant à la manette pour être vue.
    pub(crate) attend_manette: bool,
    /// Classique : hauteur de grande image encore visible au-dessus des jeux, à l'image d'avant.
    pub(crate) ecart: f32,
    /// Classique : la page monte vers les jeux. (hauteur au départ, début)
    pub(crate) montee: Option<(f32, f64)>,
    /// Jeux installés affichés en ce moment : le tirage au sort se fait parmi eux.
    pub(crate) candidats: Vec<String>,
    /// Amis en train de jouer à un jeu de la bibliothèque : identifiant du jeu -> amis.
    pub(crate) joueurs: HashMap<String, Vec<Friend>>,
    pub(crate) ami_cherche: String,
    /// Collection affichée, par son nom.
    pub(crate) collection: Option<String>,
    pub(crate) creation: Option<Creation>,
    pub(crate) journal: Option<Journal>,
    pub(crate) glisse: Glisse,
    pub(crate) molette: f32,
    /// Décor d'avant, décor affiché, heure du changement.
    pub(crate) decor: (String, String, f64),
    /// Les tuiles du collage, dans l'ordre de la liste.
    pub(crate) tuiles: Vec<egui::Rect>,
    /// Plein écran manette, et le jeu choisi : (rangée, place dans la rangée).
    pub(crate) grand: bool,
    pub(crate) grand_sel: (usize, usize),
    #[cfg(feature = "essais")]
    pub(crate) essais: essais::Essais,
}
/// La carte choisie au clavier reste la même quand la rangée des favoris, au-dessus, gagne ou perd un jeu.
pub(crate) fn suit_favori(sel: Option<usize>, favoris: usize, ajoute: bool) -> Option<usize> {
    sel.map(|s| if s < favoris { s } else if ajoute { s + 1 } else { s.saturating_sub(1) })
}

impl App {
    pub(crate) fn new(cc: &eframe::CreationContext<'_>, deja_installe: bool) -> Self {
        {
            let mut fonts = egui::FontDefinitions::default();
            let mut ajouter = |nom: &str, octets: &'static [u8]| {
                fonts.font_data.insert(nom.into(), std::sync::Arc::new(egui::FontData::from_static(octets)));
            };
            ajouter("schibsted", include_bytes!("../assets/fonts/SchibstedGrotesk-Regular.ttf"));
            ajouter("schibsted-gras", include_bytes!("../assets/fonts/SchibstedGrotesk-Bold.ttf"));
            ajouter("schibsted-titre", include_bytes!("../assets/fonts/SchibstedGrotesk-ExtraBold.ttf"));
            let repli = fonts.families[&egui::FontFamily::Proportional].clone();
            fonts.families.get_mut(&egui::FontFamily::Proportional).unwrap().insert(0, "schibsted".into());
            fonts.families.insert(gras(), std::iter::once("schibsted-gras".to_string()).chain(repli.clone()).collect());
            fonts.families.insert(titre(), std::iter::once("schibsted-titre".to_string()).chain(repli).collect());
            cc.egui_ctx.set_fonts(fonts);
        }
        let mut st = load_state();
        st.page = st.page.min(2);
        if st.tab != TOUT && !PLATEFORMES.iter().any(|p| p.0 == st.tab) {
            st.tab = TOUT;
        }
        st.plateformes = ordre_plateformes(&st.plateformes);
        st.sort = st.sort.min(3);
        st.on_launch = st.on_launch.min(2);
        st.motion = st.motion.map(|m| m.min(2));
        st.transparence = if st.transparence.is_finite() { st.transparence.clamp(0.0, 1.0) } else { 0.5 };
        let sys_motion = plat::system_motion();
        MOUVEMENT.store(niveau(&st, sys_motion), Relaxed);
        let (motion_tx, motion_rx) = mpsc::channel();
        {
            let ctx = cc.egui_ctx.clone();
            plat::watch_motion(sys_motion, move |m| {
                let _ = motion_tx.send(m);
                ctx.request_repaint();
            });
        }
        let (api_key, key_stored) = (st.api_key.clone(), false);
        let (key_tx, key_rx) = mpsc::channel();
        {
            let (pending, ctx) = (st.api_key.clone(), cc.egui_ctx.clone());
            std::thread::spawn(move || {
                let found = if pending.is_empty() {
                    plat::key_load().map(|k| (k, true))
                } else {
                    Some((pending.clone(), plat::key_save(&pending)))
                };
                if let Some(f) = found {
                    let _ = key_tx.send(f);
                }
                drop(key_tx);
                ctx.request_repaint();
            });
        }
        let journal = a_montrer(&st.version_vue, deja_installe, HISTORIQUE);
        if journal.is_none() {
            st.version_vue = env!("CARGO_PKG_VERSION").into();
        }
        st.disposition = st.disposition.min(DISPOSITIONS.len() - 1);
        st.accent = st.accent.min(ACCENTS.len() - 1);
        st.card_w = if st.card_w.is_finite() { st.card_w.clamp(120.0, 260.0) } else { 170.0 };
        cc.egui_ctx.set_theme(egui::ThemePreference::Dark);
        apply_theme(&cc.egui_ctx, accent_of(&st));
        // La première recherche se fait en arrière-plan (fin de cette fonction) : la fenêtre s'ouvre tout de suite.
        let games = vec![];
        let (jobs, rx) = spawn_loader(cc.egui_ctx.clone());
        let (pick_tx, pick_rx) = mpsc::channel();
        let (persona, avatar) = steam_profile();
        let avatar = avatar.and_then(|p| open_image(&p)).map(|i| {
            let i = i.to_rgba8();
            cc.egui_ctx.load_texture("avatar", color_image(i), egui::TextureOptions::LINEAR)
        });
        let friends_gen = Arc::new(AtomicUsize::new(0));
        let friends_rx = spawn_friends(cc.egui_ctx.clone(), api_key.clone(), st.amis_statut, friends_gen.clone());
        let key_edit = api_key.clone();
        let version_rx = (st.nouvelle_version && plat::paquet().is_none()).then(|| spawn_version(cc.egui_ctx.clone()));
        let mut app = App {
            games,
            tex: HashMap::new(),
            requested: HashMap::new(),
            missing: HashSet::new(),
            jobs,
            rx,
            popup_at_press: false,
            last_play: None,
            scan_rx: None,
            last_scan: 0.0,
            was_focused: true,
            pick_tx,
            pick_rx,
            query: String::new(),
            focus_search: false,
            sel: None,
            sel_moved: false,
            filter: Filter::All,
            st,
            messages: vec![],
            numero: 0,
            choisi: None,
            section: None,
            saut: None,
            reglages: 0,
            persona,
            avatar,
            diag: vec![],
            friends: vec![],
            friends_live: false,
            friends_err: None,
            friends_rx,
            friends_gen,
            friends_open: false,
            key_edit,
            api_key,
            key_stored,
            key_rx: Some(key_rx),
            view: None,
            shown: HashMap::new(),
            kbd_at: -1.0,
            fade_t0: -1.0,
            hero_t0: -1.0,
            hero_id: None,
            fade_all: false,
            scan_t0: 0.0,
            spin_stop: None,
            spin_from: 0.0,
            bandeau: None,
            tried: HashSet::new(),
            sys_motion,
            motion_rx,
            fenetre: plat::native_window(cc),
            flou: false,
            vues: HashMap::new(),
            menage: 0.0,
            manette_rx: spawn_manette(cc.egui_ctx.clone()),
            boutons: vec![],
            version_rx,
            version: None,
            maj: None,
            hasard: None,
            remonte: false,
            attend_manette: false,
            ecart: f32::INFINITY,
            montee: None,
            candidats: vec![],
            joueurs: HashMap::new(),
            ami_cherche: String::new(),
            collection: None,
            creation: None,
            journal,
            glisse: Glisse::default(),
            molette: 0.0,
            decor: (String::new(), String::new(), 0.0),
            tuiles: vec![],
            grand: false,
            grand_sel: (0, 0),
            #[cfg(feature = "essais")]
            essais: Default::default(),
        };
        app.diag = setup_lines();
        app.apply_effects();
        app.rescan(&cc.egui_ctx);
        if app.st.grand_au_demarrage && cfg!(windows) {
            app.attend_manette = true;
        }
        app
    }

    /// Fond transparent (flouté sous Windows 11) et animations, ou rien du tout.
    pub(crate) fn apply_effects(&mut self) {
        self.flou = plat::backdrop(self.fenetre, self.st.effects);
        self.apply_alpha();
        MOUVEMENT.store(niveau(&self.st, self.sys_motion), Relaxed);
    }

    /// Opacité du fond selon le curseur « Transparence ». Avec le flou de Windows 11 on
    /// peut descendre plus bas : ce qui est derrière reste flou, donc le texte reste lisible.
    pub(crate) fn apply_alpha(&self) {
        let t = self.st.transparence;
        let f = match (self.st.effects, self.flou) {
            (false, _) => 255.0,
            (true, true) => 230.0 - 160.0 * t,
            (true, false) => 250.0 - 90.0 * t,
        };
        FOND_A.store(f.round() as u8, Relaxed);
    }

    pub(crate) fn restart_friends(&mut self, ctx: &egui::Context) {
        self.friends_gen.fetch_add(1, Relaxed);
        self.friends_err = None;
        self.friends_rx = spawn_friends(ctx.clone(), self.api_key.clone(), self.st.amis_statut, self.friends_gen.clone());
    }

    pub(crate) fn rescan(&mut self, ctx: &egui::Context) {
        if self.scan_rx.is_some() {
            return;
        }
        self.sys_motion = plat::system_motion();
        MOUVEMENT.store(niveau(&self.st, self.sys_motion), Relaxed);
        let (tx, rx) = mpsc::channel();
        let (custom, ctx2) = (self.st.custom.clone(), ctx.clone());
        std::thread::spawn(move || {
            let _ = tx.send(scan_all(&custom));
            ctx2.request_repaint();
        });
        // Relancée en plein tour, la flèche repart d'où elle est.
        let now = ctx.input(|i| i.time);
        self.spin_from = self.spin(ctx, now).unwrap_or(0.0) % TAU;
        self.scan_t0 = now;
        self.scan_rx = Some(rx);
    }

    pub(crate) fn image(&mut self, now: f64, key: String, kind: Kind, srcs: impl FnOnce() -> (Vec<Src>, Vec<Src>)) -> Option<TextureHandle> {
        if let Some(t) = self.tex.get(&key) {
            self.vues.insert(key, now);
            return Some(t.clone());
        }
        if !self.requested.contains_key(&key) && !self.missing.contains(&key) {
            let (srcs, fallback) = srcs();
            if srcs.is_empty() && fallback.is_empty() {
                self.missing.insert(key);
            } else {
                self.requested.insert(key.clone(), now);
                let _ = self.jobs.send(Job { key, srcs, fallback, kind });
            }
        }
        None
    }

    /// Au-delà de 120 images, oublie celles qui n'ont pas été affichées depuis 20 s (elles seront relues au besoin).
    pub(crate) fn libere_images(&mut self, now: f64) {
        if now - self.menage < 5.0 {
            return;
        }
        self.menage = now;
        if self.tex.len() > 120 {
            let vues = &self.vues;
            self.tex.retain(|k, _| vues.get(k).is_some_and(|t| now - t < 20.0));
        }
        let tex = &self.tex;
        self.vues.retain(|k, _| tex.contains_key(k));
    }

    /// Bibliothèque Steam illisible : le message reste tant que ça dure.
    fn avis(&self, ui: &mut egui::Ui, accent: Color32) {
        if LIBRARY_UNREADABLE.load(Relaxed) && self.games.iter().any(|g| g.store == Store::Steam) {
            egui::Frame::new().fill(SURFACE).stroke(egui::Stroke::new(1.0, accent)).corner_radius(10.0).inner_margin(12.0).show(ui, |ui| {
                ui.label(RichText::new(ln("La bibliothèque complète de Steam n'a pas pu être lue : seuls les jeux installés sont affichés. Lance Steam, attends qu'il soit prêt, puis appuie sur F5.\nSi ça continue, Steam a changé le format de ses fichiers : il faut une nouvelle version de Vrac.", "Your full Steam library couldn't be read: only installed games are shown. Start Steam, wait until it's ready, then press F5.\nIf it keeps happening, Steam has changed its file format and Vrac needs a new version.")).color(Color32::WHITE));
            });
        }
    }

    /// Le jeu de la bibliothèque auquel joue cet ami.
    pub(crate) fn jeu_de(&self, f: &Friend) -> Option<usize> {
        if f.game.is_empty() {
            return None;
        }
        let (id, nom) = (format!("steam:{}", f.appid), plie(&f.game));
        self.games.iter().position(|g| g.id == id).or_else(|| self.games.iter().position(|g| plie(&g.name) == nom))
    }

    pub(crate) fn range_joueurs(&mut self) {
        let mut j: HashMap<String, Vec<Friend>> = HashMap::new();
        for f in &self.friends {
            if let Some(i) = self.jeu_de(f) {
                j.entry(self.games[i].id.clone()).or_default().push(f.clone());
            }
        }
        self.joueurs = j;
    }

    pub(crate) fn tire_au_sort(&mut self, ctx: &egui::Context) {
        let choix: Vec<&String> = self.candidats.iter().filter(|c| Some(*c) != self.hasard.as_ref()).collect();
        if choix.is_empty() {
            self.rate(ln("Rien à tirer au sort", "Nothing to pick from"), ln("Aucun autre jeu installé dans cette liste.", "No other installed game in this list."));
            return;
        }
        let graine = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_nanos() as u64);
        // splitmix64 : les nanosecondes seules avancent par paliers de 100 sous Windows.
        let mut z = graine.wrapping_add(0x9e37_79b9_7f4a_7c15);
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        self.hasard = Some(choix[((z ^ (z >> 31)) % choix.len() as u64) as usize].clone());
        self.hero_t0 = ctx.input(|i| i.time);
        if self.en_vitrine() {
            self.sel = None;
        } else if self.st.disposition == BIBLIOTHEQUE {
            self.choisi = self.hasard.clone();
            if let Some(i) = self.games.iter().position(|g| Some(&g.id) == self.hasard.as_ref()) {
                self.deplie(i);
            }
        }
    }

    pub(crate) fn cover_srcs(g: &Game) -> Vec<Src> {
        let mut srcs = vec![Src::File(custom_cover(&g.id))];
        srcs.extend(g.covers.iter().cloned());
        srcs
    }

    pub(crate) fn cover(&mut self, now: f64, i: usize) -> Option<TextureHandle> {
        let g = &self.games[i];
        let (id, srcs) = (g.id.clone(), Self::cover_srcs(g));
        self.image(now, id, Kind::Cover, || (srcs, vec![]))
    }

    pub(crate) fn alpha(&mut self, ctx: &egui::Context, key: &str) -> f32 {
        let Some(&t0) = self.shown.get(key) else { return 1.0 };
        let a = since(ctx, t0, 0.2);
        if a >= 1.0 {
            self.shown.remove(key);
        }
        a
    }

    /// Angle de la flèche « Rescanner », ou rien si elle est au repos.
    pub(crate) fn spin(&self, ctx: &egui::Context, now: f64) -> Option<f32> {
        if !moves() {
            return None;
        }
        let angle = if self.scan_rx.is_some() {
            Some(self.spin_from + fleche_tourne((now - self.scan_t0) as f32))
        } else {
            self.spin_stop.and_then(|(a, t0)| fleche_finit(a, (now - t0) as f32))
        };
        if angle.is_some() {
            ctx.request_repaint();
        }
        angle
    }

    pub(crate) fn forget(&mut self, key: &str) {
        self.tex.remove(key);
        self.requested.remove(key);
        self.missing.remove(key);
    }

    pub(crate) fn forget_game(&mut self, id: &str) {
        for k in [id.to_string(), format!("hero:{id}")] {
            self.forget(&k);
        }
    }

    pub(crate) fn last(&self, g: &Game) -> u64 {
        g.last_played.max(*self.st.last.get(&g.id).unwrap_or(&0))
    }

    pub(crate) fn act(&mut self, ctx: &egui::Context, i: usize, a: Act) {
        if matches!(a, Act::Autre) {
            self.tire_au_sort(ctx);
            return;
        }
        let g = self.games[i].clone();
        let steam_id = g.id.trim_start_matches("steam:");
        match a {
            Act::Autre => {}
            Act::NouvelleCollection => self.creation = Some(Creation { nom: String::new(), jeu: Some(g.id) }),
            Act::Ranger(k) => {
                if let Some(c) = self.st.collections.get_mut(k) {
                    let ajoute = !c.jeux.remove(&g.id);
                    let t = lf!("{} « {} »", "{} “{}”", if ajoute { ln("Ajouté à", "Added to") } else { ln("Retiré de", "Removed from") }, c.nom);
                    if ajoute {
                        c.jeux.insert(g.id.clone());
                    }
                    self.dit(Some(&g), &g.name, t);
                }
            }
            Act::Play => {
                if g.store == Store::Other && !g.launch_url.contains("shell:") && !Path::new(&g.launch_url).exists() {
                    self.rate(lf!("{} introuvable", "{} not found", g.name), ln("Le programme a été déplacé ou supprimé.", "The program was moved or deleted."));
                    return;
                }
                let t = ctx.input(|i| i.time);
                if self.last_play.as_ref().is_some_and(|(id, at)| *id == g.id && t - at < 3.0) {
                    return;
                }
                self.last_play = Some((g.id.clone(), t));
                self.dit(Some(&g), &g.name, if g.installed { ln("Lancement…", "Starting…") } else { ln("Installation demandée", "Install requested") });
                open_url(if g.installed { &g.launch_url } else { &g.install_url });
                if g.installed {
                    if self.st.compter {
                        suis(&g);
                    }
                    self.st.last.insert(g.id, now());
                    // En plein écran manette, Vrac reste derrière le jeu : sinon il faudrait se lever pour le rouvrir.
                    match if self.grand { 0 } else { self.st.on_launch } {
                        1 => ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true)),
                        2 => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
                        _ => {}
                    }
                }
            }
            Act::Fav => {
                if !self.st.favs.remove(&g.id) {
                    self.st.favs.insert(g.id);
                }
            }
            Act::Hide => {
                if !self.st.hidden.remove(&g.id) {
                    self.st.hidden.insert(g.id.clone());
                    let m = Message::new(Image::Jeu(g.id.clone()), &g.name, ln("N'apparaît plus dans Vrac", "No longer shown in Vrac"));
                    self.annonce(Message { reponse: true, ..m }.bouton(ln("Annuler", "Cancel"), Geste::Jeu(g.id, Act::Hide)));
                }
            }
            Act::Folder => match g.dir.as_deref().map(backslashes).filter(|d| d.is_dir()) {
                Some(d) => plat::open(&d.to_string_lossy()),
                None => self.rate(ln("Dossier introuvable", "Folder not found"), lf!("Le dossier de {} n'est plus à sa place.", "The folder for {} is no longer there.", g.name)),
            },
            Act::StorePage => match g.store {
                Store::Steam => open_url(&format!("steam://store/{steam_id}")),
                Store::Gog => open_url(&format!("https://www.gog.com/fr/games?query={}", plie(&g.name).replace(' ', "%20"))),
                _ => {
                    let q: String = g.name.chars().map(|c| if c.is_alphanumeric() { c.to_string() } else { "%20".into() }).collect();
                    open_url(&format!("https://store.epicgames.com/fr/browse?q={q}"));
                }
            },
            Act::Uninstall => open_url(&format!("steam://uninstall/{steam_id}")),
            Act::Cover => pick_file(Pick::Cover(g.id), self.pick_tx.clone(), ctx.clone()),
            Act::CoverReset => {
                let _ = fs::remove_file(custom_cover(&g.id));
                self.forget_game(&g.id);
            }
        }
        save_state(&self.st);
    }

    pub(crate) fn game_menu(&self, resp: &egui::Response, i: usize) -> Option<Act> {
        let g = &self.games[i];
        let fav = self.st.favs.contains(&g.id);
        let hidden = self.st.hidden.contains(&g.id);
        let mut act = None;
        resp.context_menu(|ui| {
            let has_custom = custom_cover(&g.id).exists();
            let mut item = |ui: &mut egui::Ui, label: &str, a: Act| {
                if ui.button(label).clicked() {
                    act = Some(a);
                    ui.close();
                }
            };
            item(ui, if g.installed { ln("Lancer", "Play") } else { ln("Installer", "Install") }, Act::Play);
            item(ui, if fav { ln("Retirer des favoris", "Remove from favourites") } else { ln("Ajouter aux favoris", "Add to favourites") }, Act::Fav);
            let rangement = self.menu_collections(ui, &g.id);
            ui.separator();
            if g.dir.is_some() {
                item(ui, ln("Ouvrir le dossier du jeu", "Open game folder"), Act::Folder);
            }
            if matches!(g.store, Store::Steam | Store::Epic | Store::Gog) {
                item(ui, ln("Page du magasin", "Store page"), Act::StorePage);
            }
            item(ui, ln("Changer la pochette…", "Change cover…"), Act::Cover);
            if has_custom {
                item(ui, ln("Remettre la pochette d'origine", "Restore original cover"), Act::CoverReset);
            }
            ui.separator();
            item(ui, if hidden { ln("Réafficher", "Show again") } else { ln("Masquer ce jeu", "Hide this game") }, Act::Hide);
            if g.installed && g.store == Store::Steam {
                item(ui, ln("Désinstaller…", "Uninstall…"), Act::Uninstall);
            }
            act = rangement.or(act);
        });
        act
    }
}

impl eframe::App for App {
    fn raw_input_hook(&mut self, ctx: &egui::Context, raw: &mut egui::RawInput) {
        #[cfg(feature = "essais")]
        self.essais.avance(ctx, raw);
        #[cfg(feature = "essais")]
        for a in std::mem::take(&mut self.essais.annonces) {
            let (quoi, reste) = a.split_once(' ').unwrap_or((&a, ""));
            let v: Vec<String> = reste.split(';').map(str::to_string).collect();
            match quoi {
                "ami" => self.annonce_ami(v[0].clone(), v[1].clone()),
                "maj" => self.annonce_jeux(&v, true),
                "attente" => self.annonce_jeux(&v, false),
                _ => self.rate(&v[0], &v[1]),
            }
        }
        #[cfg(feature = "essais")]
        let recus = self.manette_rx.try_iter().chain(std::mem::take(&mut self.essais.boutons));
        #[cfg(not(feature = "essais"))]
        let recus = self.manette_rx.try_iter();
        for b in recus {
            match b.touche() {
                Some(key) => raw.events.extend([true, false].map(|pressed| egui::Event::Key { key, physical_key: None, pressed, repeat: false, modifiers: Default::default() })),
                None => self.boutons.push(b),
            }
        }
        let maxi = raw.viewports.get(&raw.viewport_id).and_then(|v| v.maximized).unwrap_or(false);
        let Some(r) = raw.screen_rect.filter(|_| cfg!(windows) && !maxi) else { return };
        let mut start = None;
        raw.events.retain(|e| match e {
            egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: true, .. } => match edge_dir(*pos, r) {
                Some((d, _)) => {
                    start = Some(d);
                    false
                }
                None => true,
            },
            _ => true,
        });
        if let Some(d) = start {
            ctx.send_viewport_cmd(egui::ViewportCommand::BeginResize(d));
        }
    }

    fn clear_color(&self, _: &egui::Visuals) -> [f32; 4] {
        if transparent() {
            [0.0; 4]
        } else {
            FOND.to_normalized_gamma_f32()
        }
    }

    fn ui(&mut self, root: &mut egui::Ui, _: &mut eframe::Frame) {
        let ctx = &root.ctx().clone();
        let (time, focused) = ctx.input(|i| (i.time, i.focused));
        #[cfg(feature = "essais")]
        ctx.request_repaint_after(std::time::Duration::from_millis(16));
        if ctx.input(|i| i.events.iter().any(|e| matches!(e, egui::Event::Text(_) | egui::Event::Key { pressed: true, .. }))) {
            self.kbd_at = time;
        }
        CLAVIER.store(time - self.kbd_at < 0.15, Relaxed);
        while let Ok((key, ci)) = self.rx.try_recv() {
            self.requested.remove(&key);
            self.tried.insert(key.clone());
            match ci {
                Some(ci) => {
                    self.shown.insert(key.clone(), time);
                    self.tex.insert(key.clone(), ctx.load_texture(key, ci, egui::TextureOptions::LINEAR));
                }
                None => drop(self.missing.insert(key)),
            }
        }
        if let Some(m) = self.motion_rx.try_iter().last() {
            self.sys_motion = m;
            MOUVEMENT.store(niveau(&self.st, m), Relaxed);
        }
        let key_msg = self.key_rx.as_ref().map(|r| r.try_recv());
        if let Some(Err(mpsc::TryRecvError::Disconnected)) = key_msg {
            self.key_rx = None;
        }
        if let Some(Ok((k, stored))) = key_msg {
            self.key_rx = None;
            if stored && !self.st.api_key.is_empty() {
                self.st.api_key.clear();
                save_state(&self.st);
            }
            self.key_stored = stored;
            if k != self.api_key {
                if self.key_edit == self.api_key {
                    self.key_edit = k.clone();
                }
                self.api_key = k;
                self.restart_friends(ctx);
            }
        }
        ANNONCE.store(self.st.amis_annonce, Relaxed);
        ANNONCE_REDUIT.store(self.st.amis_annonce && self.st.amis_windows, Relaxed);
        while let Ok(m) = self.friends_rx.try_recv() {
            match m {
                FriendsMsg::List(v, live) => {
                    if live {
                        self.friends_err = None;
                    }
                    self.friends = v;
                    self.friends_live = live;
                    self.range_joueurs();
                }
                FriendsMsg::Jouent(j) => j.into_iter().for_each(|(nom, jeu)| self.annonce_ami(nom, jeu)),
                FriendsMsg::Error(e) => self.friends_err = Some(e),
            }
        }
        let popup = egui::Popup::is_any_open(ctx) || self.creation.is_some() || self.journal.is_some();
        if ctx.input(|i| i.pointer.any_pressed()) {
            self.popup_at_press = popup;
        }
        if let Some(games) = self.scan_rx.as_ref().and_then(|r| r.try_recv().ok()) {
            self.games = games;
            self.annonce_versions();
            self.range_joueurs();
            self.diag = setup_lines();
            self.spin_stop = self.spin(ctx, time).map(|a| (a, time));
            self.scan_rx = None;
            let ids: HashSet<String> = self.games.iter().map(|g| g.id.clone()).collect();
            let keep = |k: &String| k.starts_with("ava:") || ids.contains(k) || k.split_once(':').is_some_and(|(_, r)| ids.contains(r));
            self.tex.retain(|k, _| keep(k));
        }
        if let Some(v) = self.version_rx.as_ref().and_then(|r| r.try_recv().ok()) {
            self.version = Some(v).filter(|v| *v != self.st.version_ignoree);
            if let Some(v) = self.version.clone() {
                if self.st.maj_auto && possible() {
                    self.mets_a_jour(ctx, v, true);
                } else {
                    self.annonce_version(v);
                }
            }
        }
        self.suit_maj(ctx);
        self.libere_images(time);
        let accent = accent_of(&self.st);
        let mut rescan = ctx.input(|i| i.key_pressed(egui::Key::F5));
        let mut manual = rescan;
        rescan |= focused && !self.was_focused && time - self.last_scan > 10.0;
        self.was_focused = focused;
        let mut dirty = false;
        while let Ok((what, path)) = self.pick_rx.try_recv() {
            match what {
                Pick::Cover(id) => {
                    let dst = custom_cover(&id);
                    let _ = fs::create_dir_all(dst.parent().unwrap());
                    if fs::copy(&path, &dst).is_ok() {
                        self.forget_game(&id);
                    } else {
                        self.rate(ln("Pochette non changée", "Cover not changed"), ln("Impossible de copier cette image.", "This image couldn't be copied."));
                    }
                }
                Pick::Message => self.rate(ln("Impossible de choisir un fichier", "Can't choose a file"), path),
                Pick::AddGame => {
                    if !self.st.custom.iter().any(|c| c.1 == path) {
                        let name = Path::new(&path).file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
                        self.st.custom.push((name, path));
                        dirty = true;
                        rescan = true;
                    }
                }
            }
        }
        let (inner, maxi, mini, plein, closing) = ctx.input(|i| (i.viewport().inner_rect, i.viewport().maximized.unwrap_or(false), i.viewport().minimized.unwrap_or(false), i.viewport().fullscreen.unwrap_or(false), i.viewport().close_requested()));
        VEILLE.store(if mini { 2 } else { !(focused || cfg!(feature = "essais")) as u8 }, Relaxed);
        if !mini && !plein && !self.grand {
            self.st.maximized = maxi;
            if let Some(r) = inner.filter(|r| !maxi && r.width() > 300.0) {
                self.st.win = Some([r.width(), r.height()]);
            }
        }
        dirty |= closing;
        dirty |= self.fenetre_creation(ctx);
        dirty |= self.fenetre_journal(ctx, accent);
        let manette = MANETTE.load(Relaxed);
        if self.attend_manette {
            if manette && !self.grand {
                self.bascule_grand(ctx);
            }
            // Passé ce délai, ou dès qu'on se sert de Vrac, il ne change plus de forme tout seul.
            let servi = ctx.input(|i| i.pointer.any_pressed() || i.events.iter().any(|e| matches!(e, egui::Event::Key { .. } | egui::Event::Text(_))));
            self.attend_manette = !manette && !servi && time < 5.0;
        }
        let f11 = cfg!(windows) && ctx.input(|i| i.key_pressed(egui::Key::F11));
        if f11 && !manette && !self.grand {
            self.rate(ln("Pas de manette", "No controller"), ln("Branche une manette pour ouvrir le plein écran.", "Connect a controller to open full screen."));
        }
        if f11 && (manette || self.grand) || (!self.grand && self.boutons.contains(&Bouton::Menu)) {
            self.boutons.clear();
            self.bascule_grand(ctx);
        }
        if self.grand {
            dirty |= self.grand_ecran(root, accent, time);
            if dirty {
                save_state(&self.st);
            }
            if rescan {
                self.last_scan = time;
                self.rescan(ctx);
            }
            return;
        }

        let dispo = self.st.disposition;
        let typed: String = ctx.input(|i| i.events.iter().filter_map(|e| if let egui::Event::Text(t) = e { Some(t.as_str()) } else { None }).collect());
        let escape = ctx.input(|i| i.key_pressed(egui::Key::Escape));
        let search_had_focus = ctx.memory(|m| m.focused() == Some(egui::Id::unique("recherche")));
        if popup {
        } else if escape {
            if self.friends_open {
                self.friends_open = false;
            } else {
                self.query.clear();
                self.sel = None;
            }
        } else if !search_had_focus && ctx.memory(|m| m.focused().is_none()) && !typed.trim().is_empty() {
            self.query += &typed;
            self.focus_search = true;
            self.sel = None;
            if self.st.page != PAGE_JEUX {
                self.st.page = PAGE_JEUX;
                self.st.tab = TOUT;
            }
            ctx.request_repaint();
        }

        let mut counts = [0usize; NB_ONGLETS];
        for g in self.games.iter().filter(|g| !self.st.hidden.contains(&g.id) && !self.st.plateformes_cachees.contains(&g.group())) {
            counts[g.group()] += 1;
            counts[TOUT] += 1;
        }
        if self.st.tab != TOUT && !self.games.is_empty() && counts[self.st.tab] == 0 {
            self.st.tab = TOUT;
        }
        let onglets: Vec<usize> = self.st.plateformes.iter().copied().filter(|&n| counts[n] > 0).chain([TOUT]).collect();
        let mut pad_fav = false;
        for b in std::mem::take(&mut self.boutons) {
            self.kbd_at = time;
            match b {
                Bouton::Lb | Bouton::Rb if self.st.page == PAGE_JEUX && dispo == BIBLIOTHEQUE => self.saut = Some(b == Bouton::Rb),
                Bouton::Lb | Bouton::Rb if self.st.page == PAGE_JEUX => {
                    let k = onglets.iter().position(|&n| n == self.st.tab).unwrap_or(0);
                    let k = if b == Bouton::Rb { (k + 1) % onglets.len() } else { (k + onglets.len() - 1) % onglets.len() };
                    self.st.tab = onglets[k];
                    self.collection = None;
                    self.query.clear();
                    self.sel = None;
                    dirty = true;
                }
                Bouton::Lb | Bouton::Rb => self.st.page = PAGE_JEUX,
                Bouton::X => pad_fav = true,
                Bouton::Y => self.tire_au_sort(ctx),
                _ => {}
            }
        }
        let view = (self.st.page, self.st.tab, self.query.clone(), self.filter as u8, self.st.sort, self.collection.clone());
        let to_top = self.view.as_ref().is_some_and(|v| *v != view);
        let meme_page = self.view.as_ref().is_some_and(|v| v.0 == view.0);
        if let Some(v) = self.view.as_ref().filter(|v| **v != view && v.2 == view.2 && !CLAVIER.load(Relaxed)) {
            self.fade_t0 = time;
            self.fade_all = v.0 != view.0;
        }
        self.view = Some(view);
        let page = self.st.page;
        let q = plie(&self.query);
        // Une recherche regarde partout, pas seulement dans l'onglet ouvert.
        let tab = if q.is_empty() && dispo != BIBLIOTHEQUE { self.st.tab } else { TOUT };
        if to_top {
            self.hasard = None;
            if dispo == BIBLIOTHEQUE {
                self.sel_moved = true;
                if !q.is_empty() {
                    self.choisi = None;
                }
            }
        }
        let show_hidden = self.filter == Filter::Hidden;
        // Une recherche regarde partout, même avec une collection ouverte.
        let rangement = self.collection.as_ref().filter(|_| q.is_empty()).and_then(|c| self.st.collections.iter().find(|x| x.nom == *c));
        let mut idx: Vec<usize> = (0..self.games.len())
            .filter(|&i| {
                let g = &self.games[i];
                self.st.hidden.contains(&g.id) == show_hidden
                    && !self.st.plateformes_cachees.contains(&g.group())
                    && (tab == TOUT || g.group() == tab)
                    && rangement.is_none_or(|c| c.jeux.contains(&g.id))
                    && score(&g.name, &q).is_some()
                    && match self.filter {
                        Filter::All | Filter::Hidden => true,
                        Filter::Installed => g.installed,
                        Filter::Distant => !g.installed,
                        Filter::Fav => self.st.favs.contains(&g.id),
                    }
            })
            .collect();
        // L'éventail et la scène montrent un jeu à la fois : ceux à installer ont leur propre filtre.
        if self.en_vitrine() && q.is_empty() && rangement.is_none() && self.filter == Filter::All && idx.iter().any(|&i| self.games[i].installed) {
            idx.retain(|&i| self.games[i].installed);
        }
        idx.sort_by_key(|&i| {
            let g = &self.games[i];
            let first = match self.st.sort {
                1 => self.last(g),
                2 => g.playtime as u64,
                3 => g.size,
                _ => 0,
            };
            let pertinence = if q.is_empty() { None } else { Some((score(&g.name, &q), !g.installed)) };
            (pertinence, std::cmp::Reverse(first), plie(&g.name))
        });
        self.candidats = idx.iter().filter(|&&i| self.games[i].installed).map(|&i| self.games[i].id.clone()).collect();
        let mut blocks: Vec<(String, Vec<usize>)> = vec![];
        let mut en_favoris = None;
        if !q.is_empty() {
            if !idx.is_empty() {
                blocks.push((ln("Résultats", "Results").into(), idx.clone()));
            }
        } else if let Some(c) = rangement {
            if !idx.is_empty() {
                blocks.push((c.nom.clone(), idx.clone()));
            }
        } else {
            let en_tete = dispo == CLASSIQUE && matches!(self.filter, Filter::All | Filter::Installed);
            // Un raccourci en tête : les favoris restent aussi dans leur plateforme.
            let favs: Vec<usize> = idx.iter().copied().filter(|&i| en_tete && self.st.favs.contains(&self.games[i].id)).collect();
            en_favoris = en_tete.then_some(favs.len());
            if !favs.is_empty() {
                blocks.push((ln("Favoris", "Favourites").into(), favs));
            }
            let par_plateforme = dispo == CLASSIQUE && tab == TOUT && !self.st.melange;
            let groupes: Vec<Option<usize>> = if par_plateforme { self.st.plateformes.iter().map(|&n| Some(n)).collect() } else { vec![None] };
            for grp in groupes {
                for (inst, what) in [(true, ln("Installés", "Installed")), (false, ln("À installer", "Not installed"))] {
                    let list: Vec<usize> = idx.iter().copied().filter(|&i| grp.is_none_or(|n| self.games[i].group() == n) && self.games[i].installed == inst).collect();
                    if !list.is_empty() {
                        blocks.push((grp.map_or(what.to_string(), |n| format!("{} · {}", nom_plateforme(n), what.to_lowercase())), list));
                    }
                }
            }
        }
        let tirage = self.hasard.as_ref().filter(|_| page == PAGE_JEUX && q.is_empty()).and_then(|id| self.games.iter().position(|g| g.id == *id));
        let vedette = if tirage.is_some() {
            tirage
        } else if page == PAGE_JEUX && q.is_empty() && self.filter == Filter::All {
            idx.iter().copied().filter(|&i| self.games[i].installed && (self.last(&self.games[i]) > 0 || self.games[i].playtime > 0)).max_by_key(|&i| (self.last(&self.games[i]), self.games[i].playtime))
        } else {
            None
        };
        // Le collage met ce jeu en très grand, en tête.
        if let (COLLAGE, Some(v), false) = (dispo, vedette, blocks.is_empty()) {
            blocks.iter_mut().for_each(|b| b.1.retain(|&i| i != v));
            blocks[0].1.insert(0, v);
            blocks.retain(|b| !b.1.is_empty());
        }
        let order: Vec<usize> = blocks.iter().flat_map(|b| b.1.iter().copied()).collect();
        let n = order.len();
        self.sel = self.sel.filter(|&s| s < n);
        let hero_id = vedette.map(|i| self.games[i].id.clone());
        if hero_id != self.hero_id {
            if hero_id.is_some() && !CLAVIER.load(Relaxed) {
                self.hero_t0 = time;
            }
            self.hero_id = hero_id;
        }
        let content_a = since(ctx, self.fade_t0, 0.18);
        let hero_a = since(ctx, self.hero_t0, 0.2);
        let head_a = if self.fade_all { content_a } else { 1.0 };

        egui::CentralPanel::default().frame(egui::Frame::new().fill(fond())).show(root, |ui| {
            let full = ui.max_rect();
            let min_h = BARRE_H + 4.0;
            // Sous la grande image : les filtres, et le haut des premières pochettes.
            let dessous = 80.0 + 84.0 + if self.st.collections.is_empty() { 0.0 } else { 48.0 };
            let hero_h = (full.height() - dessous).max(320.0);
            let course = hero_h - min_h;
            let search_focused = ctx.memory(|m| m.focused() == Some(egui::Id::unique("recherche")));
            let mut launch = None;
            let mut act: Option<(usize, Act)> = None;
            let mut area = egui::ScrollArea::vertical().id_salt(("defile", page)).auto_shrink([false, false]);
            let classique = page == PAGE_JEUX && dispo == CLASSIQUE;
            let remonte = std::mem::take(&mut self.remonte);
            if remonte || to_top && !meme_page {
                (self.montee, self.ecart) = (None, f32::INFINITY);
            } else if to_top && classique {
                // Un onglet ou un filtre mène droit aux jeux, sans repasser par la grande image.
                self.montee = Some((self.ecart.clamp(0.0, course), time));
            }
            let mut montee = None;
            if let Some((de, t0)) = self.montee.filter(|_| classique) {
                let e = if moves() && !CLAVIER.load(Relaxed) { de * (1.0 - since(ctx, t0, 0.26)) } else { 0.0 };
                montee = Some(e);
                if e <= 0.0 {
                    self.montee = None;
                }
            }
            match montee {
                Some(e) if vedette.is_some() => area = area.vertical_scroll_offset(course - e),
                _ if to_top || remonte => area = area.vertical_scroll_offset(0.0),
                _ => {}
            }
            if let (true, Some(i)) = (classique, vedette) {
                self.bandeau = Some(self.games[i].id.clone());
            }
            let image = ((self.ecart / course - 0.3) / 0.7).clamp(0.0, 1.0);
            let vitrine = self.en_vitrine() && page == PAGE_JEUX && n > 0;
            let biblio = dispo == BIBLIOTHEQUE && page == PAGE_JEUX && !self.games.is_empty();
            let mut a_la_main = false;
            let mut off_page = 0.0;
            if vitrine {
                let depart = vedette.and_then(|v| order.iter().position(|&i| i == v));
                let clavier = !popup && !search_focused && ctx.memory(|m| m.focused().is_none());
                act = self.vitrine(ui, full, &order, depart, clavier, popup, accent, time, &mut dirty, &mut a_la_main);
                if search_focused && !popup {
                    if ctx.input(|i| i.key_pressed(egui::Key::Enter)) && !q.is_empty() {
                        launch = Some(order[self.sel.unwrap_or(0).min(n - 1)]);
                    } else if ctx.input(|i| i.key_pressed(egui::Key::ArrowDown)) {
                        ctx.memory_mut(|m| m.focused().map(|id| m.surrender_focus(id)));
                        self.sel = Some(0);
                    }
                }
                if pad_fav {
                    act = Some((order[self.sel.or(depart).unwrap_or(0).min(n - 1)], Act::Fav));
                }
                let w = (full.width() - 2.0 * MARGE).min(640.0);
                let r = egui::Rect::from_center_size(egui::pos2(full.center().x, full.min.y + BARRE_H + 40.0), Vec2::new(w, 80.0));
                let mut u = ui.new_child(egui::UiBuilder::new().max_rect(r));
                self.avis(&mut u, accent);
            } else if biblio {
                let ouvert = self.choisi.as_ref().and_then(|id| self.games.iter().position(|g| g.id == *id)).or(vedette);
                if let Some(i) = ouvert {
                    self.fond_jeu(ui, full, i, time);
                }
                let clavier = !popup && (search_focused || ctx.memory(|m| m.focused().is_none()));
                (act, off_page) = self.bibliotheque(ui, full, &idx, vedette, clavier, accent, time, pad_fav, &mut dirty, &mut a_la_main);
                let mut u = ui.new_child(egui::UiBuilder::new().max_rect(egui::Rect::from_min_max(egui::pos2(full.min.x + 360.0, full.min.y + BARRE_H), full.max - Vec2::splat(MARGE))));
                self.avis(&mut u, accent);
            } else if page == PAGE_JEUX {
                let garde = self.bandeau.as_ref().filter(|_| classique).and_then(|id| self.games.iter().position(|g| g.id == *id));
                if let Some(i) = vedette.or(garde) {
                    self.fond_jeu(ui, full, i, time);
                    if classique {
                        let bas = full.min.y + min_h + self.ecart.min(course);
                        self.affiche(ui, full, i, bas, image * if vedette.is_some() { hero_a } else { 1.0 }, time);
                    }
                }
            }
            let tuiles = std::mem::take(&mut self.tuiles);
            let scroll = (!vitrine && !biblio).then(|| area.show(ui, |ui| {
                ui.spacing_mut().item_spacing = Vec2::new(14.0, 14.0);
                match vedette.filter(|_| classique) {
                    Some(i) => {
                        // L'espace entre deux éléments s'ajoute : les jeux commencent juste à `hero_h`.
                        let h = hero_h - ui.spacing().item_spacing.y;
                        let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), h), Sense::hover());
                        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(r));
                        child.multiply_opacity(hero_a);
                        if let Some(a) = self.hero(&mut child, i, h, accent, time, tirage == Some(i), None) {
                            act = Some((i, a));
                        }
                    }
                    None => ui.add_space(min_h + montee.unwrap_or(0.0)),
                }
                egui::Frame::new().inner_margin(egui::Margin { left: MARGE as i8, right: MARGE as i8, top: 4, bottom: 24 }).show(ui, |ui| {
                    // la barre du haut est translucide : rien ne doit défiler dessous, sauf le bandeau
                    ui.set_clip_rect(ui.clip_rect().intersect(egui::Rect::from_min_max(egui::pos2(full.min.x, full.min.y + BARRE_H), full.max)));
                    ui.multiply_opacity(head_a);
                    if page == PAGE_PROFIL {
                        self.profile(ui, accent, time);
                        return;
                    }
                    if page == PAGE_REGLAGES {
                        self.settings(ui, accent, &mut rescan, &mut dirty);
                        return;
                    }
                    if self.games.is_empty() && self.scan_rx.is_some() {
                        ui.vertical_centered(|ui| {
                            ui.add_space(40.0);
                            ui.label(RichText::new(ln("Recherche des jeux…", "Looking for games…")).font(FontId::new(24.0, gras())));
                        });
                        return;
                    }
                    if self.games.is_empty() {
                        ui.vertical_centered(|ui| {
                            ui.add_space(40.0);
                            ui.label(RichText::new(ln("Aucun jeu trouvé sur ce PC", "No games found on this PC")).font(FontId::new(24.0, gras())));
                            ui.add_space(12.0);
                            for (ok, t) in &self.diag {
                                ui.label(RichText::new(format!("{}  {t}", if *ok { "OK" } else { ln("Non", "No") })).size(15.0).color(if *ok { Color32::from_rgb(0x4a, 0xde, 0x80) } else { ECHEC }));
                            }
                            ui.add_space(12.0);
                            ui.label(RichText::new(ln("Installe Steam ou Epic Games, lance-les une fois, puis appuie sur F5.\nOu ajoute un jeu à la main dans les réglages.", "Install Steam or Epic Games, start it once, then press F5.\nOr add a game by hand in the settings.")).color(DOUX));
                            ui.add_space(10.0);
                            if ui.button(ln("Ouvrir les réglages", "Open settings")).clicked() {
                                self.st.page = PAGE_REGLAGES;
                                self.reglages = ONGLET_JEUX;
                                dirty = true;
                            }
                        });
                        return;
                    }
                    self.avis(ui, accent);
                    let gap = 16.0;
                    let cols = ((ui.available_width() + gap) / (self.st.card_w + gap)).floor().max(1.0);
                    let w = ((ui.available_width() - (cols - 1.0) * gap) / cols).floor();
                    let c = cols as usize;
                    let key = |k| ctx.input(|i| i.key_pressed(k));
                    let avant = self.sel;
                    if popup || n == 0 {
                    } else if search_focused {
                        if key(egui::Key::Enter) {
                            if !q.is_empty() {
                                launch = Some(order[self.sel.unwrap_or(0)]);
                            }
                        } else if key(egui::Key::ArrowDown) {
                            ctx.memory_mut(|m| m.focused().map(|id| m.surrender_focus(id)));
                            (self.sel, self.sel_moved) = (Some(0), true);
                        }
                    } else if ctx.memory(|m| m.focused().is_none()) {
                        if key(egui::Key::Enter) {
                            launch = self.sel.map(|s| order[s]);
                        } else {
                            let s = self.sel;
                            let new = if key(egui::Key::ArrowRight) {
                                Some(s.map_or(0, |s| (s + 1).min(n - 1)))
                            } else if key(egui::Key::ArrowLeft) {
                                Some(s.map_or(0, |s| s.saturating_sub(1)))
                            } else if key(egui::Key::ArrowDown) {
                                Some(s.map_or(0, |s| if dispo == COLLAGE { voisine(&tuiles, s, true) } else { (s + c).min(n - 1) }))
                            } else if key(egui::Key::ArrowUp) {
                                Some(s.map_or(0, |s| if dispo == COLLAGE { voisine(&tuiles, s, false) } else { s.saturating_sub(c) }))
                            } else {
                                None
                            };
                            if new.is_some() {
                                (self.sel, self.sel_moved) = (new, true);
                            }
                        }
                    }

                    // Au-dessus de la première rangée : la grande image.
                    if vedette.is_some() && dispo == CLASSIQUE && self.sel == Some(0) && avant.is_some_and(|s| s < blocks[0].1.len().min(c)) && key(egui::Key::ArrowUp) && !search_focused {
                        (self.sel, self.sel_moved, self.remonte) = (None, false, true);
                        ctx.request_repaint();
                    }
                    if pad_fav {
                        act = self.sel.map(|s| order[s]).or(vedette).map(|i| (i, Act::Fav));
                    }
                    let mut k = 0;
                    if blocks.is_empty() {
                        blocks.push((ln("Aucun jeu à afficher", "No games to show").into(), vec![]));
                    }
                    for (bi, (title, list)) in blocks.iter().enumerate() {
                        if bi == 0 {
                            let groupes = dispo == CLASSIQUE && tab == TOUT && q.is_empty() && self.collection.is_none() && onglets.len() > 2;
                            self.barre_outils(ui, title, list.len(), groupes, q.is_empty(), time, &mut dirty, &mut a_la_main);
                            if q.is_empty() && !self.st.collections.is_empty() {
                                dirty |= self.rangee_collections(ui);
                            }
                            if list.is_empty() && !q.is_empty() && self.filter != Filter::All {
                                ui.label(RichText::new(ln("La recherche ne regarde que le filtre choisi.", "Search only looks in the current filter.")).color(DOUX));
                                if ui.button(ln("Chercher dans tous les jeux", "Search all games")).clicked() {
                                    self.filter = Filter::All;
                                }
                            }
                            ui.add_space(4.0);
                        } else {
                            ui.add_space(12.0);
                            ui.scope(|ui| {
                                ui.multiply_opacity((content_a / head_a.max(0.01)).min(1.0));
                                section_title(ui, title, Some(list.len()));
                            });
                        }
                        if dispo == COLLAGE {
                            if let Some(a) = self.collage(ui, list, k, bi == 0 && vedette.is_some(), tirage.is_some(), c, w, full.height(), accent, time) {
                                act = Some(a);
                            }
                            k += list.len();
                            continue;
                        }
                        for row in list.chunks(c) {
                            ui.horizontal(|ui| {
                                ui.multiply_opacity((content_a / head_a.max(0.01)).min(1.0));
                                ui.spacing_mut().item_spacing.x = gap;
                                for &i in row {
                                    let selected = self.sel == Some(k);
                                    if let Some(a) = self.card(ui, i, w, accent, selected, tab == TOUT && (self.st.melange || !q.is_empty() || self.collection.is_some() || title == ln("Favoris", "Favourites"))) {
                                        act = Some((i, a));
                                    }
                                    k += 1;
                                }
                            });
                        }
                    }
                });
                // Même avec peu de jeux, ils peuvent monter jusqu'en haut.
                if classique && vedette.is_some() {
                    ui.add_space((course + full.height() - ui.min_rect().height()).max(0.0));
                }
            }));

            if a_la_main {
                (rescan, manual) = (true, true);
            }
            let off = scroll.map_or(off_page, |s| s.state.clamped_offset().y);
            if classique {
                let e = if vedette.is_some() { course - off } else { montee.unwrap_or(0.0) };
                if e != self.ecart {
                    self.ecart = e;
                    ctx.request_repaint();
                }
            }
            let bar = egui::Rect::from_min_size(full.min, Vec2::new(full.width(), BARRE_H));
            let voile = if classique { 1.0 - image } else if vedette.is_some() || vitrine || biblio { (off / 120.0).clamp(0.0, 1.0) } else { 1.0 };
            ui.painter().rect_filled(bar, 0.0, fond().gamma_multiply(voile));
            let barre = ui.interact(bar, egui::Id::unique("barre"), Sense::click_and_drag());
            if cfg!(windows) {
                if barre.drag_started() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                }
                if barre.double_clicked() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!maxi));
                }
            }
            let inner = bar.shrink2(Vec2::new(MARGE - 8.0, 17.0));
            let mut bar_ui = ui.new_child(egui::UiBuilder::new().max_rect(inner).layout(Layout::left_to_right(Align::Center)));
            bar_ui.spacing_mut().item_spacing = Vec2::new(10.0, 0.0);
            let dark = SURFACE.gamma_multiply(0.92);
            dirty |= self.navigation_haut(&mut bar_ui, ctx);
            bar_ui.spacing_mut().item_spacing.x = 10.0;
            if page == PAGE_JEUX && biblio {
                // Les plateformes sont déjà dans la liste.
            } else if page == PAGE_JEUX {
                let avec_nombre = inner.width() > 1200.0;
                let largeurs: Vec<f32> = onglets.iter().map(|&n| {
                    let mot = |t: String, f| bar_ui.painter().layout_no_wrap(t, f, Color32::WHITE).size().x;
                    mot(nom_plateforme(n).into(), FontId::new(14.0, gras())) + if avec_nombre { 41.0 + mot(counts[n].to_string(), FontId::proportional(13.0)) } else { 24.0 }
                }).collect();
                // À droite : la recherche, les amis et les boutons de la fenêtre.
                let place = inner.max.x - bar_ui.cursor().min.x - if cfg!(windows) { 440.0 } else { 300.0 };
                let garde = onglets_visibles(&largeurs, onglets.iter().position(|&n| n == tab).unwrap_or(0), place);
                let tabs: Vec<(usize, &str)> = onglets.iter().zip(&garde).filter(|o| *o.1).map(|(&n, _)| (n, nom_plateforme(n))).collect();
                let caches: Vec<usize> = onglets.iter().zip(&garde).filter(|o| !*o.1).map(|(&n, _)| n).collect();
                let mut choisi = None;
                let start = bar_ui.cursor().min;
                let shape = bar_ui.painter().add(egui::Shape::Noop);
                bar_ui.add_space(4.0);
                bar_ui.spacing_mut().item_spacing.x = 2.0;
                let items: Vec<(&str, Option<usize>)> = tabs.iter().map(|t| (t.1, avec_nombre.then_some(counts[t.0]))).collect();
                let on = tabs.iter().position(|t| t.0 == tab);
                if let Some(k) = pill_row(&mut bar_ui, egui::Id::unique("onglets"), &items, on, Color32::TRANSPARENT, egui::Role::Tab) {
                    choisi = Some(tabs[k].0);
                }
                if !caches.is_empty() {
                    let b = bar_ui.add(egui::Button::new(RichText::new(format!("+{}", caches.len())).font(FontId::new(14.0, gras())).color(Color32::WHITE)).fill(Color32::TRANSPARENT).stroke(egui::Stroke::NONE).min_size(Vec2::new(40.0, 34.0)).corner_radius(17.0)).on_hover_text(ln("Les autres plateformes", "The other platforms"));
                    egui::Popup::menu(&b).show(|ui| {
                        ui.set_min_width(150.0);
                        for &n in &caches {
                            if ui.button(format!("{}  {}", nom_plateforme(n), counts[n])).clicked() {
                                choisi = Some(n);
                            }
                        }
                    });
                }
                if let Some(n) = choisi {
                    self.st.tab = n;
                    self.collection = None;
                    self.sel = None;
                    self.query.clear();
                    dirty = true;
                }
                bar_ui.add_space(4.0);
                let end = bar_ui.cursor().min.x;
                let r = egui::Rect::from_min_max(egui::pos2(start.x, inner.center().y - 21.0), egui::pos2(end, inner.center().y + 21.0));
                bar_ui.painter().set(shape, egui::Shape::rect_filled(r, 21.0, dark));
                bar_ui.spacing_mut().item_spacing.x = 10.0;
            } else {
                let t = if page == PAGE_PROFIL { ln("Profil", "Profile") } else { ln("Réglages", "Settings") };
                bar_ui.label(RichText::new(t).font(FontId::new(26.0, titre())).color(Color32::WHITE));
            }
            let mut row_rect = None;
            bar_ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 10.0;
                if cfg!(windows) {
                    window_buttons(ui, maxi);
                }
                row_rect = self.friends_row(ui, time, dark);
                let sw = (ui.available_width() - 8.0).clamp(140.0, 260.0);
                let (r, _) = ui.allocate_exact_size(Vec2::new(sw, 42.0), Sense::hover());
                let focus = ui.memory(|m| m.focused() == Some(egui::Id::unique("recherche")));
                ui.painter().rect_filled(r, 21.0, dark);
                if focus {
                    ui.painter().rect_stroke(r, 21.0, egui::Stroke::new(1.5, accent), egui::StrokeKind::Inside);
                }
                draw_search(ui.painter(), egui::pos2(r.min.x + 22.0, r.center().y), DOUX);
                let te = egui::TextEdit::singleline(&mut self.query).id(egui::Id::unique("recherche")).frame(egui::Frame::NONE).hint_text(ln("Rechercher", "Search")).desired_width(sw - 60.0).font(FontId::proportional(15.0)).align(egui::Align2::LEFT_CENTER).margin(egui::Margin::ZERO);
                let field = egui::Rect::from_min_max(egui::pos2(r.min.x + 38.0, r.min.y + 4.0), egui::pos2(r.max.x - 16.0, r.max.y - 4.0));
                let resp = ui.put(field, te).on_hover_text(ln("Tu peux aussi taper directement, sans cliquer ici", "You can also just start typing, no need to click here"));
                if std::mem::take(&mut self.focus_search) {
                    resp.request_focus();
                }
                if resp.changed() {
                    self.sel = None;
                    if self.st.page != PAGE_JEUX {
                        self.st.page = PAGE_JEUX;
                        self.st.tab = TOUT;
                        dirty = true;
                    }
                }
            });

            if row_rect.is_none() {
                self.friends_open = false;
            }
            let mut bord = full.max.x - 20.0;
            let open_t = fade(ctx, egui::Id::unique("amis-ouvert"), self.friends_open, 0.16);
            if let (Some(anchor), true) = (row_rect, open_t > 0.0) {
                let was_open = self.friends_open;
                let panel = self.friends_panel(ctx, anchor, time, open_t);
                if let Some(r) = panel.filter(|r| r.min.x > 440.0) {
                    bord = r.min.x - 12.0;
                }
                let click = ctx.input(|i| if i.pointer.any_click() { i.pointer.interact_pos() } else { None });
                if let (Some(pos), Some(panel), true) = (click, panel, was_open) {
                    if !panel.contains(pos) && !anchor.contains(pos) {
                        self.friends_open = false;
                    }
                }
            }

            // Sous la barre du haut, et à côté du panneau des amis quand il est ouvert.
            self.dessine_messages(ctx, egui::pos2(bord, full.min.y + BARRE_H + 4.0), 1.0, time);
            if let Some(i) = launch {
                act = Some((i, Act::Play));
            }
            if let Some((i, a)) = act {
                if let (Act::Fav, Some(n), true) = (a, en_favoris, page == PAGE_JEUX) {
                    self.sel = suit_favori(self.sel, n, !self.st.favs.contains(&self.games[i].id));
                    self.sel_moved |= pad_fav;
                }
                self.act(ctx, i, a);
            }
        });
        if cfg!(windows) && !maxi {
            if let Some((_, icon)) = ctx.input(|i| i.pointer.hover_pos().and_then(|p| edge_dir(p, i.viewport_rect()))) {
                ctx.set_cursor_icon(icon);
            }
        }

        if dirty {
            save_state(&self.st);
        }
        if rescan {
            if manual {
                self.missing.clear();
                self.restart_friends(ctx);
            }
            self.last_scan = time;
            self.rescan(ctx);
        }
    }
}
