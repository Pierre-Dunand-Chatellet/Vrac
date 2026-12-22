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
    /// Message du bas : (texte, fin, durée). Les notifications attendent leur tour, un message d'action passe devant.
    pub(crate) toast: Option<(String, f64, f64)>,
    pub(crate) notifs: std::collections::VecDeque<String>,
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
    pub(crate) hasard: Option<String>,
    pub(crate) remonte: bool,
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
        let version_rx = st.nouvelle_version.then(|| spawn_version(cc.egui_ctx.clone()));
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
            toast: None,
            notifs: Default::default(),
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
            hasard: None,
            remonte: false,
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
            app.bascule_grand(&cc.egui_ctx);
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
        BARRE_A.store((f + (255.0 - f) * 0.27).round() as u8, Relaxed);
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

    pub(crate) fn toast(&mut self, ctx: &egui::Context, text: String) {
        self.toast = Some((text, ctx.input(|i| i.time) + 3.0, 3.0));
    }

    pub(crate) fn dessine_toast(&mut self, ctx: &egui::Context, full: egui::Rect, accent: Color32, time: f64) {
        if self.toast.is_none() {
            self.toast = self.notifs.pop_front().map(|t| (t, time + 6.0, 6.0));
        }
        if let Some((text, until, duree)) = &self.toast {
            if time < *until {
                let t_in = since(ctx, until - duree, 0.18);
                let left = (until - time) as f32;
                let t_out = if MOUVEMENT.load(Relaxed) == 2 { 1.0 } else { egui::emath::easing::cubic_out((left / 0.2).clamp(0.0, 1.0)) };
                let mut p = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::unique("toast")));
                p.multiply_opacity(t_in.min(t_out));
                let rise = if moves() { (1.0 - t_in) * 14.0 } else { 0.0 };
                let galley = one_line(&p, text, FontId::proportional(14.0), Color32::WHITE, full.width() - 80.0);
                let r = egui::Rect::from_center_size(egui::pos2(full.center().x, full.max.y - 36.0 + rise), galley.size() + Vec2::new(32.0, 18.0));
                p.rect_filled(r, r.height() / 2.0, SURFACE);
                p.rect_stroke(r, r.height() / 2.0, egui::Stroke::new(1.0, accent), egui::StrokeKind::Inside);
                p.galley(r.min + Vec2::new(16.0, 9.0), galley, Color32::WHITE);
                if left < 0.2 {
                    ctx.request_repaint();
                } else {
                    ctx.request_repaint_after(std::time::Duration::from_secs_f32(left - 0.2));
                }
            } else {
                self.toast = None;
                if !self.notifs.is_empty() {
                    ctx.request_repaint();
                }
            }
        }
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

    /// Bibliothèque Steam illisible, ou nouvelle version de Vrac. Vrai s'il faut enregistrer.
    fn avis(&mut self, ui: &mut egui::Ui, accent: Color32) -> bool {
        let mut dirty = false;
        if LIBRARY_UNREADABLE.load(Relaxed) && self.games.iter().any(|g| g.store == Store::Steam) {
            egui::Frame::new().fill(SURFACE).stroke(egui::Stroke::new(1.0, accent)).corner_radius(10.0).inner_margin(12.0).show(ui, |ui| {
                ui.label(RichText::new("La bibliothèque complète de Steam n'a pas pu être lue : seuls les jeux installés sont affichés. Lance Steam, attends qu'il soit prêt, puis appuie sur F5.\nSi ça continue, Steam a changé le format de ses fichiers : il faut une nouvelle version de Vrac.").color(Color32::WHITE));
            });
        }
        if let Some(v) = self.version.clone() {
            egui::Frame::new().fill(SURFACE).corner_radius(10.0).inner_margin(12.0).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(format!("Vrac {v} est disponible (tu as la {}).", env!("CARGO_PKG_VERSION"))).color(Color32::WHITE));
                    if ui.button("Télécharger").clicked() {
                        open_url(DERNIERE);
                    }
                    if ui.button("Plus tard").clicked() {
                        self.st.version_ignoree = v;
                        self.version = None;
                        dirty = true;
                    }
                });
            });
        }
        dirty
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
            self.toast(ctx, "Aucun jeu installé à tirer au sort ici".to_string());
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
                    let t = format!("{} {} « {} »", g.name, if ajoute { "ajouté à" } else { "retiré de" }, c.nom);
                    if ajoute {
                        c.jeux.insert(g.id);
                    }
                    self.toast(ctx, t);
                }
            }
            Act::Play => {
                if g.store == Store::Other && !g.launch_url.contains("shell:") && !Path::new(&g.launch_url).exists() {
                    self.toast(ctx, format!("{} introuvable : le programme a été déplacé ou supprimé", g.name));
                    return;
                }
                let t = ctx.input(|i| i.time);
                if self.last_play.as_ref().is_some_and(|(id, at)| *id == g.id && t - at < 3.0) {
                    return;
                }
                self.last_play = Some((g.id.clone(), t));
                self.toast(ctx, format!("{} {}…", if g.installed { "Lancement de" } else { "Installation demandée :" }, g.name));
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
                    self.st.hidden.insert(g.id);
                    self.toast(ctx, format!("{} masqué (filtre « Masqués » pour le retrouver)", g.name));
                }
            }
            Act::Folder => match g.dir.as_deref().map(backslashes).filter(|d| d.is_dir()) {
                Some(d) => plat::open(&d.to_string_lossy()),
                None => self.toast(ctx, format!("Dossier de {} introuvable", g.name)),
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
            item(ui, if g.installed { "Lancer" } else { "Installer" }, Act::Play);
            item(ui, if fav { "Retirer des favoris" } else { "Ajouter aux favoris" }, Act::Fav);
            let rangement = self.menu_collections(ui, &g.id);
            ui.separator();
            if g.dir.is_some() {
                item(ui, "Ouvrir le dossier du jeu", Act::Folder);
            }
            if matches!(g.store, Store::Steam | Store::Epic | Store::Gog) {
                item(ui, "Page du magasin", Act::StorePage);
            }
            item(ui, "Changer la pochette…", Act::Cover);
            if has_custom {
                item(ui, "Remettre la pochette d'origine", Act::CoverReset);
            }
            ui.separator();
            item(ui, if hidden { "Réafficher" } else { "Masquer ce jeu" }, Act::Hide);
            if g.installed && g.store == Store::Steam {
                item(ui, "Désinstaller…", Act::Uninstall);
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
                FriendsMsg::Jouent(j) => self.notifs.extend(j.into_iter().map(|(nom, jeu)| format!("{nom} joue à {jeu}"))),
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
            let keep = |k: &String| k.starts_with("ava:") || ids.contains(k.split_once(':').filter(|(p, _)| *p == "hero" || *p == "logo").map_or(k.as_str(), |(_, r)| r));
            self.tex.retain(|k, _| keep(k));
        }
        if let Some(v) = self.version_rx.as_ref().and_then(|r| r.try_recv().ok()) {
            self.version = Some(v).filter(|v| *v != self.st.version_ignoree);
        }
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
                        self.toast(ctx, "Impossible de copier cette image".to_string());
                    }
                }
                Pick::Message => self.toast(ctx, path),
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
        if cfg!(windows) && ctx.input(|i| i.key_pressed(egui::Key::F11)) || (!self.grand && self.boutons.contains(&Bouton::Menu)) {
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
        if dispo == CLASSIQUE {
        egui::Panel::left("nav")
            .exact_size(64.0)
            .resizable(false)
            .show_separator_line(false)
            .frame(egui::Frame::new().fill(barre()).inner_margin(egui::Margin::symmetric(10, 14)))
            .show(root, |ui| {
                ui.spacing_mut().item_spacing = Vec2::new(0.0, 8.0);
                let ind_shape = ui.painter().add(egui::Shape::Noop);
                let mut icons: Vec<(egui::Rect, Dessin, f32)> = vec![];
                let mut refresh = None;
                let mut pages: Vec<(usize, egui::Rect)> = vec![];
                ui.vertical_centered(|ui| {
                    for (page, tip, draw) in [(PAGE_JEUX, "Jeux", draw_grid as Dessin), (PAGE_PROFIL, "Profil", draw_person)] {
                        let (resp, h) = nav_button(ui, Some(self.st.page == page), tip);
                        icons.push((resp.rect, draw, h));
                        pages.push((page, resp.rect));
                        if resp.clicked() {
                            self.st.page = page;
                            self.sel = None;
                            dirty = true;
                        }
                    }
                    let scanning = self.scan_rx.is_some();
                    let (resp, h) = nav_button(ui, None, if scanning { "Recherche des jeux…" } else { "Rescanner les bibliothèques (F5)" });
                    refresh = Some((resp.rect, h));
                    if resp.clicked() {
                        rescan = true;
                        manual = true;
                    }
                });
                ui.with_layout(Layout::bottom_up(Align::Center), |ui| {
                    let (resp, h) = nav_button(ui, Some(self.st.page == PAGE_REGLAGES), "Réglages");
                    icons.push((resp.rect, draw_gear, h));
                    pages.push((PAGE_REGLAGES, resp.rect));
                    if resp.clicked() {
                        self.st.page = PAGE_REGLAGES;
                        self.sel = None;
                        dirty = true;
                    }
                    if cfg!(windows) {
                        let (resp, h) = nav_button(ui, None, "Plein écran, pour la manette (F11)");
                        icons.push((resp.rect, draw_tele, h));
                        if resp.clicked() {
                            self.bascule_grand(ctx);
                        }
                    }
                });
                let page = self.st.page;
                let ind = pages.iter().find(|p| p.0 == page).map(|p| indicator(ui.ctx(), egui::Id::unique("nav"), page, p.1, 0.22));
                if let Some(r) = ind {
                    ui.painter().set(ind_shape, egui::Shape::rect_filled(r, 12.0, Color32::WHITE));
                }
                for (r, draw, h) in icons {
                    let cov = ind.map_or(0.0, |i| overlap(i, r));
                    draw(ui.painter(), r.center(), mix(mix(DOUX, Color32::WHITE, h), FOND, cov));
                }
                if let Some((r, h)) = refresh {
                    let col = mix(DOUX, Color32::WHITE, h);
                    match self.spin(ui.ctx(), time) {
                        Some(angle) => draw_refresh_turned(&ui.painter().clone().with_clip_rect(r), r.center(), col, angle),
                        None => draw_refresh(ui.painter(), r.center(), col),
                    }
                }
            });
        }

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
        if let Some(v) = self.view.as_ref().filter(|v| **v != view && v.2 == view.2 && !CLAVIER.load(Relaxed)) {
            self.fade_t0 = time;
            self.fade_all = v.0 != view.0;
        }
        self.view = Some(view);
        let page = self.st.page;
        let q = plie(&self.query);
        // Une recherche regarde partout, pas seulement dans l'onglet ouvert.
        let tab = if q.is_empty() { self.st.tab } else { TOUT };
        if to_top {
            self.hasard = None;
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
        if !q.is_empty() {
            if !idx.is_empty() {
                blocks.push(("Résultats".into(), idx.clone()));
            }
        } else if let Some(c) = rangement {
            if !idx.is_empty() {
                blocks.push((c.nom.clone(), idx.clone()));
            }
        } else {
            let en_tete = dispo == CLASSIQUE && matches!(self.filter, Filter::All | Filter::Installed);
            let (favs, reste): (Vec<usize>, Vec<usize>) = idx.iter().copied().partition(|&i| en_tete && self.st.favs.contains(&self.games[i].id));
            if !favs.is_empty() {
                blocks.push(("Favoris".into(), favs));
            }
            let par_plateforme = dispo == CLASSIQUE && tab == TOUT && !self.st.melange;
            let groupes: Vec<Option<usize>> = if par_plateforme { self.st.plateformes.iter().map(|&n| Some(n)).collect() } else { vec![None] };
            for grp in groupes {
                for (inst, what) in [(true, "Installés"), (false, "À installer")] {
                    let list: Vec<usize> = reste.iter().copied().filter(|&i| grp.is_none_or(|n| self.games[i].group() == n) && self.games[i].installed == inst).collect();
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
            let hero_h = (full.height() * 0.65).clamp(320.0, 470.0);
            let search_focused = ctx.memory(|m| m.focused() == Some(egui::Id::unique("recherche")));
            let mut launch = None;
            let mut act: Option<(usize, Act)> = None;
            let mut area = egui::ScrollArea::vertical().id_salt(("defile", page)).auto_shrink([false, false]);
            if to_top || std::mem::take(&mut self.remonte) {
                area = area.vertical_scroll_offset(0.0);
            }
            let vitrine = self.en_vitrine() && page == PAGE_JEUX && n > 0;
            if vitrine {
                let depart = vedette.and_then(|v| order.iter().position(|&i| i == v));
                let clavier = !popup && !search_focused && ctx.memory(|m| m.focused().is_none());
                act = self.vitrine(ui, full, &order, depart, clavier, popup, accent, time, &mut dirty, &mut rescan);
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
                dirty |= self.avis(&mut u, accent);
            } else if dispo == COLLAGE && page == PAGE_JEUX {
                if let Some(i) = vedette {
                    self.fond_collage(ui, full, i, time);
                }
            }
            let tuiles = std::mem::take(&mut self.tuiles);
            let scroll = (!vitrine).then(|| area.show(ui, |ui| {
                ui.spacing_mut().item_spacing = Vec2::new(14.0, 14.0);
                let min_h = BARRE_H + 4.0;
                let bid = egui::Id::unique("bandeau");
                if page == PAGE_JEUX && dispo == CLASSIQUE {
                    let target = if vedette.is_some() { hero_h } else { min_h };
                    let h = tween(ctx, bid, vedette.is_some() as usize, target, 0.26, true);
                    if let Some(i) = vedette {
                        self.bandeau = Some(self.games[i].id.clone());
                    }
                    let shown = vedette.or_else(|| self.bandeau.as_ref().and_then(|id| self.games.iter().position(|g| &g.id == id)));
                    let frac = ((h - min_h) / (hero_h - min_h).max(1.0)).clamp(0.0, 1.0);
                    match shown {
                        Some(i) if h > min_h + 0.5 => {
                            let w = ui.available_width();
                            let gap = ui.spacing().item_spacing.y;
                            let (space, _) = ui.allocate_exact_size(Vec2::new(w, h - gap * (1.0 - frac)), Sense::hover());
                            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(egui::Rect::from_min_size(space.min, Vec2::new(w, hero_h))));
                            child.set_clip_rect(space.intersect(ui.clip_rect()));
                            child.multiply_opacity(hero_a * if vedette.is_some() { 1.0 } else { frac });
                            let r = self.hero(&mut child, i, hero_h, accent, time, tirage == Some(i));
                            if let (Some(a), true) = (r, vedette.is_some()) {
                                act = Some((i, a));
                            }
                        }
                        _ => ui.add_space(min_h),
                    }
                } else {
                    ctx.data_mut(|d| d.remove::<Tween>(bid));
                    ui.add_space(min_h);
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
                            ui.label(RichText::new("Recherche des jeux…").font(FontId::new(24.0, gras())));
                        });
                        return;
                    }
                    if self.games.is_empty() {
                        ui.vertical_centered(|ui| {
                            ui.add_space(40.0);
                            ui.label(RichText::new("Aucun jeu trouvé sur ce PC").font(FontId::new(24.0, gras())));
                            ui.add_space(12.0);
                            for (ok, t) in &self.diag {
                                ui.label(RichText::new(format!("{}  {t}", if *ok { "OK" } else { "Non" })).size(15.0).color(if *ok { Color32::from_rgb(0x4a, 0xde, 0x80) } else { accent }));
                            }
                            ui.add_space(12.0);
                            ui.label(RichText::new("Installe Steam ou Epic Games, lance-les une fois, puis appuie sur F5.\nOu ajoute un jeu à la main dans les réglages.").color(DOUX));
                            ui.add_space(10.0);
                            if ui.button("Ouvrir les réglages").clicked() {
                                self.st.page = PAGE_REGLAGES;
                                dirty = true;
                            }
                        });
                        return;
                    }
                    dirty |= self.avis(ui, accent);
                    let gap = 16.0;
                    let cols = ((ui.available_width() + gap) / (self.st.card_w + gap)).floor().max(1.0);
                    let w = ((ui.available_width() - (cols - 1.0) * gap) / cols).floor();
                    let c = cols as usize;
                    let key = |k| ctx.input(|i| i.key_pressed(k));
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

                    if pad_fav {
                        act = self.sel.map(|s| order[s]).or(vedette).map(|i| (i, Act::Fav));
                    }
                    let mut k = 0;
                    if blocks.is_empty() {
                        blocks.push(("Aucun jeu à afficher".into(), vec![]));
                    }
                    for (bi, (title, list)) in blocks.iter().enumerate() {
                        if bi == 0 {
                            ui.horizontal_wrapped(|ui| {
                                ui.spacing_mut().item_spacing = Vec2::new(8.0, 8.0);
                                ui.label(RichText::new(title.as_str()).font(FontId::new(20.0, gras())).color(Color32::WHITE));
                                if !list.is_empty() {
                                    ui.label(RichText::new(list.len().to_string()).size(16.0).color(DOUX));
                                }
                                ui.add_space(14.0);
                                let sorts = [(2usize, "Temps de jeu"), (1, "Récents"), (0, "A–Z"), (3, "Taille")];
                                let items: Vec<(&str, Option<usize>)> = sorts.iter().map(|s| (s.1, None)).collect();
                                let on = sorts.iter().position(|s| s.0 == self.st.sort);
                                if let Some(k) = pill_row(ui, egui::Id::unique("tri"), &items, on, SURFACE, egui::Role::RadioButton) {
                                    self.st.sort = sorts[k].0;
                                    self.sel = None;
                                    dirty = true;
                                }
                                let (d, _) = ui.allocate_exact_size(Vec2::new(18.0, 34.0), Sense::hover());
                                ui.painter().vline(d.center().x, d.center().y - 10.0..=d.center().y + 10.0, egui::Stroke::new(1.0, Color32::from_white_alpha(40)));
                                let mut filters = vec![("Tous", Filter::All), ("Installés", Filter::Installed), ("Favoris", Filter::Fav)];
                                if self.st.hidden.is_empty() && self.filter == Filter::Hidden {
                                    self.filter = Filter::All;
                                } else if !self.st.hidden.is_empty() {
                                    filters.push(("Masqués", Filter::Hidden));
                                }
                                let items: Vec<(&str, Option<usize>)> = filters.iter().map(|f| (f.0, None)).collect();
                                let on = filters.iter().position(|f| f.1 == self.filter);
                                if let Some(k) = pill_row(ui, egui::Id::unique("filtre"), &items, on, Color32::TRANSPARENT, egui::Role::RadioButton) {
                                    self.filter = filters[k].1;
                                    self.sel = None;
                                }
                                if dispo == CLASSIQUE && tab == TOUT && q.is_empty() && self.collection.is_none() && onglets.len() > 2 {
                                    let (d, _) = ui.allocate_exact_size(Vec2::new(18.0, 34.0), Sense::hover());
                                    ui.painter().vline(d.center().x, d.center().y - 10.0..=d.center().y + 10.0, egui::Stroke::new(1.0, Color32::from_white_alpha(40)));
                                    if let Some(k) = pill_row(ui, egui::Id::unique("groupes"), &[("Par plateforme", None), ("Mélangés", None)], Some(self.st.melange as usize), Color32::TRANSPARENT, egui::Role::RadioButton) {
                                        self.st.melange = k == 1;
                                        self.sel = None;
                                        dirty = true;
                                    }
                                }
                                if q.is_empty() && self.candidats.len() > 1 && icon_pill(ui, draw_dice, "Au hasard").on_hover_text("Propose un jeu installé parmi ceux affichés, sans le lancer").clicked() {
                                    self.tire_au_sort(ctx);
                                    self.remonte = true;
                                }
                            });
                            if q.is_empty() && !self.st.collections.is_empty() {
                                dirty |= self.rangee_collections(ui);
                            }
                            if list.is_empty() && !q.is_empty() && self.filter != Filter::All {
                                ui.label(RichText::new("La recherche ne regarde que le filtre choisi.").color(DOUX));
                                if ui.button("Chercher dans tous les jeux").clicked() {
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
                                    if let Some(a) = self.card(ui, i, w, accent, selected, tab == TOUT && (self.st.melange || !q.is_empty() || self.collection.is_some() || title == "Favoris")) {
                                        act = Some((i, a));
                                    }
                                    k += 1;
                                }
                            });
                        }
                    }
                });
            }));

            let off = scroll.map_or(0.0, |s| s.state.clamped_offset().y);
            let bar = egui::Rect::from_min_size(full.min, Vec2::new(full.width(), BARRE_H));
            let voile = if vedette.is_some() || vitrine { (off / 120.0).clamp(0.0, 1.0) } else { 1.0 };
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
            if dispo != CLASSIQUE {
                dirty |= self.navigation_haut(&mut bar_ui, ctx);
                bar_ui.spacing_mut().item_spacing.x = 10.0;
            }
            if page == PAGE_JEUX {
                let tabs: Vec<(usize, &str)> = onglets.iter().map(|&n| (n, nom_plateforme(n))).collect();
                let start = bar_ui.cursor().min;
                let shape = bar_ui.painter().add(egui::Shape::Noop);
                bar_ui.add_space(4.0);
                bar_ui.spacing_mut().item_spacing.x = 2.0;
                let items: Vec<(&str, Option<usize>)> = tabs.iter().map(|t| (t.1, (tabs.len() < 5 && dispo == CLASSIQUE || inner.width() > 1200.0).then_some(counts[t.0]))).collect();
                let on = tabs.iter().position(|t| t.0 == tab);
                if let Some(k) = pill_row(&mut bar_ui, egui::Id::unique("onglets"), &items, on, Color32::TRANSPARENT, egui::Role::Tab) {
                    self.st.tab = tabs[k].0;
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
                let t = if page == PAGE_PROFIL { "Profil" } else { "Réglages" };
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
                let te = egui::TextEdit::singleline(&mut self.query).id(egui::Id::unique("recherche")).frame(egui::Frame::NONE).hint_text("Rechercher").desired_width(sw - 60.0).font(FontId::proportional(15.0)).align(egui::Align2::LEFT_CENTER).margin(egui::Margin::ZERO);
                let field = egui::Rect::from_min_max(egui::pos2(r.min.x + 38.0, r.min.y + 4.0), egui::pos2(r.max.x - 16.0, r.max.y - 4.0));
                let resp = ui.put(field, te).on_hover_text("Tu peux aussi taper directement, sans cliquer ici");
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
            let open_t = fade(ctx, egui::Id::unique("amis-ouvert"), self.friends_open, 0.16);
            if let (Some(anchor), true) = (row_rect, open_t > 0.0) {
                let was_open = self.friends_open;
                let panel = self.friends_panel(ctx, anchor, time, open_t);
                let click = ctx.input(|i| if i.pointer.any_click() { i.pointer.interact_pos() } else { None });
                if let (Some(pos), Some(panel), true) = (click, panel, was_open) {
                    if !panel.contains(pos) && !anchor.contains(pos) {
                        self.friends_open = false;
                    }
                }
            }

            self.dessine_toast(ctx, full, accent, time);
            if let Some(i) = launch {
                act = Some((i, Act::Play));
            }
            if let Some((i, a)) = act {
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
