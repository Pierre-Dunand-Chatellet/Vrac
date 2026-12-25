//! Les messages de Vrac : des cartes aux couleurs du jeu, en haut à droite, qui s'empilent et se ferment.
use crate::*;

/// Ce qui se passe quand on appuie sur le bouton d'une carte.
#[derive(Clone)]
pub(crate) enum Geste {
    /// Une action sur le jeu qui a cet identifiant.
    Jeu(String, Act),
    /// Installer cette version de Vrac.
    Installer(String),
    Relancer,
    /// La page des versions sur GitHub.
    Page,
    /// Ne plus parler de cette version de Vrac.
    PlusTard(String),
}

#[derive(Clone)]
pub(crate) enum Image {
    Jeu(String),
    Ami(Box<Friend>),
    Signe(Dessin, Color32),
}

#[derive(Clone)]
pub(crate) struct Message {
    pub(crate) image: Image,
    /// Le jeu qui donne ses couleurs à la carte.
    pub(crate) decor: Option<String>,
    pub(crate) titre: String,
    pub(crate) texte: String,
    pub(crate) boutons: Vec<(&'static str, Geste)>,
    /// Secondes à l'écran ; sans limite, la carte attend une réponse.
    pub(crate) duree: f64,
    /// Réponse à un geste : la suivante la remplace, elles ne s'empilent pas.
    pub(crate) reponse: bool,
    /// Suit le téléchargement de la mise à jour de Vrac.
    pub(crate) progres: bool,
    pub(crate) debut: f64,
    pub(crate) fin: f64,
    pub(crate) id: u64,
}

impl Message {
    pub(crate) fn new(image: Image, titre: impl Into<String>, texte: impl Into<String>) -> Self {
        let decor = if let Image::Jeu(id) = &image { Some(id.clone()) } else { None };
        Message { image, decor, titre: titre.into(), texte: texte.into(), boutons: vec![], duree: 8.0, reponse: false, progres: false, debut: -1.0, fin: f64::INFINITY, id: 0 }
    }
    pub(crate) fn bouton(mut self, nom: &'static str, geste: Geste) -> Self {
        self.boutons.push((nom, geste));
        self
    }
}

const VISIBLES: usize = 3;
const SORTIE: f64 = 0.18;

/// Range un nouveau message : une réponse remplace la précédente et passe devant, le reste attend son tour.
pub(crate) fn range_message(pile: &mut Vec<Message>, m: Message) {
    if m.reponse {
        pile.retain(|x| !x.reponse);
        pile.insert(0, m);
    } else {
        pile.push(m);
    }
}

/// Quand la carte s'en va : la croix passe avant tout ; sinon elle reste tant que la souris est dessus.
pub(crate) fn fin_message(fin: f64, time: f64, fermee: bool, dessus: bool) -> f64 {
    if fermee {
        fin.min(time + SORTIE)
    } else if dessus && fin - time > SORTIE {
        fin.max(time + 2.0)
    } else {
        fin
    }
}

pub(crate) fn signe_alerte(p: &egui::Painter, c: egui::Pos2, col: Color32) {
    p.rect_filled(egui::Rect::from_center_size(c + Vec2::new(0.0, -4.0), Vec2::new(4.0, 15.0)), 2.0, col);
    p.circle_filled(c + Vec2::new(0.0, 9.0), 2.6, col);
}

pub(crate) fn signe_fait(p: &egui::Painter, c: egui::Pos2, col: Color32) {
    p.line(vec![c + Vec2::new(-8.0, 0.0), c + Vec2::new(-2.5, 6.0), c + Vec2::new(8.0, -6.0)], egui::Stroke::new(3.0, col));
}

impl App {
    pub(crate) fn annonce(&mut self, mut m: Message) {
        self.numero += 1;
        m.id = self.numero;
        range_message(&mut self.messages, m);
    }

    /// Une réponse courte à un geste, avec la pochette du jeu concerné.
    pub(crate) fn dit(&mut self, g: Option<&Game>, titre: impl Into<String>, texte: impl Into<String>) {
        let image = g.map_or(Image::Signe(signe_fait, EN_JEU), |g| Image::Jeu(g.id.clone()));
        self.annonce(Message { duree: 4.0, reponse: true, ..Message::new(image, titre, texte) });
    }

    pub(crate) fn rate(&mut self, titre: impl Into<String>, texte: impl Into<String>) {
        self.annonce(Message { duree: 7.0, reponse: true, ..Message::new(Image::Signe(signe_alerte, rgb(0xdc2626)), titre, texte) });
    }

    pub(crate) fn annonce_ami(&mut self, nom: String, jeu: String) {
        let ici = self.games.iter().find(|g| plie(&g.name) == plie(&jeu)).map(|g| (g.id.clone(), g.installed));
        let ami = self.friends.iter().find(|f| f.name == nom).cloned().unwrap_or(Friend { id: 0, name: nom.clone(), avatar: String::new(), state: Some(1), game: jeu.clone(), appid: String::new() });
        let mut m = Message::new(Image::Ami(Box::new(ami)), &nom, lf!("Vient de lancer {jeu}", "Just started {jeu}"));
        if let Some((id, installe)) = ici {
            m.decor = Some(id.clone());
            if installe {
                m = m.bouton(ln("Jouer", "Play"), Geste::Jeu(id, Act::Play));
            }
        }
        self.annonce(m);
    }

    /// `noms` : les jeux mis à jour, ou ceux qui attendent leur mise à jour.
    pub(crate) fn annonce_jeux(&mut self, noms: &[String], faite: bool) {
        let Some(g) = noms.first().and_then(|n| self.games.iter().find(|g| g.name == *n)).cloned() else { return };
        let (titre, texte) = match (noms.len(), faite) {
            (1, true) => (g.name.clone(), ln("Vient d'être mis à jour", "Just got updated").to_string()),
            (1, false) => (g.name.clone(), ln("Une mise à jour attend d'être installée", "An update is waiting to be installed").to_string()),
            (n, true) => (lf!("{n} jeux mis à jour", "{n} games updated"), nouveautes::enumere(noms)),
            (n, false) => (lf!("{n} mises à jour en attente", "{n} updates pending"), nouveautes::enumere(noms)),
        };
        let mut m = Message::new(Image::Jeu(g.id.clone()), titre, texte);
        if noms.len() == 1 && faite {
            m = m.bouton(ln("Jouer", "Play"), Geste::Jeu(g.id, Act::Play));
        }
        self.annonce(m);
    }

    pub(crate) fn annonce_version(&mut self, v: String) {
        let m = Message::new(Image::Signe(draw_download_plein, Color32::WHITE), lf!("Vrac {v} est disponible", "Vrac {v} is available"), lf!("Tu as la {}. {}", "You have {}. {}", env!("CARGO_PKG_VERSION"), if possible() { ln("Vrac se relance tout seul.", "Vrac restarts by itself.") } else { ln("Tes réglages sont gardés.", "Your settings are kept.") }));
        self.annonce(Message { duree: f64::INFINITY, ..m }.bouton(if possible() { ln("Mettre à jour", "Update") } else { ln("Télécharger", "Download") }, Geste::Installer(v.clone())).bouton(ln("Plus tard", "Later"), Geste::PlusTard(v)));
    }

    /// `ancre` : le coin haut droit de la pile. `s` : l'échelle, plus grande sur une télé.
    pub(crate) fn dessine_messages(&mut self, ctx: &egui::Context, ancre: egui::Pos2, s: f32, time: f64) {
        // Sur la télé, à la manette, on ne propose rien à cliquer : la carte reviendra dans la fenêtre.
        let grand = self.grand;
        self.messages.retain(|m| time < m.fin);
        let large = (400.0 * s).min(ctx.content_rect().width() - 24.0);
        let mut y = ancre.y;
        let mut geste = None;
        let pile: Vec<Message> = self.messages.iter().filter(|m| !grand || m.duree.is_finite()).take(VISIBLES).cloned().collect();
        for mut m in pile {
            let Some(k) = self.messages.iter().position(|x| x.id == m.id) else { continue };
            if grand {
                m.boutons.clear();
            }
            if m.progres {
                let r = self.maj.as_ref().map_or(1.0, |m| m.recu);
                m.texte = if r < 1.0 { lf!("Téléchargement… {} %", "Downloading… {}%", (r * 100.0) as u32) } else { ln("Vérification, puis Vrac se relance.", "Checking, then Vrac restarts.").into() };
            }
            if m.debut < 0.0 {
                (self.messages[k].debut, self.messages[k].fin) = (time, time + m.duree);
            }
            let (debut, fin) = (self.messages[k].debut, self.messages[k].fin);
            // Une carte sans bouton à droite laisse plus de place au texte.
            let deux = m.boutons.len() > 1;
            let h = (if deux { 136.0 } else { 92.0 }) * s;
            let id = egui::Id::unique(("message", m.id));
            let entree = since(ctx, debut, 0.22);
            let reste = fin - time;
            let sortie = if MOUVEMENT.load(Relaxed) == 2 || reste > SORTIE { 1.0 } else { egui::emath::easing::cubic_out((reste / SORTIE).clamp(0.0, 1.0) as f32) };
            let haut = tween(ctx, id.with("y"), y as usize, y, 0.2, true);
            let glisse = if moves() { (1.0 - entree) * 36.0 } else { 0.0 };
            let r = egui::Rect::from_min_size(egui::pos2(ancre.x - large + glisse, haut), Vec2::new(large, h));
            let zone = egui::Area::new(id).order(egui::Order::Foreground).fixed_pos(r.min).constrain(false).show(ctx, |ui| {
                ui.multiply_opacity(entree.min(sortie));
                let (r, resp) = ui.allocate_exact_size(r.size(), Sense::click());
                resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, format!("{}. {}", m.titre, m.texte)));
                self.carte_message(ui, r, &m, s, deux, time, &mut geste)
            });
            let dessus = ctx.input(|i| i.pointer.hover_pos()).is_some_and(|q| zone.response.rect.contains(q));
            self.messages[k].fin = fin_message(fin, time, zone.inner, dessus);
            if zone.inner {
                ctx.request_repaint();
            } else if fin.is_finite() {
                ctx.request_repaint_after(std::time::Duration::from_secs_f64((reste - SORTIE).max(0.0)));
            }
            y += h + 10.0 * s;
        }
        if let Some((id, g)) = geste {
            if let Some(m) = self.messages.iter_mut().find(|m| m.id == id) {
                m.fin = time + SORTIE;
            }
            match g {
                Geste::Jeu(id, a) => {
                    if let Some(i) = self.games.iter().position(|g| g.id == id) {
                        self.act(ctx, i, a);
                    }
                }
                Geste::Installer(v) => self.mets_a_jour(ctx, v, false),
                Geste::Relancer => self.relance(ctx),
                Geste::Page => open_url(DERNIERE),
                Geste::PlusTard(v) => {
                    self.st.version_ignoree = v;
                    self.version = None;
                    save_state(&self.st);
                }
            }
        }
    }

    /// Dessine une carte. Vrai si on la ferme.
    #[allow(clippy::too_many_arguments)]
    fn carte_message(&mut self, ui: &mut egui::Ui, r: egui::Rect, m: &Message, s: f32, deux: bool, time: f64, geste: &mut Option<(u64, Geste)>) -> bool {
        let ctx = ui.ctx().clone();
        let p = ui.painter().with_clip_rect(egui::Rect::EVERYTHING);
        let coin = 16.0 * s;
        p.add(egui::epaint::Shadow { offset: [0, 8], blur: 28, spread: 0, color: Color32::from_black_alpha(170) }.as_shape(r, coin));
        // Le fond : l'image du jeu, floue et sombre, ou une couleur unie.
        let jeu = m.decor.as_ref().and_then(|id| self.games.iter().find(|g| g.id == *id)).cloned();
        let uni = match (&m.image, &jeu) {
            (_, Some(g)) => mix(SURFACE, placeholder(&g.name), 0.6),
            (Image::Signe(_, c), _) => mix(SURFACE, *c, 0.16),
            _ => Color32::from_rgb(0x2a, 0x2d, 0x33),
        };
        p.rect_filled(r, coin, uni);
        if let Some(g) = &jeu {
            let cle = format!("flou:{}", g.id);
            let tex = self.image(time, cle.clone(), Kind::Hero, || (vec![], g.hero.iter().cloned().chain(Self::cover_srcs(g)).collect()));
            let a = self.alpha(&ctx, &cle);
            if let Some(t) = tex {
                let c = Color32::from_gray(105).gamma_multiply(a);
                carte(&p, r.size(), coin, &|q| r.min + q, Some((t.id(), cover_uv(t.resolution_vec2(), r))), c, c);
            }
        }
        p.rect_stroke(r, coin, egui::Stroke::new(1.0, Color32::from_white_alpha(46)), egui::StrokeKind::Inside);

        let marge = 12.0 * s;
        let bande = egui::Rect::from_min_size(r.min, Vec2::new(r.width(), 92.0 * s));
        let c0 = bande.min + Vec2::new(marge, marge);
        let cote = 68.0 * s;
        let x = match &m.image {
            Image::Jeu(_) => {
                let v = egui::Rect::from_min_size(c0, Vec2::new(cote * 0.72, cote));
                let tex = jeu.as_ref().and_then(|g| self.image(time, g.id.clone(), Kind::Cover, || (Self::cover_srcs(g), vec![])));
                if let Some(t) = tex {
                    egui::Image::new(&t).uv(cover_uv(t.resolution_vec2(), v)).corner_radius(8.0 * s).paint_at(ui, v);
                } else if let Some(g) = &jeu {
                    p.rect_filled(v, 8.0 * s, placeholder(&g.name));
                    p.text(v.center(), egui::Align2::CENTER_CENTER, g.name.chars().next().unwrap_or('?').to_uppercase(), FontId::new(24.0 * s, gras()), Color32::WHITE);
                }
                v.max.x
            }
            Image::Ami(f) => {
                let c = egui::Rect::from_min_size(c0, Vec2::splat(cote)).shrink(5.0 * s);
                p.circle_filled(c.center(), c.width() / 2.0 + 3.0 * s, EN_JEU);
                let tex = self.friend_avatar(time, f);
                round_image(ui, tex.as_ref(), c, &f.name, 1.0);
                c.max.x + 5.0 * s
            }
            Image::Signe(d, c) => {
                let v = egui::Rect::from_min_size(c0, Vec2::splat(cote)).shrink(8.0 * s);
                p.circle_filled(v.center(), v.width() / 2.0, *c);
                d(&p, v.center(), if clair(*c) { FOND } else { Color32::WHITE });
                v.max.x + 4.0 * s
            }
        } + 14.0 * s;

        let mut ferme = false;
        // Une mise à jour en cours va jusqu'au bout : pas de croix.
        if !m.progres {
            let croix = egui::Rect::from_min_size(egui::pos2(r.max.x - 34.0 * s, r.min.y + 4.0 * s), Vec2::splat(30.0 * s));
            let cr = ui.interact(croix, ui.scope_id().with(("croix", m.id)), Sense::click());
            cr.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, ln("Fermer le message", "Close message")));
            let ch = fade(&ctx, cr.id.with("survol"), cr.hovered(), 0.12);
            if ch > 0.0 {
                p.circle_filled(croix.center(), 12.0 * s, Color32::from_white_alpha((40.0 * ch) as u8));
            }
            let (c, d, trait_) = (croix.center(), 4.0 * s, egui::Stroke::new(1.6 * s, Color32::from_gray(235)));
            p.line_segment([c - Vec2::splat(d), c + Vec2::splat(d)], trait_);
            p.line_segment([c + Vec2::new(-d, d), c + Vec2::new(d, -d)], trait_);
            ferme |= cr.clicked();
        }
        if m.progres {
            let part = self.maj.as_ref().map_or(1.0, |m| m.recu);
            let fond = egui::Rect::from_min_size(egui::pos2(x, r.max.y - 18.0 * s), Vec2::new(r.max.x - marge - x, 5.0 * s));
            p.rect_filled(fond, 2.5 * s, Color32::from_white_alpha(40));
            p.rect_filled(fond.with_max_x(fond.min.x + fond.width() * part.max(0.03)), 2.5 * s, Color32::WHITE);
        }

        // Un seul bouton : à droite du texte. Deux : dessous.
        let mut bx = if deux { x } else { r.max.x - marge };
        let by = if deux { bande.max.y - 4.0 * s } else { bande.max.y - marge - 34.0 * s };
        let mut limite = r.max.x - 40.0 * s;
        for (n, (nom, g)) in m.boutons.iter().enumerate() {
            let tg = p.layout_no_wrap(nom.to_string(), FontId::new(14.0 * s, gras()), Color32::PLACEHOLDER);
            let l = tg.size().x + 30.0 * s;
            if !deux {
                bx -= l;
                limite = limite.min(bx - 12.0 * s);
            }
            let b = egui::Rect::from_min_size(egui::pos2(bx, by), Vec2::new(l, 34.0 * s));
            bx += l + 8.0 * s;
            let br = ui.interact(b, ui.scope_id().with(("bouton", m.id, n)), Sense::click());
            br.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, lf!("{nom} : {}", "{nom}: {}", m.titre)));
            let h = fade(&ctx, br.id.with("survol"), br.hovered(), 0.12);
            let b = egui::Rect::from_center_size(b.center(), b.size() * press(&ctx, &br));
            let (fond, encre) = if n == 0 { (mix(Color32::WHITE, Color32::from_gray(222), h), FOND) } else { (Color32::from_white_alpha((34.0 + 24.0 * h) as u8), Color32::WHITE) };
            p.rect_filled(b, b.height() / 2.0, fond);
            p.galley(b.center() - tg.size() / 2.0, tg, encre);
            if br.clicked() {
                *geste = Some((m.id, g.clone()));
            }
        }

        let titre = one_line(&p, &m.titre, FontId::new(17.0 * s, gras()), Color32::WHITE, r.max.x - 40.0 * s - x);
        let mut job = egui::text::LayoutJob::simple(m.texte.clone(), FontId::proportional(14.0 * s), Color32::from_gray(226), limite - x);
        job.wrap.max_rows = 2;
        let texte = p.layout_job(job);
        let haut = bande.center().y - if m.progres { 8.0 * s } else { 0.0 } - (titre.size().y + 3.0 * s + texte.size().y) / 2.0;
        let sous = haut + titre.size().y + 3.0 * s;
        p.galley(egui::pos2(x, haut), titre, Color32::WHITE);
        p.galley(egui::pos2(x, sous), texte, Color32::WHITE);
        ferme
    }
}

pub(crate) fn draw_download_plein(p: &egui::Painter, c: egui::Pos2, col: Color32) {
    let t = egui::Stroke::new(3.0, col);
    p.line_segment([c + Vec2::new(0.0, -10.0), c + Vec2::new(0.0, 4.0)], t);
    p.line(vec![c + Vec2::new(-6.0, -2.0), c + Vec2::new(0.0, 4.5), c + Vec2::new(6.0, -2.0)], t);
    p.line_segment([c + Vec2::new(-9.0, 11.0), c + Vec2::new(9.0, 11.0)], t);
}

/// Un signe sombre se lit mieux qu'un blanc sur cette couleur.
fn clair(c: Color32) -> bool {
    0.299 * c.r() as f32 + 0.587 * c.g() as f32 + 0.114 * c.b() as f32 > 150.0
}
