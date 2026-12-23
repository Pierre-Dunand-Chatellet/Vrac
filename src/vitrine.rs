//! Les autres façons de montrer les jeux, au choix dans Réglages > Apparence :
//! l'éventail et la scène (un jeu à la fois, en grand) et le collage (un mur d'images).
//! La bibliothèque (liste à gauche) est dans `bibliotheque.rs`.
use crate::*;

pub(crate) const CLASSIQUE: usize = 0;
pub(crate) const EVENTAIL: usize = 1;
pub(crate) const SCENE: usize = 2;
pub(crate) const COLLAGE: usize = 3;
pub(crate) const BIBLIOTHEQUE: usize = 4;
/// Numéros gardés dans state.json : ne jamais les changer.
pub(crate) const DISPOSITIONS: [(&str, &str); 5] = [
    ("Classique", "Le dernier jeu en plein écran, puis toutes les pochettes en descendant."),
    ("Éventail", "Tes jeux en main, comme des cartes. Molette ou flèches pour choisir."),
    ("Scène", "Des boîtiers en relief et leur reflet. Molette ou flèches pour choisir."),
    ("Collage", "Un mur d'images de tailles différentes, pour tout voir d'un coup."),
    ("Bibliothèque", "Tous tes jeux dans une liste à gauche, par plateforme, et la page du jeu à droite."),
];

const TRIS: [(usize, &str); 4] = [(2, "Temps de jeu"), (1, "Récents"), (0, "A–Z"), (3, "Taille")];

/// Le glissement d'un jeu à l'autre, en position dans la liste (1,5 : entre le deuxième et le troisième).
#[derive(Default)]
pub(crate) struct Glisse {
    n: usize,
    cible: usize,
    de: f32,
    vers: f32,
    t0: f64,
}

impl Glisse {
    /// La position à l'instant `time`. Dans une liste en boucle, on passe par le chemin le plus court.
    pub(crate) fn avance(&mut self, n: usize, cible: usize, boucle: bool, direct: bool, time: f64) -> f32 {
        let a = |g: &Glisse| g.de + (g.vers - g.de) * egui::emath::easing::cubic_out((((time - g.t0) / 0.28) as f32).clamp(0.0, 1.0));
        if self.n != n {
            *self = Glisse { n, cible, de: cible as f32, vers: cible as f32, t0: 0.0 };
        } else if self.cible != cible {
            let ici = a(self);
            let mut ecart = cible as f32 - ici;
            if boucle {
                let t = n as f32;
                ecart = (ecart + t / 2.0).rem_euclid(t) - t / 2.0;
            }
            *self = Glisse { n, cible, de: if direct { cible as f32 } else { ici }, vers: if direct { cible as f32 } else { ici + ecart }, t0: time };
        }
        a(self)
    }
    fn bouge(&self, time: f64) -> bool {
        time - self.t0 < 0.28
    }
}

/// Une image aux coins ronds, posée n'importe comment : `place` donne l'endroit de chaque point de la carte à plat.
/// Rend le contour, pour l'ombre, le liseré et la souris.
pub(crate) fn carte(p: &egui::Painter, taille: Vec2, coin: f32, place: &dyn Fn(Vec2) -> egui::Pos2, tex: Option<(egui::TextureId, egui::Rect)>, haut: Color32, bas: Color32) -> Vec<egui::Pos2> {
    let colonnes = colonnes(taille, coin);
    let bord = contour(&colonnes, taille, place);
    let (id, uv) = tex.unwrap_or((egui::TextureId::default(), egui::Rect::from_min_max(egui::epaint::WHITE_UV, egui::epaint::WHITE_UV)));
    let mut m = egui::Mesh::with_texture(id);
    let sommet = |q: Vec2| {
        let (u, v) = (q.x / taille.x, q.y / taille.y);
        (egui::pos2(egui::lerp(uv.min.x..=uv.max.x, u), egui::lerp(uv.min.y..=uv.max.y, v)), mix(haut, bas, v))
    };
    for &(x, dy) in &colonnes {
        for q in [Vec2::new(x, dy), Vec2::new(x, taille.y - dy)] {
            let (uv, color) = sommet(q);
            m.vertices.push(egui::epaint::Vertex { pos: place(q), uv, color });
        }
    }
    for k in 0..colonnes.len() as u32 - 1 {
        let a = k * 2;
        m.add_triangle(a, a + 1, a + 2);
        m.add_triangle(a + 1, a + 3, a + 2);
    }
    // Un pixel de fondu tout autour, sinon les bords penchés font des escaliers.
    let c = colonnes.len();
    let plats: Vec<Vec2> = colonnes.iter().map(|&(x, dy)| Vec2::new(x, dy)).chain(colonnes.iter().rev().map(|&(x, dy)| Vec2::new(x, taille.y - dy))).collect();
    let n0 = m.vertices.len() as u32;
    for (k, dehors) in ecarte(&bord, 1.0).into_iter().enumerate() {
        let (uv, color) = sommet(plats[k]);
        m.vertices.push(egui::epaint::Vertex { pos: bord[k], uv, color });
        m.vertices.push(egui::epaint::Vertex { pos: dehors, uv, color: Color32::TRANSPARENT });
    }
    anneau(&mut m, n0, 2 * c as u32);
    p.add(m);
    bord
}

/// Les abscisses à dessiner, serrées dans les coins, avec le retrait du bord arrondi.
fn colonnes(taille: Vec2, coin: f32) -> Vec<(f32, f32)> {
    let coin = coin.clamp(1.0, taille.min_elem() / 2.0);
    let rond = |k: usize| {
        let a = k as f32 / 8.0 * std::f32::consts::FRAC_PI_2;
        (coin * (1.0 - a.cos()), coin * (1.0 - a.sin()))
    };
    let mut v: Vec<(f32, f32)> = (0..=8).map(rond).collect();
    v.extend((1..12).map(|k| (egui::lerp(coin..=taille.x - coin, k as f32 / 12.0), 0.0)));
    v.extend((0..=8).rev().map(|k| (taille.x - rond(k).0, rond(k).1)));
    v
}

fn contour(colonnes: &[(f32, f32)], taille: Vec2, place: &dyn Fn(Vec2) -> egui::Pos2) -> Vec<egui::Pos2> {
    let haut = colonnes.iter().map(|&(x, dy)| place(Vec2::new(x, dy)));
    haut.chain(colonnes.iter().rev().map(|&(x, dy)| place(Vec2::new(x, taille.y - dy)))).collect()
}

/// Le même contour, `d` pixels plus loin.
fn ecarte(bord: &[egui::Pos2], d: f32) -> Vec<egui::Pos2> {
    let n = bord.len();
    (0..n)
        .map(|k| {
            let t = (bord[(k + 1) % n] - bord[(k + n - 1) % n]).normalized();
            bord[k] + Vec2::new(t.y, -t.x) * d
        })
        .collect()
}

fn anneau(m: &mut egui::Mesh, n0: u32, n: u32) {
    for k in 0..n {
        let (a, b) = (n0 + k * 2, n0 + (k + 1) % n * 2);
        m.add_triangle(a, a + 1, b);
        m.add_triangle(a + 1, b + 1, b);
    }
}

fn ombre(p: &egui::Painter, bord: &[egui::Pos2], decal: Vec2, flou: f32, alpha: u8) {
    let bord: Vec<egui::Pos2> = bord.iter().map(|q| *q + decal).collect();
    let mut m = egui::Mesh::default();
    let col = Color32::from_black_alpha(alpha);
    for (dedans, dehors) in ecarte(&bord, -flou * 0.4).into_iter().zip(ecarte(&bord, flou)) {
        m.colored_vertex(dedans, col);
        m.colored_vertex(dehors, Color32::TRANSPARENT);
    }
    let n = bord.len() as u32;
    anneau(&mut m, 0, n);
    for k in 1..n - 1 {
        m.add_triangle(0, k * 2, k * 2 + 2);
    }
    p.add(m);
}

pub(crate) fn dedans(bord: &[egui::Pos2], q: egui::Pos2) -> bool {
    let mut d = false;
    for k in 0..bord.len() {
        let (a, b) = (bord[k], bord[(k + 1) % bord.len()]);
        if (a.y > q.y) != (b.y > q.y) && q.x < (b.x - a.x) * (q.y - a.y) / (b.y - a.y) + a.x {
            d = !d;
        }
    }
    d
}

/// Où poser la carte à `d` places du jeu choisi. `full` : toute la zone, `h` : sa hauteur.
fn place_eventail(full: egui::Rect, d: f32) -> (Vec2, impl Fn(Vec2) -> egui::Pos2) {
    let h = full.height();
    let taille = Vec2::new(0.24, 0.36) * h;
    let choisi = (1.0 - d.abs()).max(0.0);
    let a = (d * 5.1 - d.clamp(-1.0, 1.0) * 1.3).to_radians();
    let pivot = egui::pos2(full.center().x, full.min.y + 2.294 * h);
    let k = 1.0 + 0.16 * choisi;
    let leve = 0.33 * h * choisi;
    (taille, move |q: Vec2| {
        let v = Vec2::new((q.x - taille.x / 2.0) * k, -1.58 * h - leve + q.y * k);
        pivot + Vec2::new(v.x * a.cos() - v.y * a.sin(), v.x * a.sin() + v.y * a.cos())
    })
}

/// Les boîtiers tournent autour de leur milieu et s'éloignent en profondeur.
fn place_scene(full: egui::Rect, d: f32) -> (Vec2, impl Fn(Vec2) -> egui::Pos2) {
    let h = full.height();
    let taille = Vec2::new(0.36, 0.54) * h;
    let (n, s) = (d.abs(), d.signum());
    let pres = n.min(1.0);
    let loin = (n - 1.0).max(0.0);
    let x = s * (0.42 * pres + 0.17 * loin) * h;
    let z = -(0.2 * pres + 0.074 * loin) * h;
    let a = -d.clamp(-1.0, 1.0) * 42f32.to_radians();
    let haut = full.min.y + (BARRE_H + 0.03 * h);
    let (cx, cy) = (full.center().x, full.min.y + 0.38 * h);
    (taille, move |q: Vec2| {
        let l = q.x - taille.x / 2.0;
        let k = 1.58 * h / (1.58 * h - z + l * a.sin());
        egui::pos2(cx + (x + l * a.cos()) * k, cy + (haut + q.y - cy) * k)
    })
}

/// Les cases du collage : (colonne, ligne, largeur, hauteur). Chaque image prend la première place libre.
pub(crate) fn mosaique(tailles: &[(usize, usize)], colonnes: usize) -> Vec<[usize; 4]> {
    let mut pris: Vec<Vec<bool>> = vec![];
    let mut debut = 0;
    let mut v = vec![];
    for &(w, h) in tailles {
        let w = w.clamp(1, colonnes);
        let mut y = debut;
        'cherche: loop {
            while pris.len() < y + h {
                pris.push(vec![false; colonnes]);
            }
            for x in 0..=colonnes - w {
                if (y..y + h).all(|l| pris[l][x..x + w].iter().all(|c| !c)) {
                    for l in &mut pris[y..y + h] {
                        l[x..x + w].fill(true);
                    }
                    v.push([x, y, w, h]);
                    break 'cherche;
                }
            }
            y += 1;
        }
        while pris.get(debut).is_some_and(|l| l.iter().all(|c| *c)) {
            debut += 1;
        }
    }
    v
}

/// La tuile la plus proche au-dessus ou au-dessous.
pub(crate) fn voisine(tuiles: &[egui::Rect], ici: usize, bas: bool) -> usize {
    let Some(r) = tuiles.get(ici) else { return ici };
    let mieux = tuiles.iter().enumerate().filter(|(_, t)| if bas { t.min.y >= r.max.y - 1.0 } else { t.max.y <= r.min.y + 1.0 }).min_by_key(|(_, t)| {
        let dy = if bas { t.min.y - r.max.y } else { r.min.y - t.max.y };
        let dx = (t.min.x - r.center().x).max(r.center().x - t.max.x).max(0.0);
        (dy * 4.0 + dx) as i64
    });
    mieux.map_or(ici, |m| m.0)
}

impl App {
    pub(crate) fn en_vitrine(&self) -> bool {
        matches!(self.st.disposition, EVENTAIL | SCENE)
    }

    /// L'éventail ou la scène. `jeux` : la liste affichée ; `depart` : la place du jeu montré tant qu'on n'a rien choisi.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn vitrine(&mut self, ui: &mut egui::Ui, full: egui::Rect, jeux: &[usize], depart: Option<usize>, clavier: bool, popup: bool, accent: Color32, time: f64, dirty: &mut bool, rescan: &mut bool) -> Option<(usize, Act)> {
        let ctx = ui.ctx().clone();
        let scene = self.st.disposition == SCENE;
        let n = jeux.len();
        let h = full.height();
        let cotes = if scene { 3 + ((full.width() / h - 1.0) * 3.2).max(0.0) as usize } else { 3 + (full.width() / h * 2.6) as usize }.min(12);
        let boucle = n > 2 * cotes + 1;
        let mut cur = self.sel.or(depart).unwrap_or(0).min(n - 1);
        let mut act = None;

        let souris = ctx.input(|i| i.pointer.hover_pos()).filter(|q| !popup && q.y > full.min.y + BARRE_H && full.contains(*q) && ctx.layer_id_at(*q) == Some(ui.layer_id()));
        let mut pas = 0i64;
        if clavier {
            use egui::Key;
            for (k, d) in [(Key::ArrowRight, 1), (Key::ArrowLeft, -1), (Key::ArrowDown, 5), (Key::ArrowUp, -5)] {
                if ctx.input(|i| i.key_pressed(k)) {
                    pas += d;
                }
            }
            if ctx.input(|i| i.key_pressed(Key::Enter)) {
                act = Some((jeux[cur], Act::Play));
            }
        }
        if souris.is_some() {
            let roule: f32 = ctx.input(|i| i.events.iter().filter_map(|e| match e {
                egui::Event::MouseWheel { delta, unit: egui::MouseWheelUnit::Point, .. } => Some((delta.x + delta.y) / 60.0),
                egui::Event::MouseWheel { delta, .. } => Some(delta.x + delta.y),
                _ => None,
            }).sum());
            self.molette -= roule;
            pas += self.molette.trunc() as i64;
            self.molette = self.molette.fract();
        }
        if pas != 0 {
            cur = if boucle { (cur as i64 + pas).rem_euclid(n as i64) } else { (cur as i64 + pas).clamp(0, n as i64 - 1) } as usize;
            self.sel = Some(cur);
            self.hasard = None;
        }
        let pos = self.glisse.avance(n, cur, boucle, !moves() || CLAVIER.load(Relaxed), time);
        if self.glisse.bouge(time) {
            ctx.request_repaint();
        }
        self.fond_vitrine(ui, full, jeux[cur], scene, time);

        // De la carte la plus loin à la plus proche.
        let milieu = pos.round() as i64;
        let mut cartes: Vec<(usize, f32)> = (milieu - cotes as i64..=milieu + cotes as i64)
            .filter(|k| boucle || (0..n as i64).contains(k))
            .map(|k| (k.rem_euclid(n as i64) as usize, k as f32 - pos))
            .collect();
        cartes.sort_by(|a, b| b.1.abs().total_cmp(&a.1.abs()));
        let place = |d: f32| -> (Vec2, Box<dyn Fn(Vec2) -> egui::Pos2>) {
            if scene {
                let (t, f) = place_scene(full, d);
                (t, Box::new(f))
            } else {
                let (t, f) = place_eventail(full, d);
                (t, Box::new(f))
            }
        };
        let coin = if scene { 5.0 } else { 0.015 * h };
        let bords: Vec<Vec<egui::Pos2>> = cartes.iter().map(|c| {
            let (t, f) = place(c.1);
            contour(&colonnes(t, coin), t, &f)
        }).collect();
        let survolee = souris.and_then(|q| bords.iter().rposition(|b| dedans(b, q)));
        let zone = egui::Rect::from_min_max(egui::pos2(full.min.x, full.min.y + BARRE_H), full.max);
        let mut choix = None;
        for (c, &(k, d)) in cartes.iter().enumerate() {
            let i = jeux[k];
            let cadre = egui::Rect::from_points(&bords[c]).intersect(zone);
            if !cadre.is_positive() {
                continue;
            }
            let (id, nom, installe) = (self.games[i].id.clone(), self.games[i].name.clone(), self.games[i].installed);
            let dessus = survolee == Some(c);
            // Seule la carte sous la souris prend le clic : leurs cadres droits se recouvrent.
            let resp = ui.interact(cadre, egui::Id::unique(("vitrine", &id)), if dessus { Sense::click() } else { Sense::hover() });
            resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, k == cur, if installe { nom.clone() } else { lf!("{nom}, à installer", "{nom}, not installed") }));
            if let Some(a) = self.game_menu(&resp, i) {
                act = Some((i, a));
            }
            if resp.clicked() && !self.popup_at_press {
                if k == cur {
                    act = Some((i, Act::Play));
                } else {
                    choix = Some(k);
                }
            }
            if dessus {
                ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                if k != cur {
                    resp.on_hover_text(&nom);
                }
            }
            let grande = if d.abs() < 1.6 {
                let srcs = Self::cover_srcs(&self.games[i]);
                self.image(time, format!("grande:{id}"), Kind::Grande, || (srcs, vec![]))
            } else {
                None
            };
            let tex = match grande {
                Some(t) => Some(t),
                None => self.cover(time, i),
            };
            let p = ui.painter().with_clip_rect(full);
            let (taille, f) = place(d);
            let eclat = if dessus { 255.0 } else { 255.0 - 60.0 * d.abs().min(1.0) } * if installe || d.abs() < 0.5 { 1.0 } else { 0.55 };
            let teinte = Color32::from_gray(eclat as u8);
            let toute = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
            ombre(&p, &bords[c], if scene { Vec2::new(0.0, 4.0) } else { Vec2::new(0.0, 0.006 * h) }, 0.03 * h, 150);
            match &tex {
                Some(t) => drop(carte(&p, taille, coin, &f, Some((t.id(), toute)), teinte, teinte)),
                None => {
                    let c = mix(FOND, placeholder(&nom), eclat / 255.0);
                    carte(&p, taille, coin, &f, None, c, c);
                    let g = p.layout(nom.clone(), FontId::new((0.03 * h).max(13.0), gras()), Color32::WHITE, taille.x * 0.8);
                    let m = f(Vec2::new(taille.x / 2.0, taille.y * 0.35));
                    p.galley(m - g.size() / 2.0, g, Color32::WHITE);
                }
            }
            if scene {
                // Le reflet : la même image retournée, qui se perd dans le sol. Opaque, pour ne pas laisser voir le reflet de derrière.
                let sol = Vec2::new(taille.x, taille.y * 0.42);
                let miroir = |q: Vec2| f(Vec2::new(q.x, taille.y + 0.004 * h + q.y));
                let uv = egui::Rect::from_min_max(egui::pos2(0.0, 1.0), egui::pos2(1.0, 0.58));
                match &tex {
                    Some(t) => carte(&p, sol, 1.0, &miroir, Some((t.id(), uv)), Color32::from_gray((eclat * 0.3) as u8), Color32::BLACK),
                    None => carte(&p, sol, 1.0, &miroir, None, mix(Color32::BLACK, placeholder(&nom), 0.3), Color32::BLACK),
                };
            } else if d.abs() < 0.999 {
                p.add(egui::Shape::closed_line(bords[c].clone(), egui::Stroke::new(3.0, Color32::from_white_alpha(((1.0 - d.abs()) * 255.0) as u8))));
            }
        }
        if let Some(k) = choix {
            self.sel = Some(k);
            self.hasard = None;
            ctx.request_repaint();
        }

        let i = jeux[cur];
        let g = self.games[i].clone();
        let info = self.infos(&g).join("  ·  ");
        let p = ui.painter().with_clip_rect(full);
        let r = if scene {
            let haut = full.min.y + BARRE_H + 0.57 * h;
            gradient(&p, egui::Rect::from_min_max(egui::pos2(full.min.x, haut), egui::pos2(full.max.x, haut + 0.13 * h)), Color32::TRANSPARENT, FOND.gamma_multiply(0.94), false);
            p.rect_filled(egui::Rect::from_min_max(egui::pos2(full.min.x, haut + 0.13 * h), full.max), 0.0, FOND.gamma_multiply(0.94));
            let boutons = 298.0;
            let coin = if full.width() < 1250.0 { 220.0 } else { 310.0 };
            let large = (full.width() - 2.0 * MARGE - boutons - 32.0 - coin).max(160.0);
            let nom = one_line(&p, &g.name, FontId::new(30.0, titre()), Color32::WHITE, large);
            let info = one_line(&p, &info, FontId::proportional(15.0), DOUX, large);
            let texte = nom.size().x.max(info.size().x);
            let bloc = texte + 32.0 + boutons;
            // On laisse la place aux deux boutons du coin.
            let x = (full.center().x - bloc / 2.0).min(full.max.x - MARGE - coin - bloc).max(full.min.x + MARGE);
            let y = full.max.y - (0.055 * h).max(20.0) - 60.0;
            p.galley(egui::pos2(x, y), nom, Color32::WHITE);
            p.galley(egui::pos2(x, y + 40.0), info, DOUX);
            self.boutons_jeu(ui, &p, &g, egui::pos2(x + texte + 32.0, y + 7.0), false, accent)
        } else {
            let x0 = full.min.x + MARGE + 24.0;
            let place = (full.width() / 2.0 - 0.16 * h - MARGE - 24.0).max(298.0);
            self.fiche(ui, &p, i, egui::pos2(x0, full.min.y + BARRE_H + 0.27 * h), Vec2::new(place.min(460.0), 0.17 * h), None, info, false, accent, time)
        };
        if let Some(a) = r {
            act = Some((i, a));
        }
        self.outils_vitrine(ui, full, scene, dirty, rescan);
        act
    }

    /// Le décor : l'image large du jeu, nette pour l'éventail et floue pour la scène, avec un fondu de l'un à l'autre.
    fn fond_vitrine(&mut self, ui: &mut egui::Ui, full: egui::Rect, i: usize, scene: bool, time: f64) {
        let ctx = ui.ctx().clone();
        let id = self.games[i].id.clone();
        if self.decor.1 != id {
            self.decor = (std::mem::take(&mut self.decor.1), id, time);
        }
        let (avant, _, t0) = self.decor.clone();
        let mut a = since(&ctx, t0, 0.25);
        let bas = full.min.y + full.height() * if scene { 0.7 } else { 0.86 };
        let zone = egui::Rect::from_min_max(full.min, egui::pos2(full.max.x, bas));
        ui.painter().rect_filled(full, 0.0, FOND);
        let teinte = if scene { Color32::from_gray(135) } else { Color32::WHITE };
        let avant = self.games.iter().position(|g| g.id == avant);
        for k in [avant, Some(i)].into_iter().flatten() {
            let nouveau = k == i;
            if !nouveau && a >= 1.0 {
                continue;
            }
            let g = self.games[k].clone();
            let (cle, kind) = if scene { (format!("flou:{}", g.id), Kind::Hero) } else { (format!("hero:{}", g.id), Kind::Hero) };
            let tex = self.image(time, cle.clone(), kind, || if scene { (vec![], g.hero.iter().cloned().chain(Self::cover_srcs(&g)).collect()) } else { (g.hero.clone(), Self::cover_srcs(&g)) });
            if nouveau {
                a = a.min(self.alpha(&ctx, &cle));
            }
            let al = if nouveau { a } else { 1.0 };
            match tex {
                Some(t) => quad(ui.painter(), zone, [teinte.gamma_multiply(al); 4], Some((t.id(), cover_uv(t.resolution_vec2(), zone))), None),
                None => quad(ui.painter(), zone, [mix(FOND, placeholder(&g.name), 0.5).gamma_multiply(al); 4], None, None),
            }
        }
        let p = ui.painter();
        let t = Color32::TRANSPARENT;
        gradient(p, egui::Rect::from_min_max(full.min, egui::pos2(full.max.x, full.min.y + 130.0)), FOND.gamma_multiply(0.75), t, false);
        if !scene {
            let (x1, x2) = (full.min.x + full.width() * 0.26, full.min.x + full.width() * 0.56);
            let ombre = FOND.gamma_multiply(0.8);
            p.rect_filled(egui::Rect::from_min_max(full.min, egui::pos2(x1, bas)), 0.0, ombre);
            gradient(p, egui::Rect::from_min_max(egui::pos2(x1, full.min.y), egui::pos2(x2, bas)), ombre, t, true);
        }
        gradient(p, egui::Rect::from_min_max(egui::pos2(full.min.x, bas - zone.height() * 0.4), zone.max), t, FOND, false);
    }

    fn choix_tri(&mut self, ui: &mut egui::Ui) -> bool {
        let mut change = false;
        ui.label(RichText::new(ln("Trier", "Sort")).color(DOUX));
        for (n, t) in TRIS {
            let t = tr(t);
            if ui.radio(self.st.sort == n, t).clicked() {
                self.st.sort = n;
                self.sel = None;
                change = true;
            }
        }
        change
    }

    /// Au-dessus de la grille et du collage : le titre et les filtres à gauche, le tri, le hasard et Rescanner à droite.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn barre_outils(&mut self, ui: &mut egui::Ui, nom: &str, combien: usize, groupes: bool, sans_recherche: bool, time: f64, dirty: &mut bool, rescan: &mut bool) {
        let ctx = ui.ctx().clone();
        let court = ui.available_width() < 1100.0;
        ui.horizontal(|ui| {
            ui.set_height(44.0);
            ui.spacing_mut().item_spacing.x = 8.0;
            ui.label(RichText::new(nom).font(FontId::new(22.0, gras())).color(Color32::WHITE));
            if combien > 0 {
                ui.label(RichText::new(combien.to_string()).size(16.0).color(DOUX));
            }
            ui.add_space(10.0);
            let mut filtres = vec![(ln("Tous", "All"), Filter::All), (ln("Installés", "Installed"), Filter::Installed), (ln("Favoris", "Favourites"), Filter::Fav)];
            if !self.st.hidden.is_empty() {
                filtres.push((ln("Masqués", "Hidden"), Filter::Hidden));
            } else if self.filter == Filter::Hidden {
                self.filter = Filter::All;
            }
            let items: Vec<(&str, Option<usize>)> = filtres.iter().map(|f| (f.0, None)).collect();
            let on = filtres.iter().position(|f| f.1 == self.filter);
            if let Some(k) = pill_row(ui, egui::Id::unique("filtre"), &items, on, Color32::TRANSPARENT, egui::Role::RadioButton) {
                self.filter = filtres[k].1;
                self.sel = None;
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let (resp, h) = nav_button(ui, None, if self.scan_rx.is_some() { ln("Recherche des jeux…", "Looking for games…") } else { ln("Rescanner les bibliothèques (F5)", "Rescan libraries (F5)") });
                *rescan |= resp.clicked();
                let (r, col) = (resp.rect, mix(Color32::from_gray(215), Color32::WHITE, h));
                match self.spin(&ctx, time) {
                    Some(angle) => draw_refresh_turned(&ui.painter().clone().with_clip_rect(r), r.center(), col, angle),
                    None => draw_refresh(ui.painter(), r.center(), col),
                }
                let tri = TRIS.iter().find(|t| t.0 == self.st.sort).map_or("", |t| tr(t.1));
                let menu = icon_pill(ui, draw_tri, &if court { tri.to_string() } else { lf!("Tri : {}", "Sort: {}", tri.to_lowercase().replace("a–z", "A–Z")) }).on_hover_text(ln("Changer l'ordre des jeux", "Change the order of games"));
                egui::Popup::menu(&menu).show(|ui| {
                    ui.set_min_width(170.0);
                    *dirty |= self.choix_tri(ui);
                    if groupes {
                        ui.separator();
                        ui.label(RichText::new(ln("Ranger", "Group")).color(DOUX));
                        for (melange, t) in [(false, ln("Par plateforme", "By platform")), (true, ln("Tout mélangé", "All together"))] {
                            if ui.radio(self.st.melange == melange, t).clicked() {
                                self.st.melange = melange;
                                self.sel = None;
                                *dirty = true;
                            }
                        }
                    }
                });
                if sans_recherche && self.candidats.len() > 1 && icon_pill(ui, draw_dice, if court { ln("Hasard", "Random") } else { ln("Au hasard", "Random") }).on_hover_text(ln("Propose un jeu installé parmi ceux affichés, sans le lancer", "Suggests one of the installed games shown, without starting it")).clicked() {
                    self.tire_au_sort(&ctx);
                    self.remonte = true;
                }
            });
        });
    }

    /// Le tri, puis ce qu'on affiche. `tous` : le nom du premier choix.
    pub(crate) fn menu_tri_filtre(&mut self, ui: &mut egui::Ui, tous: &str) -> bool {
        let change = self.choix_tri(ui);
        ui.separator();
        ui.label(RichText::new(ln("Afficher", "Show")).color(DOUX));
        let masques = !self.st.hidden.is_empty();
        for (f, t) in [(Filter::All, tous), (Filter::Installed, ln("Installés", "Installed")), (Filter::Distant, ln("À installer", "Not installed")), (Filter::Fav, ln("Favoris", "Favourites")), (Filter::Hidden, ln("Masqués", "Hidden"))] {
            if (f != Filter::Hidden || masques) && (f != Filter::Installed || !self.en_vitrine()) && ui.radio(self.filter == f && self.collection.is_none(), t).clicked() {
                self.filter = f;
                self.collection = None;
                self.sel = None;
            }
        }
        for nom in self.st.collections.iter().map(|c| c.nom.clone()).collect::<Vec<_>>() {
            if ui.radio(self.collection.as_ref() == Some(&nom), &nom).clicked() {
                self.collection = Some(nom);
                self.filter = Filter::All;
                self.sel = None;
            }
        }
        change
    }

    /// « Au hasard » et le menu de tri, dans un coin libre.
    fn outils_vitrine(&mut self, ui: &mut egui::Ui, full: egui::Rect, scene: bool, dirty: &mut bool, rescan: &mut bool) {
        let ctx = ui.ctx().clone();
        let court = full.width() < 1250.0;
        let y = if scene { full.max.y - (0.055 * full.height()).max(20.0) - 47.0 } else { full.min.y + BARRE_H + 4.0 };
        let r = egui::Rect::from_min_max(egui::pos2(full.min.x + MARGE, y), egui::pos2(full.max.x - MARGE, y + 34.0));
        let mut u = ui.new_child(egui::UiBuilder::new().max_rect(r).layout(Layout::right_to_left(Align::Center)));
        u.spacing_mut().item_spacing.x = 8.0;
        let menu = icon_pill(&mut u, draw_tri, if court { ln("Trier", "Sort") } else { ln("Trier et filtrer", "Sort and filter") });
        egui::Popup::menu(&menu).show(|ui| {
            ui.set_min_width(190.0);
            *dirty |= self.menu_tri_filtre(ui, ln("Jeux installés", "Installed games"));
            ui.separator();
            if ui.button(ln("Rescanner les bibliothèques (F5)", "Rescan libraries (F5)")).clicked() {
                *rescan = true;
            }
        });
        if self.candidats.len() > 1 && icon_pill(&mut u, draw_dice, if court { ln("Hasard", "Random") } else { ln("Au hasard", "Random") }).on_hover_text(ln("Propose un jeu installé parmi ceux affichés, sans le lancer", "Suggests one of the installed games shown, without starting it")).clicked() {
            self.tire_au_sort(&ctx);
        }
    }

    /// Derrière la grille et le collage : la lumière du jeu en vedette, très sombre.
    pub(crate) fn fond_jeu(&mut self, ui: &mut egui::Ui, full: egui::Rect, i: usize, time: f64) {
        let g = self.games[i].clone();
        let cle = format!("flou:{}", g.id);
        let tex = self.image(time, cle.clone(), Kind::Hero, || (vec![], g.hero.iter().cloned().chain(Self::cover_srcs(&g)).collect()));
        let a = self.alpha(ui.ctx(), &cle);
        // Fenêtre transparente : la lumière se pose en voile, pour laisser voir derrière.
        let teinte = if transparent() { Color32::from_gray(150).gamma_multiply(0.4 * a) } else { Color32::from_gray(70).gamma_multiply(a) };
        if let Some(t) = tex {
            quad(ui.painter(), full, [teinte; 4], Some((t.id(), cover_uv(t.resolution_vec2(), full))), None);
        }
    }

    /// Disposition Classique : l'image du jeu remplit la fenêtre. `a` : 1 en haut de la page, 0 une fois sur les jeux. `bas` : le bas du texte.
    pub(crate) fn affiche(&mut self, ui: &mut egui::Ui, full: egui::Rect, i: usize, bas: f32, a: f32, time: f64) {
        if a <= 0.0 {
            return;
        }
        let g = self.games[i].clone();
        let (cle, fine) = (format!("hero:{}", g.id), format!("affiche:{}", g.id));
        let hero = self.image(time, cle.clone(), Kind::Hero, || (g.hero.clone(), Self::cover_srcs(&g)));
        let grande = self.image(time, fine.clone(), Kind::Affiche, || (g.affiche.clone(), vec![]));
        let (ah, ag) = (self.alpha(ui.ctx(), &cle), self.alpha(ui.ctx(), &fine));
        let p = ui.painter();
        if hero.is_none() || ah < 1.0 {
            let pl = placeholder(&g.name);
            quad(p, full, [SURFACE, pl, pl, SURFACE].map(|c| c.gamma_multiply(a)), None, None);
        }
        // La version fine arrive par-dessus l'autre, dès qu'elle est téléchargée.
        for (t, alpha) in [(hero, ah), (grande, ag)] {
            if let Some(t) = t {
                quad(p, full, [Color32::WHITE.gamma_multiply(alpha * a); 4], Some((t.id(), cover_uv(t.resolution_vec2(), full))), None);
            }
        }
        let (rien, ombre) = (Color32::TRANSPARENT, |k: f32| FOND.gamma_multiply(k * a));
        let l = full.width();
        gradient(p, full.with_max_y(full.min.y + 130.0), ombre(0.75), rien, false);
        // L'ombre suit le texte quand la page monte ; le reste de l'image garde ses couleurs.
        let p = p.with_clip_rect(full);
        let droite = full.min.x + (l * 0.6).max(620.0);
        let coin = |y0: f32, y1: f32| egui::Rect::from_min_max(egui::pos2(full.min.x, y0), egui::pos2(droite, y1));
        let texte = bas - 210.0;
        quad(&p, coin(texte - full.height() * 0.35, texte), [rien, rien, rien, ombre(0.74)], None, None);
        quad(&p, coin(texte, full.max.y), [ombre(0.74), rien, rien, ombre(0.74)], None, None);
        let fondu = full.height() * 0.4;
        gradient(&p, egui::Rect::from_min_max(egui::pos2(full.min.x, bas - fondu), egui::pos2(full.max.x, bas)), rien, ombre(0.72), false);
        gradient(&p, egui::Rect::from_min_max(egui::pos2(full.min.x, bas), full.max), ombre(0.72), ombre(0.92), false);
    }

    /// Un bloc du collage. `k0` : place du premier jeu dans la liste ; `vedette` : le premier jeu est montré en très grand.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn collage(&mut self, ui: &mut egui::Ui, liste: &[usize], k0: usize, vedette: bool, tirage: bool, colonnes: usize, w: f32, haut_fenetre: f32, accent: Color32, time: f64) -> Option<(usize, Act)> {
        let gap = 14.0;
        let w = w - (gap - 16.0) * (colonnes as f32 - 1.0) / colonnes as f32;
        let h = (w * 1.5).round();
        let double = 2.0 * h + gap <= haut_fenetre * 0.75;
        let tailles: Vec<(usize, usize)> = liste.iter().enumerate().map(|(k, &i)| {
            let g = &self.games[i];
            if vedette && k == 0 {
                (3, 1 + double as usize)
            } else if colonnes >= 4 && k % 6 == 3 && g.installed && !g.hero.is_empty() {
                (2, 1)
            } else {
                (1, 1)
            }
        }).collect();
        let cases = mosaique(&tailles, colonnes);
        let lignes = cases.iter().map(|c| c[1] + c[3]).max().unwrap_or(0);
        let (zone, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), lignes as f32 * (h + gap) - gap), Sense::hover());
        let mut act = None;
        for (k, (&i, c)) in liste.iter().zip(&cases).enumerate() {
            let r = egui::Rect::from_min_size(zone.min + Vec2::new(c[0] as f32 * (w + gap), c[1] as f32 * (h + gap)), Vec2::new(c[2] as f32 * (w + gap) - gap, c[3] as f32 * (h + gap) - gap));
            self.tuiles.push(r);
            let choisie = self.sel == Some(k0 + k);
            if choisie && self.sel_moved {
                ui.scroll_to_rect_animation(r.expand(16.0).with_min_y(r.min.y - BARRE_H - 16.0), None, egui::style::ScrollAnimation::none());
                self.sel_moved = false;
            }
            if ui.is_rect_visible(r) {
                if let Some(a) = self.tuile(ui, r, i, c[2] > 1, vedette && k == 0, tirage, choisie, accent, time) {
                    act = Some((i, a));
                }
            }
        }
        act
    }

    #[allow(clippy::too_many_arguments)]
    fn tuile(&mut self, ui: &mut egui::Ui, r: egui::Rect, i: usize, large: bool, vedette: bool, tirage: bool, choisie: bool, accent: Color32, time: f64) -> Option<Act> {
        let ctx = ui.ctx().clone();
        let g = self.games[i].clone();
        let resp = ui.interact(r, egui::Id::unique(("tuile", &g.id)), Sense::click());
        let etoile_r = egui::Rect::from_center_size(r.right_top() + Vec2::new(-20.0, 20.0), Vec2::splat(28.0));
        let etoile = ui.interact(etoile_r, egui::Id::unique(("star", &g.id)), Sense::click());
        let fav = self.st.favs.contains(&g.id);
        let survol = fade(&ctx, resp.id.with("survol"), resp.hovered() || etoile.hovered(), 0.15);
        let a11y = if g.installed { g.name.clone() } else { lf!("{}, à installer", "{}, not installed", g.name) };
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &a11y));
        etoile.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, lf!("{} : {}", "{}: {}", g.name, if fav { ln("retirer des favoris", "remove from favourites") } else { ln("ajouter aux favoris", "add to favourites") })));
        let cle = if vedette { format!("hero:{}", g.id) } else if large { format!("bande:{}", g.id) } else { g.id.clone() };
        let tex = if vedette {
            self.image(time, cle.clone(), Kind::Hero, || (g.hero.clone(), Self::cover_srcs(&g)))
        } else if large {
            self.image(time, cle.clone(), Kind::Bande, || (g.hero.clone(), Self::cover_srcs(&g)))
        } else {
            self.cover(time, i)
        };
        let a = self.alpha(&ctx, &cle);
        let p = ui.painter().clone();
        let coin = 12.0;
        let droit = |q: Vec2| r.min + q;
        let pose = |tex, haut, bas| carte(&p, r.size(), coin, &droit, tex, haut, bas);
        let bord = if tex.is_none() || a < 1.0 { Some(pose(None, placeholder(&g.name), placeholder(&g.name))) } else { None };
        let bord = match &tex {
            Some(t) => {
                let gris = Color32::from_gray(if g.installed { 255 } else { (125.0 + 60.0 * survol) as u8 }).gamma_multiply(a);
                pose(Some((t.id(), cover_uv(t.resolution_vec2(), r))), gris, gris)
            }
            None => bord.unwrap_or_default(),
        };
        let mut act = self.game_menu(&resp, i);
        if vedette {
            pose(None, Color32::TRANSPARENT, Color32::from_black_alpha(225));
            let texte = Vec2::new((r.width() * 0.62).clamp(298.0, 460.0), (r.height() * 0.3).clamp(60.0, 150.0));
            let infos = self.infos(&g).join("  ·  ");
            let titre = if tirage { ln("Au hasard", "Random") } else if self.last(&g) > 0 { ln("Dernier lancé", "Last played") } else { ln("Le plus joué", "Most played") };
            if let Some(a) = self.fiche(ui, &p, i, egui::pos2(r.min.x + 26.0, r.max.y - 26.0 - 46.0), texte, Some(titre), infos, tirage && r.width() > 500.0, accent, time) {
                act = Some(a);
            }
        } else {
            // Le nom ne s'écrit qu'au survol : il est déjà sur presque toutes les images.
            let ecrit = if tex.is_none() || choisie { 1.0 } else { survol };
            if large {
                pose(None, Color32::TRANSPARENT, Color32::from_black_alpha(170));
                if ecrit < 1.0 {
                    let logo = self.image(time, format!("logo:{}", g.id), Kind::Logo, || (g.logo.clone(), vec![]));
                    if let Some(t) = &logo {
                        let d = t.resolution_vec2();
                        let k = (r.width() * 0.45 / d.x).min(r.height() * 0.4 / d.y);
                        egui::Image::new(t).tint(Color32::WHITE.gamma_multiply(1.0 - ecrit)).paint_at(ui, egui::Rect::from_min_size(egui::pos2(r.min.x + 16.0, r.max.y - 16.0 - d.y * k), d * k));
                    }
                }
            }
            if ecrit > 0.0 {
                pose(None, Color32::TRANSPARENT, Color32::from_black_alpha((235.0 * ecrit) as u8));
                let blanc = Color32::WHITE.gamma_multiply(ecrit);
                let info = one_line(&p, &self.infos(&g).join(" · "), FontId::proportional(12.5), DOUX.gamma_multiply(ecrit), r.width() - 24.0);
                let nom = one_line(&p, &g.name, FontId::new(15.0, gras()), blanc, r.width() - 24.0);
                p.galley(egui::pos2(r.min.x + 12.0, r.max.y - 50.0), nom, blanc);
                p.galley(egui::pos2(r.min.x + 12.0, r.max.y - 28.0), info, blanc);
            }
            if !g.installed && survol > 0.0 {
                draw_download(&p, r.center(), survol);
            }
            for (k, f) in self.joueurs.get(&g.id).into_iter().flatten().take(3).enumerate().collect::<Vec<_>>().into_iter().rev() {
                let c = egui::Rect::from_center_size(r.left_top() + Vec2::new(24.0 + 20.0 * k as f32, 24.0), Vec2::splat(30.0));
                p.circle_filled(c.center(), 17.0, EN_JEU);
                round_image(ui, f.avatar_hash().and_then(|h| self.tex.get(&format!("ava:{h}"))), c, &f.name, 1.0);
            }
            let ea = if fav { 1.0 } else { survol };
            if ea > 0.0 {
                p.circle_filled(etoile_r.center(), 13.0, Color32::from_black_alpha((170.0 * ea) as u8));
                draw_star(&p, etoile_r.center(), 8.0, fav, if fav { accent } else { Color32::WHITE.gamma_multiply(ea) });
            }
        }
        if choisie || survol > 0.0 && !vedette {
            let col = if choisie { Color32::WHITE } else { accent.gamma_multiply(survol) };
            p.add(egui::Shape::closed_line(bord, egui::Stroke::new(if choisie { 3.0 } else { 2.0 }, col)));
        }
        if !self.popup_at_press && !vedette {
            if etoile.clicked() {
                act = Some(Act::Fav);
            } else if resp.clicked() {
                act = Some(Act::Play);
            }
        }
        act
    }

    /// Jeux, Profil, Réglages et plein écran, dans la barre du haut.
    pub(crate) fn navigation_haut(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) -> bool {
        let mut change = false;
        ui.spacing_mut().item_spacing.x = 2.0;
        let pastille = ui.painter().add(egui::Shape::Noop);
        for (page, nom, dessin) in [(PAGE_JEUX, ln("Jeux", "Games"), draw_grid as Dessin), (PAGE_PROFIL, ln("Profil", "Profile"), draw_person), (PAGE_REGLAGES, ln("Réglages", "Settings"), draw_gear)] {
            let ici = self.st.page == page;
            let (resp, h) = nav_button(ui, Some(ici), nom);
            if ici {
                let r = indicator(ui.ctx(), egui::Id::unique("nav"), page, resp.rect, 0.22);
                ui.painter().set(pastille, egui::Shape::rect_filled(r.shrink(3.0), 11.0, Color32::WHITE));
            }
            dessin(ui.painter(), resp.rect.center(), if ici { FOND } else { mix(Color32::from_gray(215), Color32::WHITE, h) });
            if resp.clicked() && !ici {
                self.st.page = page;
                self.sel = None;
                change = true;
            }
        }
        if cfg!(windows) && MANETTE.load(Relaxed) {
            let (resp, h) = nav_button(ui, None, ln("Plein écran, pour la manette (F11)", "Full screen, for controllers (F11)"));
            draw_tele(ui.painter(), resp.rect.center(), mix(Color32::from_gray(215), Color32::WHITE, h));
            if resp.clicked() {
                self.bascule_grand(ctx);
            }
        }
        ui.add_space(12.0);
        change
    }

    /// Les dispositions en miniature.
    pub(crate) fn choix_disposition(&mut self, ui: &mut egui::Ui, accent: Color32) -> bool {
        let mut change = false;
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(12.0, 12.0);
            for (n, (nom, aide)) in DISPOSITIONS.iter().enumerate() {
                let (nom, aide) = (tr(nom), tr(aide));
                let ici = self.st.disposition == n;
                let (r, resp) = ui.allocate_exact_size(Vec2::new(150.0, 122.0), Sense::click());
                resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::RadioButton, true, ici, lf!("Disposition {nom}", "{nom} layout")));
                let h = fade(ui.ctx(), resp.id.with("survol"), resp.hovered(), 0.12);
                let e = egui::Rect::from_min_size(r.min, Vec2::new(150.0, 92.0));
                let p = ui.painter().with_clip_rect(e.expand(3.0));
                p.rect_filled(e, 10.0, SURFACE);
                miniature(&p.with_clip_rect(e), e, n, mix(Color32::from_gray(120), Color32::from_gray(165), h), accent);
                p.rect_stroke(e, 10.0, if ici { egui::Stroke::new(2.0, Color32::WHITE) } else { egui::Stroke::new(1.0, Color32::from_white_alpha((30.0 + 50.0 * h) as u8)) }, egui::StrokeKind::Inside);
                ui.painter().text(egui::pos2(e.center().x, e.max.y + 7.0), egui::Align2::CENTER_TOP, nom, FontId::new(14.0, gras()), if ici { Color32::WHITE } else { DOUX });
                if resp.on_hover_text(aide).clicked() && !ici {
                    self.st.disposition = n;
                    self.filter = Filter::All;
                    self.sel = None;
                    change = true;
                }
            }
        });
        change
    }
}

fn miniature(p: &egui::Painter, e: egui::Rect, n: usize, gris: Color32, accent: Color32) {
    let boite = |x: f32, y: f32, w: f32, h: f32, c: Color32| { p.rect_filled(egui::Rect::from_min_size(e.min + Vec2::new(x, y), Vec2::new(w, h)), 3.0, c); };
    match n {
        CLASSIQUE => {
            boite(0.0, 0.0, 150.0, 92.0, accent);
            boite(8.0, 50.0, 46.0, 6.0, Color32::WHITE);
            boite(8.0, 61.0, 26.0, 9.0, Color32::WHITE);
            for k in 0..5 {
                boite(8.0 + k as f32 * 27.5, 78.0, 24.0, 34.0, gris);
            }
        }
        EVENTAIL | SCENE => {
            // Les mêmes calculs que la vraie disposition, dans une fenêtre de la taille de la miniature.
            let mut ds: Vec<f32> = (-5..=5).map(|k| k as f32).collect();
            ds.sort_by(|a, b| b.abs().total_cmp(&a.abs()));
            for d in ds {
                let c = if d == 0.0 { accent } else { mix(gris, SURFACE, d.abs() * 0.12) };
                let dessine = |t: Vec2, f: &dyn Fn(Vec2) -> egui::Pos2| {
                    let b = carte(p, t, 2.0, f, None, c, c);
                    p.add(egui::Shape::closed_line(b, egui::Stroke::new(1.0, SURFACE)));
                };
                if n == EVENTAIL {
                    let (t, f) = place_eventail(e, d);
                    dessine(t, &f);
                } else {
                    let (t, f) = place_scene(e.translate(Vec2::new(0.0, -BARRE_H + 14.0)), d);
                    dessine(t, &f);
                }
            }
        }
        BIBLIOTHEQUE => {
            for k in 0..8 {
                boite(8.0, 8.0 + k as f32 * 9.8, if k % 4 == 0 { 22.0 } else { 36.0 }, 6.0, if k == 2 { Color32::WHITE } else { gris });
            }
            boite(50.0, 8.0, 92.0, 48.0, accent);
            for k in 0..4 {
                boite(50.0 + k as f32 * 23.6, 61.0, 21.0, 23.0, gris);
            }
        }
        _ => {
            boite(8.0, 8.0, 64.0, 50.0, accent);
            for (x, y, w) in [(76.0, 8.0, 15.0), (95.0, 8.0, 15.0), (114.0, 8.0, 28.0), (76.0, 35.0, 34.0), (114.0, 35.0, 28.0), (8.0, 62.0, 30.0), (42.0, 62.0, 30.0), (76.0, 62.0, 15.0), (95.0, 62.0, 47.0)] {
                boite(x, y, w, 23.0, gris);
            }
        }
    }
}
