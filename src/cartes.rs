use crate::*;

impl App {
    pub(crate) fn card(&mut self, ui: &mut egui::Ui, i: usize, w: f32, accent: Color32, selected: bool, show_store: bool) -> Option<Act> {
        let now_t = ui.input(|i| i.time);
        let cover_h = (w * 1.5).round();
        let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, cover_h + 48.0), Sense::click());
        if selected && self.sel_moved {
            ui.scroll_to_rect_animation(rect.expand2(Vec2::new(0.0, 16.0)).with_min_y(rect.min.y - BARRE_H - 16.0), None, egui::style::ScrollAnimation::none());
            self.sel_moved = false;
        }
        if !ui.is_rect_visible(rect) {
            return None;
        }
        let tex = self.cover(now_t, i);
        let tex_a = self.alpha(ui.ctx(), &self.games[i].id.clone());
        let g = &self.games[i];
        let base = egui::Rect::from_min_size(rect.min, Vec2::new(w, cover_h));
        let fav = self.st.favs.contains(&g.id);
        let star_rect = egui::Rect::from_center_size(base.right_top() + Vec2::new(-18.0, 18.0), Vec2::splat(26.0));
        let star = ui.interact(star_rect, resp.id.with("etoile"), Sense::click());
        let over = resp.hovered() || star.hovered();
        let hover = fade(ui.ctx(), resp.id.with("survol"), over, 0.15);
        let star_h = fade(ui.ctx(), star.id.with("survol"), star.hovered(), 0.12);
        let lift = if moves() { 4.0 * hover } else { 0.0 };
        let cover = base.translate(Vec2::new(0.0, -lift));
        let star_c = star_rect.center() - Vec2::new(0.0, lift);
        let p = ui.painter();
        let r = 12.0;
        p.add(egui::epaint::Shadow { offset: [0, 6], blur: 18, spread: 0, color: Color32::from_black_alpha((80.0 + 60.0 * hover) as u8) }.as_shape(cover, r));
        if tex.is_none() || tex_a < 1.0 {
            p.rect_filled(cover, r, placeholder(&g.name));
            let initial = g.name.chars().next().unwrap_or('?').to_uppercase().to_string();
            p.text(cover.center(), egui::Align2::CENTER_CENTER, initial, FontId::proportional(w * 0.4), Color32::from_white_alpha(50));
        }
        if let Some(t) = &tex {
            egui::Image::new(t).corner_radius(r).tint(Color32::WHITE.gamma_multiply(tex_a)).paint_at(ui, cover);
        }
        if !g.installed {
            p.rect_filled(cover, r, Color32::from_black_alpha((130.0 - 40.0 * hover) as u8));
            if hover > 0.0 {
                draw_download(p, cover.center(), hover);
            }
        }
        let star_a = if fav { 1.0 } else { hover };
        if star_a > 0.0 {
            p.circle_filled(star_c, 13.0, Color32::from_black_alpha(((160.0 + 60.0 * star_h) * star_a) as u8));
            let col = if fav { accent } else { Color32::from_white_alpha((200.0 + 55.0 * star_h) as u8) };
            draw_star(p, star_c, 8.0, fav, col.gamma_multiply(star_a));
        }
        p.rect_stroke(cover, r, egui::Stroke::new(1.0, Color32::from_white_alpha(14)), egui::StrokeKind::Inside);
        let joueurs = self.joueurs.get(&g.id).cloned().unwrap_or_default();
        for (k, f) in joueurs.iter().take(3).enumerate().rev() {
            let c = egui::Rect::from_center_size(cover.left_bottom() + Vec2::new(24.0 + 20.0 * k as f32, -24.0), Vec2::splat(30.0));
            p.circle_filled(c.center(), 17.0, EN_JEU);
            let tex = f.avatar_hash().and_then(|h| self.tex.get(&format!("ava:{h}")));
            round_image(ui, tex, c, &f.name, 1.0);
        }
        if selected {
            p.rect_stroke(cover, r, egui::Stroke::new(3.0, Color32::WHITE), egui::StrokeKind::Outside);
        } else if hover > 0.0 {
            p.rect_stroke(cover, r, egui::Stroke::new(2.0, accent.gamma_multiply(hover)), egui::StrokeKind::Outside);
        }
        let name = one_line(p, &g.name, FontId::new(14.0, gras()), Color32::WHITE, w - 2.0);
        p.galley(egui::pos2(rect.min.x + 1.0, cover.max.y + 9.0), name, Color32::WHITE);
        let mut parts: Vec<String> = vec![];
        if show_store {
            parts.push(
                match g.store {
                    Store::Other => ln("Autre", "Other"),
                    _ => nom_plateforme(g.group()),
                }
                .into(),
            );
        }
        if g.downloading {
            parts.push(ln("Téléchargement en cours", "Downloading").into());
        }
        if g.update {
            parts.push(ln("Mise à jour en attente", "Update pending").into());
        } else if self.mis_a_jour(g) {
            parts.push(ln("Mis à jour", "Updated").into());
        }
        if g.playtime > 0 {
            parts.push(fmt_time(g.playtime));
        } else if g.installed && g.store == Store::Steam && self.last(g) == 0 {
            parts.push(ln("Jamais lancé", "Never played").into());
        }
        let sub = one_line(p, &parts.join(" · "), FontId::proportional(12.5), DOUX, w - 2.0);
        let a11y = if g.installed { g.name.clone() } else { lf!("{}, à installer", "{}, not installed", g.name) };
        let a11y = if parts.is_empty() { a11y } else { format!("{a11y}, {}", parts.join(", ")) };
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &a11y));
        let star_label = lf!("{} : {}", "{}: {}", g.name, if fav { ln("retirer des favoris", "remove from favourites") } else { ln("ajouter aux favoris", "add to favourites") });
        star.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &star_label));
        p.galley(egui::pos2(rect.min.x + 1.0, cover.max.y + 28.0), sub, DOUX);

        let mut tip = match (g.installed, g.update) {
            (false, _) if g.downloading => ln("Téléchargement en cours (clique pour ouvrir le lanceur)", "Downloading (click to open the launcher)").to_string(),
            (false, _) => ln("Installer (ouvre Steam / Epic)", "Install (opens Steam / Epic)").to_string(),
            (true, true) => ln("Lancer (Steam fera d'abord la mise à jour)", "Play (Steam will update it first)").to_string(),
            (true, false) => ln("Lancer", "Play").to_string(),
        };
        let last = self.last(g);
        if last > 0 {
            tip += &lf!("\nDernier lancement : {}", "\nLast played: {}", fmt_ago(last));
        }
        if g.size > 0 {
            tip += &lf!("\n{} sur le disque", "\n{} on disk", fmt_go(g.size));
        }
        if !joueurs.is_empty() {
            let noms: Vec<&str> = joueurs.iter().map(|f| f.name.as_str()).collect();
            tip += &lf!("\n{} {} en ce moment", "\n{} {} right now", noms.join(", "), if noms.len() > 1 { ln("y jouent", "are playing") } else { ln("y joue", "is playing") });
        }
        tip += ln("\nClic droit : plus d'actions", "\nRight-click: more actions");
        let resp = resp.on_hover_text(tip);
        let mut act = self.game_menu(&resp, i);
        if self.popup_at_press {
        } else if star.clicked() {
            act = Some(Act::Fav);
        } else if resp.clicked() {
            act = Some(Act::Play);
        }
        act
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn hero(&mut self, ui: &mut egui::Ui, i: usize, h: f32, accent: Color32, now_t: f64, tirage: bool, etiquette: Option<&str>) -> Option<Act> {
        let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), h), Sense::click());
        let g = self.games[i].clone();
        let ctx = ui.ctx().clone();
        // Sans étiquette : la disposition Classique, où l'image remplit déjà la fenêtre derrière.
        let plein = etiquette.is_none();
        let text_w = (rect.width() * 0.55).clamp(320.0, 600.0);
        if !plein {
            self.image_bandeau(ui, rect, &g, text_w, now_t);
        }

        let x0 = rect.min.x + MARGE;
        let btn_y = rect.max.y - (if plein { 8.0 } else if h < 400.0 { 30.0 } else { 44.0 }) - 46.0;
        let last = self.last(&g);
        let mut info: Vec<String> = vec![];
        if g.playtime > 0 {
            info.push(lf!("{} de jeu", "{} played", fmt_time(g.playtime)));
        }
        if last > 0 {
            info.push(lf!("Lancé {}", "Played {}", fmt_ago(last)));
        }
        if g.size > 0 {
            info.push(fmt_go(g.size));
        }
        if etiquette.is_some() {
            info = self.infos(&g).split_off(1);
            if g.size > 0 {
                info.push(fmt_go(g.size));
            }
        }
        let label = if let Some(e) = etiquette {
            e
        } else if tirage {
            ln("Au hasard", "Random")
        } else if last > 0 { ln("Dernier lancé", "Last played") } else { ln("Le plus joué", "Most played") };
        let menu = self.game_menu(&resp, i);
        // En défilant, le texte s'arrête sous la barre du haut : elle est translucide et porte des icônes.
        let haut = ctx.content_rect().min.y + BARRE_H;
        ui.set_clip_rect(ui.clip_rect().intersect(egui::Rect::everything_below(haut)));
        let p = ui.painter_at(rect);
        self.fiche(ui, &p, i, egui::pos2(x0, btn_y), Vec2::new(text_w, (h * 0.3).min(h - 244.0).clamp(70.0, if plein { 210.0 } else { 150.0 })), Some(label), info.join("  ·  "), tirage, accent, now_t).or(menu)
    }

    fn image_bandeau(&mut self, ui: &egui::Ui, rect: egui::Rect, g: &Game, text_w: f32, now_t: f64) {
        let h = rect.height();
        let hero = self.image(now_t, format!("hero:{}", g.id), Kind::Hero, || (g.hero.clone(), Self::cover_srcs(g)));
        let ctx = ui.ctx().clone();
        let hero_a = self.alpha(&ctx, &format!("hero:{}", g.id));
        let p = ui.painter_at(rect);
        // Le bas du bandeau s'efface dans la lumière du jeu, ou dans ce qu'il y a derrière la fenêtre.
        let cut = Some(rect.max.y - h * 0.5);
        quad(&p, rect, [SURFACE; 4], None, cut);
        if hero.is_none() || hero_a < 1.0 {
            let pl = placeholder(&g.name);
            quad(&p, rect, [SURFACE, pl, pl, SURFACE], None, cut);
        }
        if let Some(t) = &hero {
            quad(&p, rect, [Color32::WHITE.gamma_multiply(hero_a); 4], Some((t.id(), cover_uv(t.resolution_vec2(), rect))), cut);
        }
        let w = rect.width();
        let plateau = rect.min.x + MARGE + text_w;
        let ombre = FOND.gamma_multiply(0.86);
        let t = Color32::TRANSPARENT;
        quad(&p, egui::Rect::from_min_max(rect.min, egui::pos2(plateau, rect.max.y)), [ombre; 4], None, cut);
        quad(&p, egui::Rect::from_min_max(egui::pos2(plateau, rect.min.y), egui::pos2(plateau + w * 0.3, rect.max.y)), [ombre, t, t, ombre], None, cut);
        gradient(&p, egui::Rect::from_min_max(rect.min, egui::pos2(rect.max.x, rect.min.y + 120.0)), FOND.gamma_multiply(0.7), t, false);
    }

    /// Le logo du jeu (ou son nom), ses chiffres et ses boutons. `pos` : le coin des boutons ; `place` : largeur du texte, hauteur du logo.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn fiche(&mut self, ui: &mut egui::Ui, p: &egui::Painter, i: usize, pos: egui::Pos2, place: Vec2, label: Option<&str>, info: String, tirage: bool, accent: Color32, now_t: f64) -> Option<Act> {
        let ctx = ui.ctx().clone();
        let g = self.games[i].clone();
        let logo_key = format!("logo:{}", g.id);
        let logo = self.image(now_t, logo_key.clone(), Kind::Logo, || (g.logo.clone(), vec![]));
        let logo_wait = !self.tried.contains(&logo_key) && self.requested.get(&logo_key).is_some_and(|t| now_t - t < 1.5) && !self.missing.contains(&logo_key);
        if logo.is_none() && logo_wait {
            ctx.request_repaint_after(std::time::Duration::from_millis(1600));
        }
        let logo_a = self.alpha(&ctx, &logo_key);
        let (x0, btn_y, text_w) = (pos.x, pos.y, place.x);
        // Sur l'image en plein cadre, le gris doux se perdrait dans un ciel clair.
        let encre = if self.st.disposition == CLASSIQUE { Color32::from_gray(228) } else { DOUX };
        let info_g = one_line(p, &info, FontId::proportional(16.0), encre, text_w);
        let info_y = btn_y - 20.0 - info_g.size().y;
        let title_bottom = info_y - 12.0;
        let max_logo = Vec2::new(text_w.min(440.0), place.y);
        let title_top = match (&logo, logo_wait) {
            (Some(t), _) => {
                let s = t.resolution_vec2();
                let k = (max_logo.x / s.x).min(max_logo.y / s.y);
                let r = egui::Rect::from_min_size(egui::pos2(x0, title_bottom - s.y * k), s * k);
                egui::Image::new(t).tint(Color32::WHITE.gamma_multiply(logo_a)).paint_at(ui, r);
                r.min.y
            }
            (None, true) => title_bottom - max_logo.y,
            (None, false) => {
                let mut job = egui::text::LayoutJob::simple(g.name.clone(), FontId::new(if place.y < 120.0 { 40.0 } else { 52.0 }, titre()), Color32::WHITE, text_w);
                job.wrap.max_rows = 2;
                let galley = p.layout_job(job);
                let top = title_bottom - galley.size().y;
                p.galley(egui::pos2(x0, top), galley, Color32::WHITE);
                top
            }
        };
        if let Some(label) = label {
            p.text(egui::pos2(x0, title_top - 12.0), egui::Align2::LEFT_BOTTOM, label, FontId::new(15.0, gras()), Color32::WHITE);
        }
        p.galley(egui::pos2(x0, info_y), info_g, encre);

        self.boutons_jeu(ui, p, &g, pos, tirage, accent)
    }

    /// « Jouer », « Favori », et « Un autre » après un tirage au sort.
    pub(crate) fn boutons_jeu(&mut self, ui: &mut egui::Ui, p: &egui::Painter, g: &Game, pos: egui::Pos2, tirage: bool, accent: Color32) -> Option<Act> {
        let ctx = ui.ctx().clone();
        let (x0, btn_y, btn_h) = (pos.x, pos.y, 46.0);
        let mut act = None;
        let jouer_r = egui::Rect::from_min_size(egui::pos2(x0, btn_y), Vec2::new(150.0, btn_h));
        let jouer = ui.interact(jouer_r, egui::Id::unique("hero-jouer"), Sense::click());
        let verbe = if g.installed { ln("Jouer", "Play") } else { ln("Installer", "Install") };
        jouer.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, lf!("{verbe} : {}", "{verbe}: {}", g.name)));
        let (jh, jp) = (fade(&ctx, jouer.id.with("survol"), jouer.hovered(), 0.12), press(&ctx, &jouer));
        let jouer_r = egui::Rect::from_center_size(jouer_r.center(), jouer_r.size() * jp);
        p.rect_filled(jouer_r, jouer_r.height() / 2.0, mix(Color32::WHITE, Color32::from_gray(225), jh));
        let tg = p.layout_no_wrap(verbe.into(), FontId::new(17.0 * jp, gras()), FOND);
        let tx = jouer_r.center().x - (tg.size().x + 20.0) / 2.0;
        draw_play(p, egui::pos2(tx + 6.0, jouer_r.center().y), FOND);
        p.galley(egui::pos2(tx + 20.0, jouer_r.center().y - tg.size().y / 2.0), tg, FOND);

        let fav = self.st.favs.contains(&g.id);
        let fav_r = egui::Rect::from_min_size(egui::pos2(jouer_r.max.x + 12.0, btn_y), Vec2::new(136.0, btn_h));
        let favb = ui.interact(fav_r, egui::Id::unique("hero-fav"), Sense::click());
        favb.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, true, fav, lf!("Favori : {}", "Favourite: {}", g.name)));
        let (fh, fp) = (fade(&ctx, favb.id.with("survol"), favb.hovered(), 0.12), press(&ctx, &favb));
        let fav_r = egui::Rect::from_center_size(fav_r.center(), fav_r.size() * fp);
        p.rect_filled(fav_r, fav_r.height() / 2.0, Color32::from_white_alpha((28.0 + 18.0 * fh) as u8));
        p.rect_stroke(fav_r, fav_r.height() / 2.0, egui::Stroke::new(1.0, Color32::from_white_alpha(40)), egui::StrokeKind::Inside);
        let fg = p.layout_no_wrap(ln("Favori", "Favourite").into(), FontId::new(16.0 * fp, gras()), Color32::WHITE);
        let fx = fav_r.center().x - (fg.size().x + 24.0) / 2.0;
        draw_star(p, egui::pos2(fx + 8.0, fav_r.center().y), 8.0, fav, if fav { accent } else { Color32::WHITE });
        p.galley(egui::pos2(fx + 24.0, fav_r.center().y - fg.size().y / 2.0), fg, Color32::WHITE);
        let favb = favb.on_hover_text(if fav { ln("Retirer des favoris", "Remove from favourites") } else { ln("Ajouter aux favoris", "Add to favourites") });
        let mut autre = false;
        if tirage {
            let r = egui::Rect::from_min_size(egui::pos2(x0 + 150.0 + 12.0 + 136.0 + 12.0, btn_y), Vec2::new(140.0, btn_h));
            let b = ui.interact(r, egui::Id::unique("hero-autre"), Sense::click());
            b.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, ln("Un autre jeu au hasard", "Another random game")));
            let (h, a) = (fade(&ctx, b.id.with("survol"), b.hovered(), 0.12), press(&ctx, &b));
            let r = egui::Rect::from_center_size(r.center(), r.size() * a);
            p.rect_filled(r, r.height() / 2.0, Color32::from_white_alpha((28.0 + 18.0 * h) as u8));
            p.rect_stroke(r, r.height() / 2.0, egui::Stroke::new(1.0, Color32::from_white_alpha(40)), egui::StrokeKind::Inside);
            let g = p.layout_no_wrap(ln("Un autre", "Another one").into(), FontId::new(16.0 * a, gras()), Color32::WHITE);
            let x = r.center().x - (g.size().x + 24.0) / 2.0;
            draw_dice(p, egui::pos2(x + 8.0, r.center().y), Color32::WHITE);
            p.galley(egui::pos2(x + 24.0, r.center().y - g.size().y / 2.0), g, Color32::WHITE);
            autre = b.clicked();
        }
        if autre {
            act = Some(Act::Autre);
        } else if !self.popup_at_press {
            if jouer.clicked() {
                act = Some(Act::Play);
            } else if favb.clicked() {
                act = Some(Act::Fav);
            }
        }
        act
    }
}
