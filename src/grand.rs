//! Plein écran manette : gros caractères et rangées de pochettes, à lire de loin et sans souris.
//! Comme au clavier, rien n'y glisse : le jeu choisi change d'un coup, seule la grande image se fond.
use crate::*;

type Rangee = (String, Vec<usize>);

/// Une aide du bas de l'écran : bouton de manette, sa couleur, touche du clavier, ce que ça fait.
const AIDES: [(&str, Color32, &str, &str, Bouton); 4] = [
    ("A", rgb(0x6cc04a), "Entrée", "Jouer", Bouton::A),
    ("X", rgb(0x4aa3e8), "F", "Favori", Bouton::X),
    ("Y", rgb(0xf2c230), "H", "Au hasard", Bouton::Y),
    ("B", rgb(0xe8574a), "Échap", "Quitter", Bouton::B),
];

/// Première pochette affichée : le jeu choisi reste visible, avec deux voisins à sa gauche.
pub(crate) fn premiere(sel: usize, total: usize, visibles: usize) -> usize {
    sel.saturating_sub(2).min(total.saturating_sub(visibles))
}

impl App {
    pub(crate) fn bascule_grand(&mut self, ctx: &egui::Context) {
        self.grand = !self.grand;
        self.grand_sel = (0, 0);
        self.friends_open = false;
        self.messages.retain(|m| !m.reponse);
        self.query.clear();
        self.sel = None;
        ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(self.grand));
    }

    fn rangees(&self) -> Vec<Rangee> {
        let vus: Vec<usize> = (0..self.games.len()).filter(|&i| !self.st.hidden.contains(&self.games[i].id) && !self.st.plateformes_cachees.contains(&self.games[i].group())).collect();
        let trie = |mut v: Vec<usize>| {
            v.sort_by_cached_key(|&i| {
                let g = &self.games[i];
                let first = match self.st.sort {
                    1 => self.last(g),
                    2 => g.playtime as u64,
                    3 => g.size,
                    _ => 0,
                };
                (!g.installed, std::cmp::Reverse(first), plie(&g.name))
            });
            v
        };
        let garde = |f: &dyn Fn(&Game) -> bool| vus.iter().copied().filter(|&i| f(&self.games[i])).collect::<Vec<_>>();
        let mut recents = garde(&|g| g.installed && self.last(g) > 0);
        recents.sort_by_key(|&i| std::cmp::Reverse(self.last(&self.games[i])));
        recents.truncate(15);
        let mut r = vec![(ln("Récents", "Recent").to_string(), recents), (ln("Favoris", "Favourites").to_string(), trie(garde(&|g| self.st.favs.contains(&g.id))))];
        r.extend(self.st.collections.iter().map(|c| (c.nom.clone(), trie(garde(&|g| c.jeux.contains(&g.id))))));
        r.extend(self.st.plateformes.iter().map(|&n| (nom_plateforme(n).to_string(), trie(garde(&|g| g.installed && g.group() == n)))));
        r.extend(self.st.plateformes.iter().map(|&n| (lf!("{} · à installer", "{} · not installed", nom_plateforme(n)), trie(garde(&|g| !g.installed && g.group() == n)))));
        r.retain(|r| !r.1.is_empty());
        r
    }

    pub(crate) fn grand_ecran(&mut self, root: &mut egui::Ui, accent: Color32, time: f64) -> bool {
        let ctx = &root.ctx().clone();
        let mut boutons = std::mem::take(&mut self.boutons);
        use egui::Key;
        let touches = [(Key::ArrowUp, Bouton::Haut), (Key::ArrowDown, Bouton::Bas), (Key::ArrowLeft, Bouton::Gauche), (Key::ArrowRight, Bouton::Droite), (Key::Enter, Bouton::A), (Key::Escape, Bouton::B), (Key::F, Bouton::X), (Key::H, Bouton::Y), (Key::PageUp, Bouton::Lb), (Key::PageDown, Bouton::Rb)];
        boutons.extend(ctx.input(|i| touches.iter().filter(|t| i.key_pressed(t.0)).map(|t| t.1).collect::<Vec<_>>()));
        let molette = ctx.input(|i| i.events.iter().filter_map(|e| if let egui::Event::MouseWheel { delta, .. } = e { Some(delta.y + delta.x) } else { None }).sum::<f32>());
        if molette != 0.0 {
            boutons.push(if molette > 0.0 { Bouton::Gauche } else { Bouton::Droite });
        }
        // La souris immobile disparaît, comme devant une vidéo.
        if ctx.input(|i| i.pointer.time_since_last_movement()) > 3.0 {
            ctx.set_cursor_icon(egui::CursorIcon::None);
        }

        let rangees = self.rangees();
        let mut change = false;
        let mut act = None;
        egui::CentralPanel::default().frame(egui::Frame::new().fill(FOND)).show(root, |ui| {
            let full = ui.max_rect();
            let s = (full.height() / 1080.0).min(full.width() / 1500.0).clamp(0.5, 3.0);
            let marge = 80.0 * s;
            if let Some(b) = self.aides(ui, full, s, marge) {
                boutons.push(b);
            }
            if rangees.is_empty() {
                let t = if self.scan_rx.is_some() { ln("Recherche des jeux…", "Looking for games…") } else { ln("Aucun jeu à afficher", "No games to show") };
                ui.painter().text(full.center(), egui::Align2::CENTER_CENTER, t, FontId::new(40.0 * s, gras()), Color32::WHITE);
            }
            let (mut r, mut k) = self.grand_sel;
            r = r.min(rangees.len().saturating_sub(1));
            k = k.min(rangees.get(r).map_or(0, |r| r.1.len().saturating_sub(1)));
            for b in boutons.iter().filter(|b| !rangees.is_empty() || **b == Bouton::B) {
                let n = rangees.get(r).map_or(0, |r| r.1.len());
                match b {
                    Bouton::Haut if r > 0 => (r, k) = (r - 1, 0),
                    Bouton::Bas if r + 1 < rangees.len() => (r, k) = (r + 1, 0),
                    Bouton::Gauche => k = k.saturating_sub(1),
                    Bouton::Droite => k = (k + 1).min(n - 1),
                    Bouton::Lb => k = k.saturating_sub(7),
                    Bouton::Rb => k = (k + 7).min(n - 1),
                    Bouton::A => act = Some((rangees[r].1[k], Act::Play)),
                    Bouton::X => act = Some((rangees[r].1[k], Act::Fav)),
                    Bouton::Y => {
                        self.candidats = rangees.iter().flat_map(|r| &r.1).filter(|&&i| self.games[i].installed).map(|&i| self.games[i].id.clone()).collect::<HashSet<_>>().into_iter().collect();
                        let avant = self.games[rangees[r].1[k]].id.clone();
                        self.candidats.retain(|c| *c != avant);
                        self.tire_au_sort(ctx);
                        if let Some(id) = self.hasard.take() {
                            // Dans sa plateforme plutôt que dans les favoris : la rangée dit d'où il vient.
                            if let Some((i, j)) = rangees.iter().enumerate().rev().find_map(|(i, r)| r.1.iter().position(|&g| self.games[g].id == id).map(|j| (i, j))) {
                                (r, k) = (i, j);
                            }
                        }
                    }
                    Bouton::B | Bouton::Menu => {
                        self.bascule_grand(ctx);
                        change = true;
                        return;
                    }
                    _ => {}
                }
            }
            if rangees.is_empty() {
                return;
            }
            // Une rangée retirée ou raccourcie par un favori enlevé est recalée au tour suivant.
            self.grand_sel = (r, k);
            self.fond_grand(ui, full, s, marge, rangees[r].1[k], time);

            let (w, h) = (190.0 * s, 285.0 * s);
            let gap = 24.0 * s;
            let y0 = full.max.y - 480.0 * s;
            let visibles = (((full.width() - marge) / (w + gap)).floor() as usize).max(1);
            let bas = full.max.y - 84.0 * s;
            for (ligne, y) in [(r, y0), (r + 1, y0 + h + 80.0 * s)] {
                let Some((titre, jeux)) = rangees.get(ligne) else { continue };
                let actif = ligne == r;
                let p = ui.painter().with_clip_rect(egui::Rect::from_min_max(full.min, egui::pos2(full.max.x, bas)));
                let g = p.layout_no_wrap(titre.clone(), FontId::new(24.0 * s, gras()), if actif { Color32::WHITE } else { DOUX });
                let x = marge + g.size().x + 14.0 * s;
                p.galley(egui::pos2(full.min.x + marge, y - 56.0 * s), g, Color32::WHITE);
                let compte = if actif { format!("{} / {}", k + 1, jeux.len()) } else { jeux.len().to_string() };
                p.text(egui::pos2(full.min.x + x, y - 52.0 * s), egui::Align2::LEFT_TOP, compte, FontId::proportional(20.0 * s), DOUX);
                let debut = if actif { premiere(k, jeux.len(), visibles) } else { 0 };
                for (c, &i) in jeux.iter().enumerate().skip(debut).take(visibles + 1) {
                    let r0 = egui::Rect::from_min_size(egui::pos2(full.min.x + marge + (c - debut) as f32 * (w + gap), y), Vec2::new(w, h));
                    let zone = r0.intersect(p.clip_rect());
                    if zone.height() <= 0.0 || zone.width() <= 0.0 {
                        continue;
                    }
                    let resp = ui.interact(zone, egui::Id::unique(("grand", ligne, c)), Sense::click());
                    let nom = self.games[i].name.clone();
                    let choisi = actif && c == k;
                    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, choisi, &nom));
                    if resp.clicked() {
                        if choisi {
                            act = Some((i, Act::Play));
                        } else {
                            self.grand_sel = (ligne, c);
                            ctx.request_repaint();
                        }
                    }
                    self.pochette_grande(ui, &p, if choisi { r0.expand2(Vec2::new(w, h) * 0.035) } else { r0 }, i, choisi, actif, accent, time);
                }
            }
        });
        if let Some((i, a)) = act {
            self.act(ctx, i, a);
        }
        let ecran = ctx.input(|i| i.viewport_rect());
        let s = (ecran.height() / 1080.0).min(ecran.width() / 1500.0).clamp(0.5, 3.0) * 1.35;
        self.dessine_messages(ctx, egui::pos2(ecran.max.x - 60.0 * s, ecran.min.y + 100.0 * s), s, time);
        // L'heure du haut.
        ctx.request_repaint_after(std::time::Duration::from_secs(20));
        change
    }

    #[allow(clippy::too_many_arguments)]
    fn pochette_grande(&mut self, ui: &mut egui::Ui, p: &egui::Painter, r: egui::Rect, i: usize, choisi: bool, actif: bool, accent: Color32, time: f64) {
        let tex = self.cover(time, i);
        let g = &self.games[i];
        let coin = r.width() * 0.06;
        p.rect_filled(r, coin, placeholder(&g.name));
        match &tex {
            Some(t) => {
                let mut u = ui.new_child(egui::UiBuilder::new().max_rect(r));
                u.set_clip_rect(p.clip_rect());
                egui::Image::new(t).corner_radius(coin).paint_at(&u, r);
            }
            None => drop(p.text(r.center(), egui::Align2::CENTER_CENTER, g.name.chars().next().unwrap_or('?').to_uppercase().to_string(), FontId::proportional(r.width() * 0.4), Color32::from_white_alpha(50))),
        }
        let voile = if !actif { 150 } else if !g.installed && !choisi { 110 } else { 0 };
        if voile > 0 {
            p.rect_filled(r, coin, Color32::from_black_alpha(voile));
        }
        if self.st.favs.contains(&g.id) && actif {
            let c = r.right_top() + Vec2::new(-1.0, 1.0) * r.width() * 0.12;
            p.circle_filled(c, r.width() * 0.085, Color32::from_black_alpha(160));
            draw_star(p, c, r.width() * 0.052, true, accent);
        }
        if choisi {
            p.rect_stroke(r, coin, egui::Stroke::new((r.width() * 0.022).max(2.0), Color32::WHITE), egui::StrokeKind::Outside);
        }
    }

    /// Boutique, temps de jeu, dernier lancement, mise à jour, amis qui y jouent.
    pub(crate) fn infos(&self, g: &Game) -> Vec<String> {
        let mut info: Vec<String> = vec![nom_plateforme(g.group()).trim_end_matches('s').to_string()];
        if g.playtime > 0 {
            info.push(lf!("{} de jeu", "{} played", fmt_time(g.playtime)));
        }
        if self.last(g) > 0 {
            info.push(lf!("Lancé {}", "Played {}", fmt_ago(self.last(g))));
        }
        if !g.installed {
            info.push(ln("À installer", "Not installed").into());
        } else if g.update {
            info.push(ln("Mise à jour en attente", "Update pending").into());
        } else if self.mis_a_jour(g) {
            info.push(ln("Mis à jour", "Updated").into());
        }
        if let Some(j) = self.joueurs.get(&g.id) {
            info.push(lf!("{} y joue{}", "{} playing{}", j.iter().map(|f| f.name.as_str()).collect::<Vec<_>>().join(", "), if j.len() > 1 { ln("nt", "") } else { "" }));
        }
        info
    }

    /// La grande image du jeu choisi, son logo ou son nom, ses chiffres, l'heure et les amis en ligne.
    fn fond_grand(&mut self, ui: &mut egui::Ui, full: egui::Rect, s: f32, marge: f32, i: usize, time: f64) {
        let g = self.games[i].clone();
        let cles = (format!("hero:{}", g.id), format!("logo:{}", g.id));
        let hero = self.image(time, cles.0.clone(), Kind::Hero, || (g.hero.clone(), Self::cover_srcs(&g)));
        let logo = self.image(time, cles.1.clone(), Kind::Logo, || (g.logo.clone(), vec![]));
        let ctx = ui.ctx().clone();
        let (ha, la) = (self.alpha(&ctx, &cles.0), self.alpha(&ctx, &cles.1));
        let p = ui.painter();
        let zone = egui::Rect::from_min_max(full.min, egui::pos2(full.max.x, full.min.y + full.height() * 0.68));
        if let Some(t) = &hero {
            quad(p, zone, [Color32::WHITE.gamma_multiply(ha); 4], Some((t.id(), cover_uv(t.resolution_vec2(), zone))), None);
        }
        gradient(p, egui::Rect::from_min_max(zone.min, egui::pos2(zone.min.x + zone.width() * 0.65, zone.max.y)), FOND.gamma_multiply(0.9), Color32::TRANSPARENT, true);
        gradient(p, egui::Rect::from_min_max(egui::pos2(zone.min.x, zone.max.y - zone.height() * 0.5), zone.max), Color32::TRANSPARENT, FOND, false);
        gradient(p, egui::Rect::from_min_max(zone.min, egui::pos2(zone.max.x, zone.min.y + 130.0 * s)), FOND.gamma_multiply(0.7), Color32::TRANSPARENT, false);

        let x = full.min.x + marge;
        let info = self.infos(&g);
        let bas = full.max.y - 580.0 * s;
        let ig = one_line(p, &info.join("  ·  "), FontId::proportional(24.0 * s), Color32::WHITE, full.width() * 0.6);
        p.galley(egui::pos2(x, bas - ig.size().y), ig, Color32::WHITE);
        let bas = bas - 52.0 * s;
        match &logo {
            Some(t) => {
                let d = t.resolution_vec2();
                let k = (620.0 * s / d.x).min(210.0 * s / d.y);
                egui::Image::new(t).tint(Color32::WHITE.gamma_multiply(la)).paint_at(ui, egui::Rect::from_min_size(egui::pos2(x, bas - d.y * k), d * k));
            }
            None => {
                let mut job = egui::text::LayoutJob::simple(g.name.clone(), FontId::new(76.0 * s, titre()), Color32::WHITE, full.width() * 0.55);
                job.wrap.max_rows = 2;
                let t = p.layout_job(job);
                p.galley(egui::pos2(x, bas - t.size().y), t, Color32::WHITE);
            }
        }
        let secondes = (now() as i64 + plat::local_offset()).rem_euclid(86_400);
        let en_ligne = self.friends.iter().filter(|f| f.online()).count();
        let amis = if self.friends_live && en_ligne > 0 { lf!("{en_ligne} en ligne   ", "{en_ligne} online   ") } else { String::new() };
        ui.painter().text(egui::pos2(full.max.x - marge, full.min.y + 48.0 * s), egui::Align2::RIGHT_TOP, format!("{amis}{:02}:{:02}", secondes / 3600, secondes / 60 % 60), FontId::new(26.0 * s, gras()), Color32::WHITE);
    }

    /// Les boutons du bas, cliquables aussi à la souris.
    fn aides(&self, ui: &mut egui::Ui, full: egui::Rect, s: f32, marge: f32) -> Option<Bouton> {
        let manette = MANETTE.load(Relaxed);
        let y = full.max.y - 42.0 * s;
        let mut x = full.min.x + marge;
        let mut appui = None;
        for (lettre, couleur, touche, quoi, b) in AIDES {
            let (touche, quoi) = (tr(touche), tr(quoi));
            let p = ui.painter();
            let texte = p.layout_no_wrap(quoi.into(), FontId::new(22.0 * s, gras()), Color32::WHITE);
            let (signe, large) = if manette { (p.layout_no_wrap(lettre.into(), FontId::new(20.0 * s, titre()), FOND), 36.0 * s) } else {
                let g = p.layout_no_wrap(touche.into(), FontId::new(18.0 * s, gras()), Color32::WHITE);
                let l = (g.size().x + 20.0 * s).max(36.0 * s);
                (g, l)
            };
            let boite = egui::Rect::from_min_size(egui::pos2(x, y - 18.0 * s), Vec2::new(large, 36.0 * s));
            let total = egui::Rect::from_min_max(boite.min, egui::pos2(boite.max.x + 12.0 * s + texte.size().x, boite.max.y));
            let resp = ui.interact(total.expand(6.0 * s), egui::Id::unique(("aide", lettre)), Sense::click());
            resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, quoi));
            let p = ui.painter();
            if resp.hovered() {
                p.rect_filled(total.expand2(Vec2::new(10.0, 6.0) * s), 24.0 * s, Color32::from_white_alpha(20));
            }
            if manette {
                p.circle_filled(boite.center(), 18.0 * s, couleur);
            } else {
                p.rect_filled(boite, 8.0 * s, Color32::from_white_alpha(28));
            }
            p.galley(boite.center() - signe.size() / 2.0, signe, Color32::WHITE);
            p.galley(egui::pos2(boite.max.x + 12.0 * s, y - texte.size().y / 2.0), texte, Color32::WHITE);
            if resp.clicked() {
                appui = Some(b);
            }
            x = total.max.x + 44.0 * s;
        }
        appui
    }
}
