use crate::*;

impl App {
    pub(crate) fn friend_avatar(&mut self, now_t: f64, f: &Friend) -> Option<TextureHandle> {
        let hash = f.avatar_hash()?.to_string();
        self.image(now_t, format!("ava:{hash}"), Kind::Avatar, || (vec![Src::Url(format!("https://avatars.steamstatic.com/{hash}_medium.jpg"), format!("ava_{hash}.jpg"))], vec![]))
    }

    pub(crate) fn friends_row(&mut self, ui: &mut egui::Ui, now_t: f64, bg: Color32) -> Option<egui::Rect> {
        if self.friends.is_empty() {
            return None;
        }
        let shown: Vec<Friend> = self.friends.iter().take(5).cloned().collect();
        let more = self.friends.len() - shown.len();
        let (size, step) = (32.0, 24.0);
        let more_g = (more > 0).then(|| ui.painter().layout_no_wrap(format!("+{more}"), FontId::new(13.0, gras()), Color32::WHITE));
        let w = size + step * (shown.len() - 1) as f32 + more_g.as_ref().map_or(0.0, |g| g.size().x + 26.0);
        let (r, resp) = ui.allocate_exact_size(Vec2::new(w + 12.0, 42.0), Sense::click());
        let n = self.friends.len();
        resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, self.friends_open, format!("Amis Steam, {n}")));
        let h = fade(ui.ctx(), resp.id.with("survol"), resp.hovered() || self.friends_open, 0.12);
        ui.painter().rect_filled(r, 21.0, mix(bg, Color32::from_rgb(0x2a, 0x2d, 0x33), h));
        let mut x = r.min.x + 6.0;
        for f in &shown {
            let c = egui::Rect::from_min_size(egui::pos2(x, r.center().y - size / 2.0), Vec2::splat(size));
            let tex = self.friend_avatar(now_t, f);
            let a = self.avatar_alpha(ui.ctx(), f);
            ui.painter().circle_filled(c.center(), size / 2.0 + 2.0, Color32::from_rgb(0x1f, 0x21, 0x26));
            round_image(ui, tex.as_ref(), c, &f.name, a);
            if f.online() {
                let d = c.right_bottom() - Vec2::splat(4.0);
                ui.painter().circle_filled(d, 5.0, FOND);
                ui.painter().circle_filled(d, 3.5, if f.game.is_empty() { EN_LIGNE } else { EN_JEU });
            }
            x += step;
        }
        if let Some(g) = more_g {
            let y = r.center().y - g.size().y / 2.0;
            ui.painter().galley(egui::pos2(x + size - step + 10.0, y), g, Color32::WHITE);
        }
        let tip = if self.friends_live {
            let online = self.friends.iter().filter(|f| f.online()).count();
            format!("{} amis, {online} en ligne", self.friends.len())
        } else {
            format!("{} amis Steam", self.friends.len())
        };
        if resp.on_hover_text(tip).clicked() {
            self.friends_open = !self.friends_open;
        }
        Some(r)
    }

    pub(crate) fn avatar_alpha(&mut self, ctx: &egui::Context, f: &Friend) -> f32 {
        match f.avatar_hash() {
            Some(h) => self.alpha(ctx, &format!("ava:{h}")),
            None => 1.0,
        }
    }

    pub(crate) fn friends_panel(&mut self, ctx: &egui::Context, anchor: egui::Rect, now_t: f64, t: f32) -> Option<egui::Rect> {
        let width = 300.0;
        let drop = if moves() { (1.0 - t) * -8.0 } else { 0.0 };
        let pos = egui::pos2((anchor.max.x - width).max(70.0), anchor.max.y + 8.0 + drop);
        let friends = self.friends.clone();
        let mut go_settings = false;
        let mut chat = None;
        let r = egui::Area::new(egui::Id::unique("panneau-amis")).order(egui::Order::Foreground).fixed_pos(pos).interactable(self.friends_open).show(ctx, |ui| {
            ui.multiply_opacity(t);
            egui::Frame::new().fill(SURFACE).corner_radius(16.0).stroke(egui::Stroke::new(1.0, Color32::from_white_alpha(22))).inner_margin(16.0).show(ui, |ui| {
                ui.set_width(width - 32.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Amis").font(FontId::new(18.0, gras())).color(Color32::WHITE));
                    ui.label(RichText::new(friends.len().to_string()).size(15.0).color(DOUX));
                    if self.friends_live {
                        let online = friends.iter().filter(|f| f.online()).count();
                        ui.label(RichText::new(format!("· {online} en ligne")).size(13.0).color(DOUX));
                    }
                });
                ui.add_space(6.0);
                let max_h = (ctx.content_rect().height() - pos.y - 150.0).clamp(120.0, 440.0);
                egui::ScrollArea::vertical().max_height(max_h).auto_shrink([false, true]).show(ui, |ui| {
                    for f in &friends {
                        let (row, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 46.0), Sense::click());
                        let label = format!("Écrire à {} dans Steam", f.name);
                        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Link, true, &label));
                        let h = fade(ui.ctx(), resp.id.with("survol"), resp.hovered(), 0.1);
                        if h > 0.0 {
                            ui.painter().rect_filled(row, 10.0, Color32::from_white_alpha((14.0 * h) as u8));
                        }
                        if resp.on_hover_text(&label).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                            chat = Some(f.id);
                        }
                        let a = egui::Rect::from_min_size(row.min + Vec2::new(4.0, 5.0), Vec2::splat(36.0));
                        let tex = self.friend_avatar(now_t, f);
                        let aa = self.avatar_alpha(ui.ctx(), f);
                        round_image(ui, tex.as_ref(), a, &f.name, aa);
                        let tx = a.max.x + 12.0;
                        let tw = row.max.x - tx - 4.0;
                        let p = ui.painter();
                        match f.status() {
                            Some(s) => {
                                p.galley(egui::pos2(tx, row.min.y + 5.0), one_line(p, &f.name, FontId::new(14.0, gras()), Color32::WHITE, tw), Color32::WHITE);
                                let col = if !f.game.is_empty() {
                                    EN_JEU
                                } else if f.online() {
                                    EN_LIGNE
                                } else {
                                    DOUX
                                };
                                p.galley(egui::pos2(tx, row.min.y + 25.0), one_line(p, &s, FontId::proportional(12.5), col, tw), col);
                            }
                            None => {
                                let g = one_line(p, &f.name, FontId::new(14.0, gras()), Color32::WHITE, tw);
                                p.galley(egui::pos2(tx, row.center().y - g.size().y / 2.0), g, Color32::WHITE);
                            }
                        }
                    }
                });
                ui.add_space(8.0);
                let note = match (&self.friends_err, self.friends_live) {
                    (Some(e), _) => RichText::new(e.as_str()).color(ROUGE),
                    (None, true) => RichText::new("Statut lu avec ta clé d'API Steam, mis à jour chaque minute.").color(DOUX),
                    (None, false) => RichText::new("Sans clé d'API, Steam ne dit pas qui est en ligne. Cette liste vient du cache de Steam sur ce PC : elle peut contenir des gens croisés en jeu.").color(DOUX),
                };
                ui.label(note.size(12.5));
                let lien = if self.api_key.is_empty() { "Ajouter une clé dans les réglages" } else { "Ouvrir les réglages" };
                if !self.friends_live && ui.link(RichText::new(lien).size(12.5)).clicked() {
                    go_settings = true;
                }
            });
        });
        if let Some(id) = chat {
            open_url(&format!("steam://friends/message/{id}"));
            self.friends_open = false;
        }
        if go_settings {
            self.st.page = PAGE_REGLAGES;
            self.friends_open = false;
            save_state(&self.st);
        }
        Some(r.response.rect)
    }
}
