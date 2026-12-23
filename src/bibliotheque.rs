//! La disposition « Bibliothèque » : tous les jeux dans une liste à gauche, rangés par plateforme,
//! et la page du jeu choisi à droite.
use crate::*;

/// Numéro de la section des favoris dans `State::plis` ; les autres sont les numéros de plateforme.
const FAVORIS: usize = 100;
const RESULTATS: usize = 200;
const LIGNE: f32 = 36.0;

pub(crate) struct Section {
    pub(crate) numero: usize,
    pub(crate) nom: String,
    pub(crate) jeux: Vec<usize>,
}

/// Une ligne de la liste : sa section et son jeu. Un favori a deux lignes, une dans chaque section.
pub(crate) type Ligne = (usize, usize);

/// Le premier jeu de la section d'avant ou d'après. Les sections repliées sont sautées.
pub(crate) fn autre_section(ordre: &[Ligne], ici: Ligne, apres: bool) -> Option<Ligne> {
    let debut = |n| ordre.iter().position(|l| l.0 == n);
    let d = debut(ici.0)?;
    let k = if apres {
        ordre.iter().skip(d).position(|l| l.0 != ici.0).map_or(d, |k| d + k)
    } else if ordre[d] == ici && d > 0 {
        debut(ordre[d - 1].0)?
    } else {
        d
    };
    Some(ordre[k])
}

impl App {
    /// Les jeux affichés, rangés : installés d'abord dans chaque plateforme.
    fn sections(&self, idx: &[usize], recherche: bool) -> Vec<Section> {
        if recherche {
            return vec![Section { numero: RESULTATS, nom: ln("Résultats", "Results").into(), jeux: idx.to_vec() }];
        }
        let mut liste = idx.to_vec();
        liste.sort_by_key(|&i| !self.games[i].installed);
        if let Some(c) = &self.collection {
            return vec![Section { numero: RESULTATS, nom: c.clone(), jeux: liste }];
        }
        let jeux = |f: &dyn Fn(&Game) -> bool| liste.iter().copied().filter(|&i| f(&self.games[i])).collect::<Vec<_>>();
        let mut v = vec![];
        // Un raccourci en tête : les favoris restent aussi dans leur plateforme.
        if self.filter != Filter::Hidden {
            v.push(Section { numero: FAVORIS, nom: ln("Favoris", "Favourites").into(), jeux: jeux(&|g| self.st.favs.contains(&g.id)) });
        }
        if self.filter != Filter::Fav {
            v.extend(self.st.plateformes.iter().map(|&n| Section { numero: n, nom: nom_plateforme(n).into(), jeux: jeux(&|g| g.group() == n) }));
        }
        v.retain(|s| !s.jeux.is_empty());
        v
    }

    /// Rend l'action demandée et le défilement de la page de droite.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn bibliotheque(&mut self, ui: &mut egui::Ui, full: egui::Rect, idx: &[usize], vedette: Option<usize>, clavier: bool, accent: Color32, time: f64, pad_fav: bool, dirty: &mut bool, rescan: &mut bool) -> (Option<(usize, Act)>, f32) {
        let ctx = ui.ctx().clone();
        let recherche = !plie(&self.query).is_empty();
        let sections = self.sections(idx, recherche);
        let choisi = self.choisi.as_ref().and_then(|id| idx.iter().copied().find(|&i| self.games[i].id == *id));
        let mut ici = choisi.or(vedette.filter(|v| idx.contains(v))).or_else(|| sections.first().map(|s| s.jeux[0]));
        let mut act = None;

        if let (None, Some(i)) = (choisi, ici) {
            // À l'ouverture et à chaque recherche : la liste montre le jeu de la page.
            self.choisi = Some(self.games[i].id.clone());
            self.sel_moved = true;
        }
        let ordre: Vec<Ligne> = sections.iter().filter(|s| !self.st.plis.contains(&s.numero)).flat_map(|s| s.jeux.iter().map(|&i| (s.numero, i))).collect();
        // La ligne choisie ; à défaut, la première qui montre ce jeu.
        let mut ligne = ici.and_then(|i| ordre.iter().copied().find(|&l| Some(l.0) == self.section && l.1 == i).or_else(|| ordre.iter().copied().find(|l| l.1 == i)));
        if let (true, Some(i)) = (clavier, ici) {
            use egui::Key;
            let k = ordre.iter().position(|&l| Some(l) == ligne);
            let voisine = |apres| ligne.and_then(|l| autre_section(&ordre, l, apres)).unwrap_or_else(|| ordre[0]);
            let appui = |k| ctx.input(|i| i.key_pressed(k));
            let texte = ctx.memory(|m| m.focused().is_some());
            let saut = self.saut.take();
            let vers = if ordre.is_empty() {
                None
            } else if appui(Key::ArrowDown) {
                Some(ordre[k.map_or(0, |k| (k + 1).min(ordre.len() - 1))])
            } else if appui(Key::ArrowUp) {
                Some(ordre[k.map_or(0, |k| k.saturating_sub(1))])
            } else if saut == Some(true) || !texte && appui(Key::ArrowRight) {
                Some(voisine(true))
            } else if saut == Some(false) || !texte && appui(Key::ArrowLeft) {
                Some(voisine(false))
            } else {
                None
            };
            if let Some((s, j)) = vers {
                (ligne, ici, self.section) = (vers, Some(j), Some(s));
                self.choisis(j, time);
                self.sel_moved = true;
            } else if appui(Key::Enter) && (!texte || recherche) {
                act = Some((i, Act::Play));
            }
        }
        if let (true, Some(i)) = (pad_fav, ici) {
            act = Some((i, Act::Fav));
        }

        let l = (full.width() * 0.26).clamp(250.0, 330.0);
        let panneau = egui::Rect::from_min_size(full.min, Vec2::new(l, full.height()));
        let droite = egui::Rect::from_min_max(egui::pos2(panneau.max.x, full.min.y), full.max);
        ui.painter().rect_filled(panneau, 0.0, FOND.gamma_multiply(0.72));
        ui.painter().vline(panneau.max.x, panneau.y_range(), egui::Stroke::new(1.0, Color32::from_white_alpha(20)));

        let tete = egui::Rect::from_min_size(egui::pos2(full.min.x + 20.0, full.min.y + BARRE_H), Vec2::new(l - 28.0, 44.0));
        self.tete_liste(&mut ui.new_child(egui::UiBuilder::new().max_rect(tete).layout(Layout::right_to_left(Align::Center))), idx.len(), recherche, time, dirty, rescan);

        let zone = egui::Rect::from_min_max(egui::pos2(full.min.x + 8.0, tete.max.y + 4.0), egui::pos2(panneau.max.x - 4.0, full.max.y));
        let mut u = ui.new_child(egui::UiBuilder::new().max_rect(zone));
        egui::ScrollArea::vertical().id_salt("liste-jeux").auto_shrink([false, false]).show(&mut u, |ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            for (n, s) in sections.iter().enumerate() {
                if n > 0 {
                    ui.add_space(6.0);
                }
                let pliable = s.numero != RESULTATS;
                let ouverte = !self.st.plis.contains(&s.numero);
                if pliable && titre_section(ui, s, ouverte) {
                    if ouverte {
                        self.st.plis.insert(s.numero);
                    } else {
                        self.st.plis.remove(&s.numero);
                    }
                    *dirty = true;
                }
                if !ouverte && pliable {
                    continue;
                }
                for &i in &s.jeux {
                    let (resp, a) = self.ligne_jeu(ui, i, ligne == Some((s.numero, i)), accent, time);
                    if resp.clicked() && !self.popup_at_press {
                        self.section = Some(s.numero);
                        self.choisis(i, time);
                        ctx.request_repaint();
                    }
                    if resp.double_clicked() {
                        act = Some((i, Act::Play));
                    }
                    if a.is_some() {
                        act = a.map(|a| (i, a));
                    }
                }
            }
            ui.add_space(16.0);
        });
        self.sel_moved = false;

        let Some(i) = ici else {
            let t = if recherche { ln("Aucun jeu ne porte ce nom", "No game has that name") } else { ln("Aucun jeu à afficher", "No games to show") };
            ui.painter().text(droite.center(), egui::Align2::CENTER_CENTER, t, FontId::new(24.0, gras()), Color32::WHITE);
            return (act, 0.0);
        };
        let tirage = self.hasard.as_ref() == Some(&self.games[i].id);
        let a = since(&ctx, self.hero_t0, 0.2);
        let mut u = ui.new_child(egui::UiBuilder::new().max_rect(droite));
        u.set_clip_rect(droite.intersect(ui.clip_rect()));
        let id = self.games[i].id.clone();
        let defile = egui::ScrollArea::vertical().id_salt(("page-jeu", &id)).auto_shrink([false, false]).show(&mut u, |ui| {
            ui.multiply_opacity(a);
            let mut r = None;
            let h = (full.height() * 0.62).clamp(320.0, 580.0);
            let etiquette = if tirage { ln("Au hasard", "Random") } else { nom_plateforme(self.games[i].group()).trim_end_matches('s') };
            ui.scope(|ui| r = self.hero(ui, i, h, accent, time, tirage, Some(etiquette)));
            egui::Frame::new().inner_margin(egui::Margin { left: MARGE as i8, right: MARGE as i8, top: 0, bottom: 24 }).show(ui, |ui| {
                ui.set_clip_rect(ui.clip_rect().intersect(egui::Rect::everything_below(full.min.y + BARRE_H)));
                r = self.actions_jeu(ui, i).or(r);
                self.recents(ui, i, time);
            });
            r
        });
        if let Some(a) = defile.inner {
            act = Some((i, a));
        }
        (act, defile.state.clamped_offset().y)
    }

    /// Ouvre la section d'un jeu choisi ailleurs que dans la liste.
    pub(crate) fn deplie(&mut self, i: usize) {
        let en_favoris = self.st.favs.contains(&self.games[i].id) && self.filter != Filter::Hidden && (self.filter == Filter::Fav || !self.st.plis.contains(&FAVORIS));
        let numero = if en_favoris { FAVORIS } else { self.games[i].group() };
        self.st.plis.remove(&numero);
        self.section = Some(numero);
        self.sel_moved = true;
    }

    fn choisis(&mut self, i: usize, time: f64) {
        let id = Some(self.games[i].id.clone());
        if self.choisi != id {
            self.choisi = id;
            self.hasard = None;
            if !CLAVIER.load(Relaxed) {
                self.hero_t0 = time;
            }
        }
    }

    /// Ce que montre la liste, et ses trois boutons.
    fn tete_liste(&mut self, ui: &mut egui::Ui, combien: usize, recherche: bool, time: f64, dirty: &mut bool, rescan: &mut bool) {
        let ctx = ui.ctx().clone();
        ui.spacing_mut().item_spacing.x = 0.0;
        let teinte = |h| mix(Color32::from_gray(215), Color32::WHITE, h);
        let (resp, h) = nav_button(ui, None, if self.scan_rx.is_some() { ln("Recherche des jeux…", "Looking for games…") } else { ln("Rescanner les bibliothèques (F5)", "Rescan libraries (F5)") });
        *rescan |= resp.clicked();
        match self.spin(&ctx, time) {
            Some(angle) => draw_refresh_turned(&ui.painter().clone().with_clip_rect(resp.rect), resp.rect.center(), teinte(h), angle),
            None => draw_refresh(ui.painter(), resp.rect.center(), teinte(h)),
        }
        if self.candidats.len() > 1 && !recherche {
            let (resp, h) = nav_button(ui, None, ln("Au hasard : propose un jeu installé, sans le lancer", "Random: suggests an installed game without starting it"));
            draw_dice(ui.painter(), resp.rect.center(), teinte(h));
            if resp.clicked() {
                self.tire_au_sort(&ctx);
            }
        }
        let (resp, h) = nav_button(ui, None, ln("Trier et filtrer", "Sort and filter"));
        draw_tri(ui.painter(), resp.rect.center(), teinte(h));
        egui::Popup::menu(&resp).show(|ui| {
            ui.set_min_width(190.0);
            *dirty |= self.menu_tri_filtre(ui, ln("Tous les jeux", "All games"));
        });
        let nom = match (recherche, &self.collection, self.filter) {
            (true, ..) => ln("Résultats", "Results"),
            (_, Some(c), _) => c,
            (_, _, Filter::All) => ln("Jeux", "Games"),
            (_, _, Filter::Installed) => ln("Installés", "Installed"),
            (_, _, Filter::Distant) => ln("À installer", "Not installed"),
            (_, _, Filter::Fav) => ln("Favoris", "Favourites"),
            (_, _, Filter::Hidden) => ln("Masqués", "Hidden"),
        };
        let (p, r) = (ui.painter(), ui.available_rect_before_wrap());
        let nb = p.layout_no_wrap(combien.to_string(), FontId::proportional(14.0), DOUX);
        let g = one_line(p, nom, FontId::new(18.0, gras()), Color32::WHITE, r.width() - nb.size().x - 14.0);
        let x = r.min.x + g.size().x + 8.0;
        p.galley(egui::pos2(r.min.x, r.center().y - g.size().y / 2.0), g, Color32::WHITE);
        p.galley(egui::pos2(x, r.center().y - nb.size().y / 2.0 + 1.0), nb, DOUX);
    }

    fn ligne_jeu(&mut self, ui: &mut egui::Ui, i: usize, choisi: bool, accent: Color32, time: f64) -> (egui::Response, Option<Act>) {
        let (r, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width() - 8.0, LIGNE), Sense::click());
        if choisi && self.sel_moved {
            ui.scroll_to_rect_animation(r.expand2(Vec2::new(0.0, 44.0)), None, egui::style::ScrollAnimation::none());
        }
        if !ui.is_rect_visible(r) {
            return (resp, None);
        }
        let g = self.games[i].clone();
        let cle = format!("mini:{}", g.id);
        let tex = self.image(time, cle.clone(), Kind::Avatar, || (Self::cover_srcs(&g), vec![]));
        let a = self.alpha(ui.ctx(), &cle);
        let h = fade(ui.ctx(), resp.id.with("survol"), resp.hovered() && !choisi, 0.1);
        let p = ui.painter().clone();
        if choisi {
            p.rect_filled(r, 9.0, Color32::WHITE);
        } else if h > 0.0 {
            p.rect_filled(r, 9.0, Color32::from_white_alpha((24.0 * h) as u8));
        }
        let v = egui::Rect::from_center_size(egui::pos2(r.min.x + 22.0, r.center().y), Vec2::splat(26.0));
        if tex.is_none() || a < 1.0 {
            p.rect_filled(v, 6.0, placeholder(&g.name));
            p.text(v.center(), egui::Align2::CENTER_CENTER, g.name.chars().next().unwrap_or('?').to_uppercase(), FontId::new(13.0, gras()), Color32::WHITE);
        }
        if let Some(t) = tex {
            egui::Image::new(&t).corner_radius(6.0).tint(Color32::from_gray(if g.installed || choisi { 255 } else { 130 }).gamma_multiply(a)).paint_at(ui, v);
        }
        // À droite : un ami y joue, une mise à jour, un favori.
        let mut x = r.max.x - 10.0;
        let ami = self.joueurs.get(&g.id).and_then(|j| j.first()).cloned();
        if let Some(f) = &ami {
            let c = egui::Rect::from_center_size(egui::pos2(x - 10.0, r.center().y), Vec2::splat(20.0));
            p.circle_filled(c.center(), 12.0, EN_JEU);
            let t = self.friend_avatar(time, f);
            round_image(ui, t.as_ref(), c, &f.name, 1.0);
            x -= 28.0;
        }
        let maj = g.update || self.mis_a_jour(&g);
        if maj {
            p.circle_filled(egui::pos2(x - 5.0, r.center().y), 4.0, if choisi { mix(accent, FOND, 0.3) } else { accent });
            x -= 16.0;
        }
        let encre = match (choisi, g.installed) {
            (true, _) => FOND,
            (_, true) => Color32::from_gray(238),
            _ => Color32::from_gray(158),
        };
        let nom = one_line(&p, &g.name, FontId::proportional(14.5), encre, x - v.max.x - 14.0);
        let coupe = nom.elided;
        p.galley(egui::pos2(v.max.x + 10.0, r.center().y - nom.size().y / 2.0), nom, encre);
        let mut dit = vec![g.name.clone()];
        if !g.installed {
            dit.push(ln("à installer", "not installed").into());
        }
        if maj {
            dit.push(if g.update { ln("mise à jour en attente", "update pending").into() } else { ln("mis à jour", "updated").into() });
        }
        if let Some(f) = &ami {
            dit.push(lf!("{} y joue", "{} is playing", f.name));
        }
        resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, choisi, dit.join(", ")));
        let act = self.game_menu(&resp, i);
        let resp = if coupe || dit.len() > 1 { resp.on_hover_text(dit.join("\n")) } else { resp };
        (resp, act)
    }

    fn actions_jeu(&mut self, ui: &mut egui::Ui, i: usize) -> Option<Act> {
        let g = self.games[i].clone();
        let mut act = None;
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(8.0, 8.0);
            ui.spacing_mut().button_padding = Vec2::new(14.0, 8.0);
            let masque = self.st.hidden.contains(&g.id);
            act = self.menu_collections(ui, &g.id);
            let boutons = [
                (g.dir.is_some(), ln("Ouvrir le dossier", "Open folder"), Act::Folder),
                (matches!(g.store, Store::Steam | Store::Epic | Store::Gog), ln("Page du magasin", "Store page"), Act::StorePage),
                (true, ln("Changer la pochette…", "Change cover…"), Act::Cover),
                (true, if masque { ln("Réafficher", "Show again") } else { ln("Masquer", "Hide") }, Act::Hide),
            ];
            for (_, nom, a) in boutons.into_iter().filter(|b| b.0) {
                if ui.button(nom).clicked() {
                    act = Some(a);
                }
            }
        });
        act
    }

    /// Les derniers jeux lancés : un clic ouvre leur page.
    fn recents(&mut self, ui: &mut egui::Ui, ici: usize, time: f64) {
        let mut v: Vec<usize> = (0..self.games.len()).filter(|&i| i != ici && self.games[i].installed && self.last(&self.games[i]) > 0 && !self.st.hidden.contains(&self.games[i].id) && !self.st.plateformes_cachees.contains(&self.games[i].group())).collect();
        if v.is_empty() {
            return;
        }
        v.sort_by_key(|&i| std::cmp::Reverse(self.last(&self.games[i])));
        ui.add_space(22.0);
        section_title(ui, ln("Joués récemment", "Recently played"), None);
        ui.add_space(4.0);
        let (gap, place) = (14.0, ui.available_width());
        let n = ((place + gap) / (128.0 + gap)).floor().max(2.0);
        let w = ((place - (n - 1.0) * gap) / n).min(150.0);
        let mut choix = None;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for &i in v.iter().take(n as usize) {
                let (r, resp) = ui.allocate_exact_size(Vec2::new(w, w * 1.5 + 30.0), Sense::click());
                let nom = self.games[i].name.clone();
                resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, lf!("Voir {nom}", "View {nom}")));
                let v = egui::Rect::from_min_size(r.min, Vec2::new(w, w * 1.5));
                let h = fade(ui.ctx(), resp.id.with("survol"), resp.hovered(), 0.12);
                match self.cover(time, i) {
                    Some(t) => egui::Image::new(&t).corner_radius(10.0).paint_at(ui, v),
                    None => {
                        let p = ui.painter();
                        p.rect_filled(v, 10.0, placeholder(&nom));
                        let g = p.layout(nom.clone(), FontId::new(15.0, gras()), Color32::WHITE, w - 20.0);
                        p.with_clip_rect(v).galley(v.center() - g.size() / 2.0, g, Color32::WHITE);
                    }
                }
                if h > 0.0 {
                    ui.painter().rect_stroke(v, 10.0, egui::Stroke::new(2.0, Color32::WHITE.gamma_multiply(h)), egui::StrokeKind::Outside);
                }
                let p = ui.painter();
                p.galley(egui::pos2(r.min.x, v.max.y + 9.0), one_line(p, &cap(&fmt_ago(self.last(&self.games[i]))), FontId::proportional(13.0), DOUX, w), DOUX);
                if resp.on_hover_text(&nom).clicked() {
                    choix = Some(i);
                }
            }
        });
        if let Some(i) = choix {
            self.choisis(i, time);
            self.deplie(i);
            ui.ctx().request_repaint();
        }
    }
}

/// Le nom d'une plateforme, avec sa flèche. Vrai si on la plie ou la déplie.
fn titre_section(ui: &mut egui::Ui, s: &Section, ouverte: bool) -> bool {
    let (r, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width() - 8.0, 34.0), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, ouverte, lf!("{}, {} jeux", "{}, {} games", s.nom, s.jeux.len())));
    let h = fade(ui.ctx(), resp.id.with("survol"), resp.hovered(), 0.1);
    let p = ui.painter();
    if h > 0.0 {
        p.rect_filled(r, 9.0, Color32::from_white_alpha((16.0 * h) as u8));
    }
    let c = egui::pos2(r.min.x + 16.0, r.center().y);
    let fleche = if ouverte { [(-4.5, -2.0), (0.0, 2.5), (4.5, -2.0)] } else { [(-2.0, -4.5), (2.5, 0.0), (-2.0, 4.5)] };
    p.line(fleche.map(|(x, y)| c + Vec2::new(x, y)).to_vec(), egui::Stroke::new(2.0, DOUX));
    let g = p.layout_no_wrap(s.nom.clone(), FontId::new(14.0, gras()), Color32::WHITE);
    let x = r.min.x + 32.0 + g.size().x + 8.0;
    p.galley(egui::pos2(r.min.x + 32.0, r.center().y - g.size().y / 2.0), g, Color32::WHITE);
    p.text(egui::pos2(x, r.center().y), egui::Align2::LEFT_CENTER, s.jeux.len().to_string(), FontId::proportional(13.0), DOUX);
    resp.clicked()
}
