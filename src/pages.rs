use crate::*;

pub(crate) const ONGLET_JEUX: usize = 1;
pub(crate) const ONGLET_AMIS: usize = 2;
const ONGLETS_REGLAGES: [&str; 5] = ["Apparence", "Jeux", "Amis", "Général", "Aide"];

impl App {
    pub(crate) fn profile(&mut self, ui: &mut egui::Ui, accent: Color32, now_t: f64) {
        let gray = DOUX;
        let total: u32 = self.games.iter().map(|g| g.playtime).sum();
        let installed = self.games.iter().filter(|g| g.installed).count();
        let disk: u64 = self.games.iter().map(|g| g.size).sum();
        let steam_n = self.games.iter().filter(|g| g.store == Store::Steam).count();
        let never = self.games.iter().filter(|g| g.store == Store::Steam && g.playtime == 0 && self.last(g) == 0).count();
        let mut top: Vec<usize> = (0..self.games.len()).filter(|&i| self.games[i].playtime > 0).collect();
        top.sort_by_key(|&i| std::cmp::Reverse(self.games[i].playtime));
        let played = top.len();
        let mut recent: Vec<usize> = (0..self.games.len()).filter(|&i| self.last(&self.games[i]) > 0).collect();
        recent.sort_by_key(|&i| std::cmp::Reverse(self.last(&self.games[i])));
        recent.truncate(6);
        let heavy = self.games.iter().max_by_key(|g| g.size).filter(|g| g.size > 0).map(|g| (g.name.clone(), g.size));
        let tiles = [
            (fmt_time(total), "de jeu".to_string()),
            (format!("{:.1}", total as f32 / 1440.0).replace('.', ","), "jours complets, nuits comprises".to_string()),
            (installed.to_string(), format!("jeux installés, {:.0} Go", disk as f64 / 1e9)),
            (never.to_string(), format!("jamais lancés sur {steam_n} jeux Steam")),
        ];

        ui.horizontal(|ui| {
            if let Some(a) = &self.avatar {
                ui.add(egui::Image::new(a).fit_to_exact_size(Vec2::splat(64.0)).corner_radius(32.0));
                ui.add_space(6.0);
            }
            ui.vertical(|ui| {
                ui.add_space(6.0);
                ui.label(RichText::new(if self.persona.is_empty() { "Mon profil" } else { &self.persona }).font(FontId::new(28.0, titre())).color(Color32::WHITE));
                ui.label(RichText::new(format!("{} jeux dans Vrac, {played} déjà lancés", self.games.len())).color(gray));
            });
        });
        ui.add_space(18.0);
        let gap = 12.0;
        let avail = ui.available_width();
        let per_row = if avail >= 4.0 * 220.0 + 3.0 * gap { 4.0 } else { 2.0 };
        let tile_w = ((avail - (per_row - 1.0) * gap) / per_row).floor();
        for row in tiles.chunks(per_row as usize) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for (big, small) in row {
                    let (r, _) = ui.allocate_exact_size(Vec2::new(tile_w, 96.0), Sense::hover());
                    let p = ui.painter();
                    p.rect_filled(r, 16.0, SURFACE);
                    p.text(r.min + Vec2::new(18.0, 14.0), egui::Align2::LEFT_TOP, big, FontId::new(30.0, titre()), Color32::WHITE);
                    p.galley(r.min + Vec2::new(18.0, 62.0), one_line(p, small, FontId::proportional(13.0), gray, tile_w - 30.0), gray);
                }
            });
            ui.add_space(gap - 4.0);
        }
        ui.add_space(20.0);

        let side = ui.available_width() >= 760.0;
        let left_w = if side { (ui.available_width() * 0.58).floor() } else { ui.available_width() };
        let tubes = |ui: &mut egui::Ui, this: &mut App| {
            ui.set_width(left_w);
            section_title(ui, "Les plus joués", None);
            ui.add_space(10.0);
            let Some(&first) = top.first() else {
                ui.label(RichText::new("Aucun temps de jeu enregistré sur ce PC.").color(gray));
                return;
            };
            let max = this.games[first].playtime.max(1);
            let n = top.len().min(if left_w > 560.0 { 8 } else { 6 });
            let col_w = (left_w / n as f32).min(92.0);
            let tube_h = 190.0;
            let (area, _) = ui.allocate_exact_size(Vec2::new(left_w, tube_h + 30.0 + 70.0), Sense::hover());
            for (k, &i) in top.iter().take(n).enumerate() {
                let cx = area.min.x + col_w * (k as f32 + 0.5);
                let track = egui::Rect::from_min_size(egui::pos2(cx - 15.0, area.min.y + 26.0), Vec2::new(30.0, tube_h));
                let g = &this.games[i];
                let v = g.playtime;
                let fill_h = (tube_h * v as f32 / max as f32).max(30.0);
                let fill = egui::Rect::from_min_max(egui::pos2(track.min.x, track.max.y - fill_h), track.max);
                let p = ui.painter();
                p.rect_filled(track, 15.0, Color32::from_white_alpha(10));
                p.rect_filled(fill, 15.0, if k == 0 { accent } else { accent.gamma_multiply(0.75) });
                p.text(egui::pos2(cx, fill.min.y - 6.0), egui::Align2::CENTER_BOTTOM, fmt_time(v), FontId::new(13.0, gras()), Color32::WHITE);
                let name = g.name.clone();
                let thumb = egui::Rect::from_center_size(egui::pos2(cx, track.max.y + 14.0 + 30.0), Vec2::new(40.0, 60.0));
                let tex = this.cover(now_t, i);
                match tex {
                    Some(t) => egui::Image::new(&t).corner_radius(6.0).paint_at(ui, thumb),
                    None => {
                        ui.painter().rect_filled(thumb, 6.0, Color32::from_rgb(0x2a, 0x2d, 0x33));
                    }
                }
                let col = egui::Rect::from_min_max(egui::pos2(cx - col_w / 2.0, area.min.y), egui::pos2(cx + col_w / 2.0, thumb.max.y));
                ui.interact(col, egui::Id::unique(("tube", i)), Sense::hover()).on_hover_text(format!("{name} : {}", fmt_time(v)));
            }
            ui.add_space(6.0);
            ui.label(RichText::new(format!("{} pèse {} % de tout ton temps de jeu.", this.games[first].name, this.games[first].playtime as u64 * 100 / total.max(1) as u64)).color(gray));
        };
        let recents = |ui: &mut egui::Ui, this: &mut App| {
            section_title(ui, "Derniers lancés", None);
            ui.add_space(10.0);
            if recent.is_empty() {
                ui.label(RichText::new("Aucun jeu lancé récemment.").color(gray));
            }
            for &i in &recent {
                let (row, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 58.0), Sense::hover());
                let thumb = egui::Rect::from_min_size(row.min + Vec2::new(0.0, 4.0), Vec2::new(34.0, 50.0));
                match this.cover(now_t, i) {
                    Some(t) => egui::Image::new(&t).corner_radius(6.0).paint_at(ui, thumb),
                    None => {
                        ui.painter().rect_filled(thumb, 6.0, Color32::from_rgb(0x2a, 0x2d, 0x33));
                    }
                }
                let g = &this.games[i];
                let p = ui.painter();
                let right = if g.playtime > 0 { fmt_time(g.playtime) } else { String::new() };
                let rg = p.layout_no_wrap(right, FontId::proportional(13.0), gray);
                let tw = row.max.x - thumb.max.x - 24.0 - rg.size().x;
                p.galley(egui::pos2(thumb.max.x + 14.0, row.min.y + 11.0), one_line(p, &g.name, FontId::new(14.5, gras()), Color32::WHITE, tw), Color32::WHITE);
                p.galley(egui::pos2(thumb.max.x + 14.0, row.min.y + 31.0), one_line(p, &cap(&fmt_ago(this.last(g))), FontId::proportional(13.0), gray, tw), gray);
                p.galley(egui::pos2(row.max.x - rg.size().x, row.center().y - rg.size().y / 2.0), rg, gray);
            }
        };
        if side {
            ui.horizontal_top(|ui| {
                ui.vertical(|ui| tubes(ui, self));
                ui.add_space(32.0);
                ui.vertical(|ui| recents(ui, self));
            });
        } else {
            tubes(ui, self);
            ui.add_space(24.0);
            recents(ui, self);
        }
        ui.add_space(24.0);
        section_title(ui, "En vrac", None);
        ui.add_space(4.0);
        if let Some((name, size)) = &heavy {
            ui.label(format!("Le plus lourd sur le disque : {name}, {:.0} Go.", *size as f64 / 1e9));
        }
        if never > 0 {
            ui.label(format!("{never} jeux Steam n'ont jamais été lancés sur ce PC."));
        }
        ui.label(RichText::new("Steam donne le temps de jeu de ses jeux. Pour les autres, Vrac compte les parties lancées depuis Vrac.").color(gray));
        ui.add_space(24.0);
    }

    pub(crate) fn settings(&mut self, ui: &mut egui::Ui, accent: Color32, rescan: &mut bool, dirty: &mut bool) {
        let gray = DOUX;
        ui.set_max_width(ui.available_width().min(820.0));
        let title = |ui: &mut egui::Ui, t: &str| {
            ui.add_space(20.0);
            section_title(ui, t, None);
            ui.add_space(6.0);
        };
        let items: Vec<(&str, Option<usize>)> = ONGLETS_REGLAGES.iter().map(|t| (*t, None)).collect();
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            if let Some(k) = pill_row(ui, egui::Id::unique("onglets-reglages"), &items, Some(self.reglages), SURFACE, egui::Role::Tab) {
                self.reglages = k;
                self.remonte = true;
            }
        });
        if self.reglages == 0 {
            title(ui, "Disposition");
            *dirty |= self.choix_disposition(ui, accent);
            ui.add_space(2.0);
            ui.label(RichText::new(DISPOSITIONS[self.st.disposition].1).color(DOUX));

            title(ui, "Apparence");
            ui.horizontal(|ui| {
                ui.label("Couleur :");
                ui.spacing_mut().item_spacing.x = 2.0;
                for (i, (c, nom)) in ACCENTS.into_iter().enumerate() {
                    let (r, resp) = ui.allocate_exact_size(Vec2::splat(28.0), Sense::click());
                    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::RadioButton, true, self.st.couleur.is_none() && i == self.st.accent, nom));
                    ui.painter().circle_filled(r.center(), 10.0, c);
                    if self.st.couleur.is_none() && i == self.st.accent {
                        ui.painter().circle_stroke(r.center(), 13.0, egui::Stroke::new(2.0, Color32::WHITE));
                    }
                    if resp.on_hover_text(nom).clicked() {
                        self.st.accent = i;
                        self.st.couleur = None;
                        apply_theme(ui.ctx(), lisible(c));
                        *dirty = true;
                    }
                }
                ui.add_space(8.0);
                let c = couleur_choisie(&self.st).to_array();
                let mut c3 = [c[0], c[1], c[2]];
                let resp = egui::color_picker::color_edit_button_srgb(ui, &mut c3);
                if self.st.couleur.is_some() {
                    ui.painter().rect_stroke(resp.rect.expand(3.0), 4.0, egui::Stroke::new(2.0, Color32::WHITE), egui::StrokeKind::Outside);
                }
                if resp.on_hover_text("Autre couleur, au choix").changed() {
                    self.st.couleur = Some(c3);
                    apply_theme(ui.ctx(), accent_of(&self.st));
                    *dirty = true;
                }
            });
            ui.horizontal(|ui| {
                ui.label("Taille des pochettes :");
                *dirty |= ui.add(egui::Slider::new(&mut self.st.card_w, 120.0..=260.0).show_value(false)).changed();
            });
            ui.horizontal(|ui| {
                ui.label("Effets visuels :");
                let mut on = self.st.effects;
                ui.radio_value(&mut on, true, "Activés");
                ui.radio_value(&mut on, false, "Désactivés");
                if on != self.st.effects {
                    self.st.effects = on;
                    self.apply_effects();
                    *dirty = true;
                }
            });
            let noms = ["douces", "réduites", "aucune"];
            ui.add_enabled_ui(self.st.effects, |ui| {
                ui.horizontal(|ui| {
                    ui.label("Transparence :");
                    ui.label(RichText::new("opaque").size(12.5).color(gray));
                    if ui.add(egui::Slider::new(&mut self.st.transparence, 0.0..=1.0).show_value(false)).changed() {
                        self.apply_alpha();
                        *dirty = true;
                    }
                    ui.label(RichText::new("transparent").size(12.5).color(gray));
                });
                ui.horizontal_wrapped(|ui| {
                    ui.label("Animations :");
                    let comme = format!("Comme {} ({})", plat::OS, noms[self.sys_motion as usize]);
                    let mut choix = [(None, comme.as_str()), (Some(0), "Douces"), (Some(1), "Réduites"), (Some(2), "Aucune")];
                    for (v, l) in choix.iter_mut() {
                        if ui.radio_value(&mut self.st.motion, *v, *l).changed() {
                            *dirty = true;
                        }
                    }
                });
            });
            MOUVEMENT.store(niveau(&self.st, self.sys_motion), Relaxed);
            let fond_txt = if !self.st.effects {
                "Désactivés : fond opaque et rien n'est animé.".to_string()
            } else if self.flou {
                "Le fond de la fenêtre est transparent et flouté (Acrylique).".to_string()
            } else {
                format!("Le fond de la fenêtre est transparent{} : le curseur règle à quel point.", if cfg!(windows) { " (le flou demande Windows 11)" } else { "" })
            };
            ui.label(RichText::new(format!("{fond_txt} Douces : glissements et fondus de 0,1 à 0,26 s. Réduites : fondus seulement, rien ne bouge. Aucune : tout change d'un coup. Au clavier, seule la flèche de F5 est animée. « Comme {} » suit {}.", plat::OS, plat::REGLAGE_ANIMATIONS)).size(12.5).color(gray));

            if self.st.couleur.is_some() && lisible(couleur_choisie(&self.st)) != couleur_choisie(&self.st) {
                ui.label(RichText::new("Cette couleur est trop sombre pour le fond : Vrac l'éclaircit un peu pour qu'elle reste visible.").size(12.5).color(gray));
            }
        }
        if self.reglages == ONGLET_JEUX {
            title(ui, "Plateformes");
            ui.label(RichText::new("L'ordre des onglets et des blocs de « Tout ». Une plateforme décochée disparaît de Vrac, ses jeux restent sur le PC.").color(gray));
            ui.add_space(4.0);
            let mut nb = [0usize; NB_ONGLETS];
            self.games.iter().for_each(|g| nb[g.group()] += 1);
            // Les plateformes sans jeu ne sont pas montrées, mais gardent leur place.
            let visibles: Vec<usize> = (0..self.st.plateformes.len()).filter(|&i| nb[self.st.plateformes[i]] > 0).collect();
            let mut echange = None;
            for (k, &i) in visibles.iter().enumerate() {
                let n = self.st.plateformes[i];
                ui.horizontal(|ui| {
                    for (haut, voisin) in [(true, k.checked_sub(1)), (false, Some(k + 1))] {
                        let voisin = voisin.and_then(|v| visibles.get(v).copied());
                        let (r, resp) = ui.allocate_exact_size(Vec2::splat(28.0), if voisin.is_some() { Sense::click() } else { Sense::hover() });
                        let label = format!("{} : {}", nom_plateforme(n), if haut { "monter" } else { "descendre" });
                        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, voisin.is_some(), &label));
                        if voisin.is_some() && resp.hovered() {
                            ui.painter().rect_filled(r, 8.0, Color32::from_white_alpha(20));
                        }
                        let col = if voisin.is_some() { Color32::WHITE } else { Color32::from_white_alpha(40) };
                        let s = if haut { -1.0 } else { 1.0 };
                        let c = r.center();
                        ui.painter().line(vec![c + Vec2::new(-5.0, -2.5 * s), c + Vec2::new(0.0, 2.5 * s), c + Vec2::new(5.0, -2.5 * s)], egui::Stroke::new(2.0, col));
                        if resp.clicked() {
                            echange = voisin.map(|v| (i, v));
                        }
                    }
                    let mut on = !self.st.plateformes_cachees.contains(&n);
                    if ui.checkbox(&mut on, format!("{} ({})", nom_plateforme(n), nb[n])).changed() {
                        if on {
                            self.st.plateformes_cachees.remove(&n);
                        } else {
                            self.st.plateformes_cachees.insert(n);
                        }
                        *dirty = true;
                    }
                });
            }
            if let Some((a, b)) = echange {
                self.st.plateformes.swap(a, b);
                *dirty = true;
            }

            if !self.st.collections.is_empty() {
                title(ui, "Collections");
                *dirty |= self.regle_collections(ui);
            }

            title(ui, "Jeux");
            ui.horizontal(|ui| {
                ui.label(format!("Jeux masqués : {}", self.st.hidden.len()));
                if !self.st.hidden.is_empty() && ui.button("Tout réafficher").clicked() {
                    self.st.hidden.clear();
                    *dirty = true;
                }
            });
            ui.horizontal(|ui| {
                if ui.button("Ajouter un jeu…").on_hover_text(format!("{} : pour les jeux hors Steam et Epic", plat::PROGRAMME)).clicked() {
                    pick_file(Pick::AddGame, self.pick_tx.clone(), ui.ctx().clone());
                }
                ui.label(RichText::new(plat::TROUVES_SEULS).color(gray));
            });
            let mut remove = None;
            for (i, (name, path)) in self.st.custom.iter().enumerate() {
                ui.horizontal(|ui| {
                    if ui.button("Retirer").clicked() {
                        remove = Some(i);
                    }
                    ui.label(name).on_hover_text(path);
                });
            }
            if let Some(i) = remove {
                self.st.custom.remove(i);
                *dirty = true;
                *rescan = true;
            }
        }
        if self.reglages == ONGLET_AMIS {
            title(ui, "Amis Steam");
            ui.label(RichText::new("Les amis et leurs avatars viennent des fichiers de Steam sur ce PC. Sans clé, leur statut est lu sur leur page publique Steam : rien pour un profil privé. Une clé d'API Web Steam (facultative) donne la vraie liste d'amis et un statut plus fréquent.").color(gray));
            ui.add_space(4.0);
            if ui.checkbox(&mut self.st.amis_statut, "Montrer qui est en ligne, même sans clé").changed() {
                *dirty = true;
                let ctx = ui.ctx().clone();
                self.restart_friends(&ctx);
            }
            *dirty |= ui.checkbox(&mut self.st.amis_annonce, "Prévenir dans Vrac quand un ami lance un jeu").changed();
            if cfg!(windows) {
                *dirty |= ui.add_enabled(self.st.amis_annonce, egui::Checkbox::new(&mut self.st.amis_windows, "Et par une notification de Windows quand Vrac est réduit")).changed();
                #[cfg(windows)]
                if self.st.amis_annonce && self.st.amis_windows && notif::coupees() {
                    ui.label(RichText::new("Les notifications sont coupées dans Windows : Paramètres > Système > Notifications.").color(ECHEC));
                }
            }
            ui.add_space(4.0);
            let mut apply = false;
            ui.horizontal(|ui| {
                let r = ui.add(egui::TextEdit::singleline(&mut self.key_edit).password(true).hint_text("Clé d'API Steam (32 caractères)").desired_width(300.0));
                apply |= r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                if ui.button("Enregistrer").clicked() {
                    apply = true;
                }
                if !self.api_key.is_empty() && ui.button("Effacer la clé").clicked() {
                    self.key_edit.clear();
                    apply = true;
                }
            });
            if apply && self.key_edit.trim() != self.api_key {
                let k = self.key_edit.trim().to_string();
                self.key_rx = None;
                self.key_stored = plat::key_save(&k);
                self.st.api_key = if self.key_stored { String::new() } else { k.clone() };
                self.api_key = k;
                self.key_edit = self.api_key.clone();
                *dirty = true;
                let ctx = ui.ctx().clone();
                self.restart_friends(&ctx);
            }
            if ui.link(RichText::new("Créer une clé sur steamcommunity.com/dev/apikey").size(13.0)).clicked() {
                open_url("https://steamcommunity.com/dev/apikey");
            }
            let ou = if self.key_rx.is_some() {
                format!("Recherche d'une clé dans {}…", plat::TROUSSEAU)
            } else if self.api_key.is_empty() {
                format!("Une clé enregistrée ici est gardée dans {}, pas dans un fichier.", plat::TROUSSEAU)
            } else if self.key_stored {
                format!("La clé est gardée dans {}, pas dans un fichier.", plat::TROUSSEAU)
            } else {
                format!("{} n'est pas disponible : la clé est gardée en clair dans state.json, sur ce PC seulement.", cap(plat::TROUSSEAU))
            };
            ui.label(RichText::new(format!("{ou} Elle n'est envoyée qu'à api.steampowered.com, une fois par minute.")).size(12.5).color(gray));
            let status = match (&self.friends_err, self.friends_live, self.api_key.is_empty()) {
                (Some(e), _, _) => (false, e.clone()),
                (None, true, _) => (true, format!("{} amis, statut à jour", self.friends.len())),
                (None, false, true) if self.st.amis_statut => (true, format!("{} amis lus dans Steam, statut en cours de lecture", self.friends.len())),
                (None, false, true) => (true, format!("{} amis lus dans Steam, sans statut", self.friends.len())),
                (None, false, false) => (true, "Vérification de la clé…".to_string()),
            };
            ui.label(RichText::new(format!("{}  {}", if status.0 { "OK " } else { "Non" }, status.1)).color(if status.0 { Color32::from_rgb(0x4a, 0xde, 0x80) } else { ECHEC }));
        }
        if self.reglages == 3 {
            title(ui, "Au lancement d'un jeu");
            ui.horizontal(|ui| {
                for (i, l) in ["Rester ouvert", "Se réduire", "Se fermer"].into_iter().enumerate() {
                    *dirty |= ui.radio_value(&mut self.st.on_launch, i, l).changed();
                }
            });

            *dirty |= ui.checkbox(&mut self.st.compter, "Compter le temps de jeu hors Steam").on_hover_text("Pendant la partie, une copie de Vrac sans fenêtre regarde toutes les 10 s si le jeu tourne encore. Elle s'arrête avec lui.").changed();
            if cfg!(windows) {
                *dirty |= ui.checkbox(&mut self.st.grand_au_demarrage, "Ouvrir Vrac en plein écran si une manette est branchée").changed();
            }

            title(ui, "Mises à jour");
            *dirty |= ui.checkbox(&mut self.st.maj_annonce, "Prévenir quand un jeu a été mis à jour ou attend une mise à jour").changed();
            *dirty |= ui.checkbox(&mut self.st.nouvelle_version, "Chercher une nouvelle version de Vrac au démarrage").changed();
            if POSSIBLE {
                *dirty |= ui.add_enabled(self.st.nouvelle_version, egui::Checkbox::new(&mut self.st.maj_auto, "L'installer toute seule, pour le prochain lancement")).changed();
            }
            if let Some(v) = self.version.clone().filter(|_| self.maj.is_none()) {
                if ui.button(format!("Passer à la {v}")).clicked() {
                    let ctx = ui.ctx().clone();
                    self.messages.retain(|m| m.duree.is_finite());
                    self.mets_a_jour(&ctx, v, false);
                }
            }

            ui.add_space(4.0);
            if ui.button("Historique des mises à jour de Vrac…").clicked() {
                self.journal = Some(Journal::Tout);
            }
        }
        if self.reglages == 4 {
            title(ui, "Diagnostic");
            for (ok, t) in &self.diag {
                ui.label(RichText::new(format!("{}  {t}", if *ok { "OK " } else { "Non" })).color(if *ok { Color32::from_rgb(0x4a, 0xde, 0x80) } else { ECHEC }));
            }
            ui.label(RichText::new("Epic : avec le lanceur de décembre 2026, la liste « à installer » est celle du compte connecté. Avec l'ancien, elle peut contenir des jeux que tu n'as pas.").color(gray));
            ui.add_space(10.0);
            ui.label(RichText::new("Clavier : flèches pour choisir, Entrée pour lancer (dans la Bibliothèque, gauche et droite changent de plateforme), tape du texte pour chercher, Échap pour effacer, F5 pour rescanner.").color(gray));
            if cfg!(windows) {
                ui.label(RichText::new("Manette Xbox : croix ou stick pour choisir, A lancer, B effacer, X favori, Y au hasard, LB et RB changer de plateforme, Menu pour le plein écran manette (F11 au clavier).").color(gray));
            }
            ui.label(RichText::new(format!("Vrac v{} ({})", env!("CARGO_PKG_VERSION"), plat::OS)).color(gray));
        }
        ui.add_space(24.0);
    }
}
