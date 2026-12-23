use crate::*;

pub(crate) fn gras() -> egui::FontFamily {
    egui::FontFamily::Name("gras".into())
}
pub(crate) fn titre() -> egui::FontFamily {
    egui::FontFamily::Name("titre".into())
}

pub(crate) fn accent_of(st: &State) -> Color32 {
    lisible(couleur_choisie(st))
}
pub(crate) fn couleur_choisie(st: &State) -> Color32 {
    st.couleur.map_or(ACCENTS[st.accent.min(ACCENTS.len() - 1)].0, |[r, g, b]| Color32::from_rgb(r, g, b))
}

/// Rapport de contraste entre deux couleurs opaques (1 à 21, formule WCAG).
pub(crate) fn contraste(a: Color32, b: Color32) -> f32 {
    let l = |c: Color32| {
        let [r, g, b, _] = egui::Rgba::from(c).to_array();
        0.2126 * r + 0.7152 * g + 0.0722 * b + 0.05
    };
    (l(a) / l(b)).max(l(b) / l(a))
}

/// La même couleur, éclaircie juste assez pour se voir sur le fond sombre (3:1).
pub(crate) fn lisible(c: Color32) -> Color32 {
    if contraste(c, SURFACE) >= 3.0 {
        return c;
    }
    (0..=20).map(|k| mix(c, Color32::WHITE, k as f32 / 20.0)).find(|c| contraste(*c, SURFACE) >= 5.0).unwrap_or(Color32::WHITE)
}

pub(crate) fn apply_theme(ctx: &egui::Context, accent: Color32) {
    let mut v = egui::Visuals::dark();
    v.panel_fill = FOND;
    v.window_fill = SURFACE;
    v.extreme_bg_color = SURFACE;
    v.selection.bg_fill = accent.gamma_multiply(0.45);
    v.widgets.hovered.bg_stroke.color = accent;
    v.hyperlink_color = rgb(0x7db8ff);
    v.override_text_color = None;
    v.widgets.noninteractive.fg_stroke.color = Color32::from_gray(222);
    v.widgets.inactive.fg_stroke.color = Color32::from_gray(238);
    for w in [&mut v.widgets.noninteractive, &mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] {
        w.corner_radius = 9.into();
    }
    v.menu_corner_radius = 12.into();
    ctx.set_visuals(v);
    ctx.all_styles_mut(|s| {
        s.animation_time = 0.0;
        // De quoi viser sans s'appliquer : boutons, cases et lignes de menu font 32 px de haut.
        s.spacing.interact_size.y = 32.0;
        s.spacing.button_padding = Vec2::new(14.0, 6.0);
        s.spacing.icon_width = 20.0;
        s.spacing.icon_width_inner = 11.0;
        s.spacing.icon_spacing = 8.0;
        s.spacing.slider_width = 180.0;
        for t in [egui::TextStyle::Body, egui::TextStyle::Button] {
            s.text_styles.insert(t, FontId::proportional(14.5));
        }
    });
}

pub(crate) static MOUVEMENT: AtomicU8 = AtomicU8::new(0);
/// Opacité du fond de la fenêtre (255 = opaque, moins quand le fond est transparent).
pub(crate) static FOND_A: AtomicU8 = AtomicU8::new(255);

pub(crate) fn fond() -> Color32 {
    FOND.gamma_multiply(FOND_A.load(Relaxed) as f32 / 255.0)
}

pub(crate) fn transparent() -> bool {
    FOND_A.load(Relaxed) < 255
}

/// 0 douces, 1 réduites, 2 aucune : ce que l'appli fait vraiment.
pub(crate) fn niveau(st: &State, sys: u8) -> u8 {
    if !st.effects {
        2
    } else {
        st.motion.map_or(sys, |m| m as u8)
    }
}
pub(crate) static CLAVIER: AtomicBool = AtomicBool::new(false);

#[derive(Clone, Copy)]
pub(crate) struct Tween {
    pub(crate) key: usize,
    pub(crate) from: f32,
    pub(crate) to: f32,
    pub(crate) t0: f64,
    pub(crate) secs: f32,
}

impl Tween {
    pub(crate) fn at(&self, now: f64) -> f32 {
        let t = ((now - self.t0) as f32 / self.secs.max(0.001)).clamp(0.0, 1.0);
        self.from + (self.to - self.from) * egui::emath::easing::cubic_out(t)
    }
}

pub(crate) fn tween(ctx: &egui::Context, id: egui::Id, key: usize, target: f32, secs: f32, moves: bool) -> f32 {
    let now = ctx.input(|i| i.time);
    let level = MOUVEMENT.load(Relaxed);
    let instant = level == 2 || (moves && level == 1) || CLAVIER.load(Relaxed);
    let prev = ctx.data(|d| d.get_temp::<Tween>(id));
    let t = match prev {
        Some(p) if p.key != key && !instant => Tween { key, from: p.at(now), to: target, t0: now, secs },
        Some(p) if p.key == key && p.at(now) != p.to => Tween { to: target, from: p.from + target - p.to, ..p },
        _ => Tween { key, from: target, to: target, t0: now, secs },
    };
    ctx.data_mut(|d| d.insert_temp(id, t));
    let v = t.at(now);
    if v != target {
        ctx.request_repaint();
    }
    v
}

pub(crate) fn fade(ctx: &egui::Context, id: egui::Id, on: bool, secs: f32) -> f32 {
    tween(ctx, id, on as usize, if on { 1.0 } else { 0.0 }, secs, false)
}

pub(crate) fn since(ctx: &egui::Context, t0: f64, secs: f32) -> f32 {
    if MOUVEMENT.load(Relaxed) == 2 {
        return 1.0;
    }
    let t = ((ctx.input(|i| i.time) - t0) as f32 / secs).clamp(0.0, 1.0);
    if t < 1.0 {
        ctx.request_repaint();
    }
    egui::emath::easing::cubic_out(t)
}

pub(crate) fn press(ctx: &egui::Context, r: &egui::Response) -> f32 {
    let down = r.is_pointer_button_down_on();
    tween(ctx, r.id.with("appui"), down as usize, if down { 0.96 } else { 1.0 }, 0.1, true)
}

pub(crate) fn moves() -> bool {
    MOUVEMENT.load(Relaxed) == 0
}

pub(crate) fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    a.lerp_to_gamma(b, t.clamp(0.0, 1.0))
}

pub(crate) fn overlap(a: egui::Rect, b: egui::Rect) -> f32 {
    let i = a.intersect(b);
    if i.is_positive() {
        (i.width() * i.height()) / (b.width() * b.height()).max(1.0)
    } else {
        0.0
    }
}

pub(crate) fn indicator(ctx: &egui::Context, id: egui::Id, key: usize, target: egui::Rect, secs: f32) -> egui::Rect {
    let x0 = tween(ctx, id.with(0), key, target.min.x, secs, true);
    let y0 = tween(ctx, id.with(1), key, target.min.y, secs, true);
    let x1 = tween(ctx, id.with(2), key, target.max.x, secs, true);
    let y1 = tween(ctx, id.with(3), key, target.max.y, secs, true);
    egui::Rect::from_min_max(egui::pos2(x0, y0), egui::pos2(x1, y1))
}

pub(crate) fn gradient(p: &egui::Painter, r: egui::Rect, a: Color32, b: Color32, horizontal: bool) {
    let mut m = egui::Mesh::default();
    let (tr, bl) = if horizontal { (b, a) } else { (a, b) };
    m.colored_vertex(r.left_top(), a);
    m.colored_vertex(r.right_top(), tr);
    m.colored_vertex(r.right_bottom(), b);
    m.colored_vertex(r.left_bottom(), bl);
    m.add_triangle(0, 1, 2);
    m.add_triangle(0, 2, 3);
    p.add(m);
}

/// Un rectangle aux couleurs de coins `[haut gauche, haut droit, bas droit, bas gauche]`,
/// texturé ou non. Avec `cut`, tout ce qui est sous `cut` s'efface jusqu'au bas,
/// pour que le bandeau se fonde dans un fond transparent.
pub(crate) fn quad(p: &egui::Painter, r: egui::Rect, c: [Color32; 4], tex: Option<(egui::TextureId, egui::Rect)>, cut: Option<f32>) {
    let (id, uv) = tex.unwrap_or((egui::TextureId::default(), egui::Rect::from_min_max(egui::epaint::WHITE_UV, egui::epaint::WHITE_UV)));
    let mut m = egui::Mesh::with_texture(id);
    let mut band = |y0: f32, y1: f32, top: [Color32; 2], bottom: [Color32; 2]| {
        let n = m.vertices.len() as u32;
        let v = |y: f32| egui::lerp(uv.min.y..=uv.max.y, (y - r.min.y) / r.height().max(1.0));
        for (pos, uvp, col) in [
            (egui::pos2(r.min.x, y0), egui::pos2(uv.min.x, v(y0)), top[0]),
            (egui::pos2(r.max.x, y0), egui::pos2(uv.max.x, v(y0)), top[1]),
            (egui::pos2(r.max.x, y1), egui::pos2(uv.max.x, v(y1)), bottom[1]),
            (egui::pos2(r.min.x, y1), egui::pos2(uv.min.x, v(y1)), bottom[0]),
        ] {
            m.vertices.push(egui::epaint::Vertex { pos, uv: uvp, color: col });
        }
        m.add_triangle(n, n + 1, n + 2);
        m.add_triangle(n, n + 2, n + 3);
    };
    match cut {
        Some(y) if y > r.min.y && y < r.max.y => {
            let f = (y - r.min.y) / r.height();
            let mid = [mix(c[0], c[3], f), mix(c[1], c[2], f)];
            band(r.min.y, y, [c[0], c[1]], mid);
            band(y, r.max.y, mid, [Color32::TRANSPARENT; 2]);
        }
        _ => band(r.min.y, r.max.y, [c[0], c[1]], [c[3], c[2]]),
    }
    p.add(m);
}

pub(crate) fn cover_uv(tex: Vec2, r: egui::Rect) -> egui::Rect {
    let (ta, ra) = (tex.x / tex.y.max(1.0), r.width() / r.height().max(1.0));
    if ta > ra {
        let w = ra / ta;
        egui::Rect::from_min_max(egui::pos2((1.0 - w) / 2.0, 0.0), egui::pos2((1.0 + w) / 2.0, 1.0))
    } else {
        let h = ta / ra;
        egui::Rect::from_min_max(egui::pos2(0.0, (1.0 - h) * 0.3), egui::pos2(1.0, (1.0 - h) * 0.3 + h))
    }
}

pub(crate) type Dessin = fn(&egui::Painter, egui::Pos2, Color32);

pub(crate) fn draw_star(p: &egui::Painter, c: egui::Pos2, r: f32, filled: bool, col: Color32) {
    use std::f32::consts::PI;
    let pts: Vec<egui::Pos2> = (0..10)
        .map(|i| {
            let a = -PI / 2.0 + i as f32 * PI / 5.0;
            c + Vec2::new(a.cos(), a.sin()) * if i % 2 == 0 { r } else { r * 0.45 }
        })
        .collect();
    if filled {
        for i in 0..10 {
            p.add(egui::Shape::convex_polygon(vec![c, pts[i], pts[(i + 1) % 10]], col, egui::Stroke::NONE));
        }
    }
    p.add(egui::Shape::closed_line(pts, egui::Stroke::new(1.6, col)));
}

pub(crate) fn draw_refresh(p: &egui::Painter, c: egui::Pos2, col: Color32) {
    draw_refresh_turned(p, c, col, 0.0);
}

pub(crate) const TAU: f32 = std::f32::consts::TAU;
/// Secondes par tour de la flèche « Rescanner ».
pub(crate) const TOUR: f32 = 0.7;
/// Angle après `t` secondes de recherche : départ en douceur, puis vitesse constante.
pub(crate) fn fleche_tourne(t: f32) -> f32 {
    TAU / TOUR * if t < 0.15 { t * t / 0.3 } else { t - 0.075 }
}
/// Recherche finie à l'angle `a` : la flèche ralentit jusqu'à un tour complet (un au moins, même si
/// la recherche n'a pris qu'un instant) et s'arrête droite. Rien une fois arrêtée.
pub(crate) fn fleche_finit(a: f32, t: f32) -> Option<f32> {
    let but = ((a / TAU + 0.2).ceil()).max(1.0) * TAU;
    let duree = 2.0 * (but - a) * TOUR / TAU;
    (t < duree).then(|| but - (but - a) * (1.0 - t / duree).powi(2))
}
pub(crate) fn draw_refresh_turned(p: &egui::Painter, c: egui::Pos2, col: Color32, rot: f32) {
    use std::f32::consts::PI;
    let rad = 8.0;
    let at = |a: f32| c + Vec2::new(a.cos(), a.sin()) * rad;
    let pts: Vec<egui::Pos2> = (0..=24).map(|i| at(rot - PI / 3.0 + i as f32 * (1.5 * PI) / 24.0)).collect();
    let end = *pts.last().unwrap();
    p.add(egui::Shape::line(pts, egui::Stroke::new(2.0, col)));
    let a = rot - PI / 3.0 + 1.5 * PI;
    let tan = Vec2::new(-a.sin(), a.cos());
    let n = Vec2::new(a.cos(), a.sin());
    p.add(egui::Shape::convex_polygon(vec![end + tan * 5.5, end + n * 4.0, end - n * 4.0], col, egui::Stroke::NONE));
}

pub(crate) fn draw_grid(p: &egui::Painter, c: egui::Pos2, col: Color32) {
    for (dx, dy) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        let r = egui::Rect::from_center_size(c + Vec2::new(dx * 5.0, dy * 5.0), Vec2::splat(7.5));
        p.rect_filled(r, 2.0, col);
    }
}

pub(crate) fn draw_person(p: &egui::Painter, c: egui::Pos2, col: Color32) {
    use std::f32::consts::PI;
    let s = egui::Stroke::new(2.0, col);
    p.circle_stroke(c + Vec2::new(0.0, -4.5), 4.2, s);
    let base = c + Vec2::new(0.0, 10.0);
    let pts: Vec<egui::Pos2> = (0..=16).map(|i| base + Vec2::angled(PI + i as f32 * PI / 16.0) * Vec2::new(8.0, 7.0)).collect();
    p.add(egui::Shape::line(pts, s));
}

pub(crate) fn draw_gear(p: &egui::Painter, c: egui::Pos2, col: Color32) {
    use std::f32::consts::{FRAC_PI_2, TAU};
    // Six dents arrondies d'un seul trait, comme le bonhomme du Profil.
    let bord: Vec<egui::Pos2> = (0..96)
        .map(|k| {
            let t = k as f32 * TAU / 96.0;
            c + Vec2::angled(t + FRAC_PI_2) * (8.3 + 1.35 * (1.5 * (6.0 * t).cos()).tanh())
        })
        .collect();
    let trait_ = egui::Stroke::new(2.0, col);
    p.add(egui::Shape::closed_line(bord, trait_));
    p.circle_stroke(c, 3.0, trait_);
}

pub(crate) fn draw_search(p: &egui::Painter, c: egui::Pos2, col: Color32) {
    let s = egui::Stroke::new(1.8, col);
    p.circle_stroke(c + Vec2::new(-1.5, -1.5), 5.0, s);
    p.line_segment([c + Vec2::new(2.2, 2.2), c + Vec2::new(6.0, 6.0)], s);
}

pub(crate) fn draw_tele(p: &egui::Painter, c: egui::Pos2, col: Color32) {
    let s = egui::Stroke::new(2.0, col);
    p.rect_stroke(egui::Rect::from_center_size(c - Vec2::new(0.0, 2.0), Vec2::new(20.0, 14.0)), 3.0, s, egui::StrokeKind::Inside);
    p.line_segment([c + Vec2::new(-5.0, 8.5), c + Vec2::new(5.0, 8.5)], s);
}

pub(crate) fn draw_tri(p: &egui::Painter, c: egui::Pos2, col: Color32) {
    for (y, w) in [(-5.0, 7.0), (0.0, 4.5), (5.0, 2.0)] {
        p.hline(c.x - w..=c.x + w, c.y + y, egui::Stroke::new(2.0, col));
    }
}

pub(crate) fn draw_dice(p: &egui::Painter, c: egui::Pos2, col: Color32) {
    p.rect_stroke(egui::Rect::from_center_size(c, Vec2::splat(15.0)), 3.5, egui::Stroke::new(1.7, col), egui::StrokeKind::Inside);
    for d in [Vec2::new(-3.0, -3.0), Vec2::ZERO, Vec2::new(3.0, 3.0)] {
        p.circle_filled(c + d, 1.5, col);
    }
}

/// Un bouton en pilule avec un dessin à gauche.
pub(crate) fn icon_pill(ui: &mut egui::Ui, dessin: Dessin, label: &str) -> egui::Response {
    let g = ui.painter().layout_no_wrap(label.to_string(), FontId::new(14.0, gras()), Color32::WHITE);
    let (r, resp) = ui.allocate_exact_size(Vec2::new(g.size().x + 52.0, 34.0), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
    let h = fade(ui.ctx(), resp.id.with("survol"), resp.hovered(), 0.12);
    ui.painter().rect_filled(r, 17.0, mix(SURFACE, Color32::from_rgb(0x2a, 0x2d, 0x33), h));
    dessin(ui.painter(), egui::pos2(r.min.x + 22.0, r.center().y), Color32::WHITE);
    ui.painter().galley(egui::pos2(r.min.x + 36.0, r.center().y - g.size().y / 2.0), g, Color32::WHITE);
    resp
}

pub(crate) fn draw_play(p: &egui::Painter, c: egui::Pos2, col: Color32) {
    p.add(egui::Shape::convex_polygon(vec![c + Vec2::new(-4.0, -6.5), c + Vec2::new(6.5, 0.0), c + Vec2::new(-4.0, 6.5)], col, egui::Stroke::NONE));
}

/// Blanc et noir comme le bouton Jouer : lisible sur toute pochette, quelle que soit la couleur choisie.
pub(crate) fn draw_download(p: &egui::Painter, c: egui::Pos2, a: f32) {
    p.circle_filled(c, 28.0, Color32::from_black_alpha((90.0 * a) as u8));
    p.circle_filled(c, 25.0, Color32::WHITE.gamma_multiply(a));
    let s = egui::Stroke::new(3.0, FOND.gamma_multiply(a));
    p.line_segment([c + Vec2::new(0.0, -10.0), c + Vec2::new(0.0, 7.0)], s);
    p.line_segment([c + Vec2::new(-8.0, 0.0), c + Vec2::new(0.0, 8.0)], s);
    p.line_segment([c + Vec2::new(8.0, 0.0), c + Vec2::new(0.0, 8.0)], s);
    p.line_segment([c + Vec2::new(-9.0, 13.0), c + Vec2::new(9.0, 13.0)], s);
}

pub(crate) fn nav_button(ui: &mut egui::Ui, active: Option<bool>, tip: &str) -> (egui::Response, f32) {
    let (r, resp) = ui.allocate_exact_size(Vec2::splat(44.0), Sense::click());
    resp.widget_info(|| match active {
        Some(a) => egui::WidgetInfo::selected(egui::Role::Tab, true, a, tip),
        None => egui::WidgetInfo::labeled(egui::Role::Button, true, tip),
    });
    let active = active == Some(true);
    let h = fade(ui.ctx(), resp.id.with("survol"), resp.hovered() && !active, 0.12);
    if h > 0.0 {
        ui.painter().rect_filled(r, 12.0, Color32::from_white_alpha((20.0 * h) as u8));
    }
    (resp.on_hover_text(tip), h)
}

/// Sans barre de titre, Windows ne donne plus de bords pour redimensionner : on les refait
/// (5 px tout autour). L'appui y est retiré des entrées d'egui (voir `raw_input_hook`), sinon
/// la barre de défilement ou la pochette dessous le recevrait aussi.
pub(crate) fn edge_dir(p: egui::Pos2, r: egui::Rect) -> Option<(egui::ResizeDirection, egui::CursorIcon)> {
    use egui::{CursorIcon as C, ResizeDirection as D};
    let m = 5.0;
    let (w, e, n, s) = (p.x < r.min.x + m, p.x > r.max.x - m, p.y < r.min.y + m, p.y > r.max.y - m);
    Some(match (n, s, w, e) {
        (true, _, true, _) => (D::NorthWest, C::ResizeNwSe),
        (true, _, _, true) => (D::NorthEast, C::ResizeNeSw),
        (_, true, true, _) => (D::SouthWest, C::ResizeNeSw),
        (_, true, _, true) => (D::SouthEast, C::ResizeNwSe),
        (true, ..) => (D::North, C::ResizeVertical),
        (_, true, ..) => (D::South, C::ResizeVertical),
        (_, _, true, _) => (D::West, C::ResizeHorizontal),
        (_, _, _, true) => (D::East, C::ResizeHorizontal),
        _ => return None,
    })
}

/// Réduire, agrandir et fermer, à droite de la barre du haut (Windows, qui n'a plus de barre de titre).
pub(crate) fn window_buttons(ui: &mut egui::Ui, maximized: bool) {
    let ctx = ui.ctx().clone();
    ui.spacing_mut().item_spacing.x = 0.0;
    for (k, tip) in [(2, ln("Fermer", "Close")), (1, if maximized { ln("Restaurer", "Restore") } else { ln("Agrandir", "Maximise") }), (0, ln("Réduire", "Minimise"))] {
        let (r, resp) = ui.allocate_exact_size(Vec2::splat(40.0), Sense::click());
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, tip));
        let h = fade(&ctx, resp.id.with("survol"), resp.hovered(), 0.1);
        let bg = if k == 2 { Color32::from_rgb(0xe8, 0x11, 0x23) } else { Color32::from_white_alpha(28) };
        if h > 0.0 {
            ui.painter().circle_filled(r.center(), 17.0, bg.gamma_multiply(h));
        }
        let (c, p, s) = (r.center(), ui.painter(), egui::Stroke::new(1.4, mix(DOUX, Color32::WHITE, h)));
        match k {
            0 => {
                p.line_segment([c + Vec2::new(-6.0, 0.0), c + Vec2::new(6.0, 0.0)], s);
            }
            1 if maximized => {
                p.rect_stroke(egui::Rect::from_center_size(c + Vec2::new(-1.5, 1.5), Vec2::splat(9.0)), 1.5, s, egui::StrokeKind::Inside);
                p.line_segment([c + Vec2::new(-3.0, -4.5), c + Vec2::new(4.5, -4.5)], s);
                p.line_segment([c + Vec2::new(4.5, -4.5), c + Vec2::new(4.5, 3.0)], s);
            }
            1 => {
                p.rect_stroke(egui::Rect::from_center_size(c, Vec2::splat(11.0)), 1.5, s, egui::StrokeKind::Inside);
            }
            _ => {
                p.line_segment([c + Vec2::splat(-5.5), c + Vec2::splat(5.5)], s);
                p.line_segment([c + Vec2::new(-5.5, 5.5), c + Vec2::new(5.5, -5.5)], s);
            }
        }
        if resp.on_hover_text(tip).clicked() {
            ctx.send_viewport_cmd(match k {
                0 => egui::ViewportCommand::Minimized(true),
                1 => egui::ViewportCommand::Maximized(!maximized),
                _ => egui::ViewportCommand::Close,
            });
        }
    }
    ui.add_space(6.0);
    ui.spacing_mut().item_spacing.x = 10.0;
}

/// Les onglets qui tiennent dans `place`. On garde toujours l'onglet ouvert et « Tout », le dernier.
pub(crate) fn onglets_visibles(largeurs: &[f32], actif: usize, place: f32) -> Vec<bool> {
    let mut garde = vec![true; largeurs.len()];
    let total = |g: &[bool]| largeurs.iter().zip(g).filter(|l| *l.1).map(|l| l.0).sum::<f32>() + if g.contains(&false) { 42.0 } else { 0.0 };
    for k in (0..largeurs.len().saturating_sub(1)).rev() {
        if total(&garde) <= place {
            break;
        }
        garde[k] = k == actif;
    }
    garde
}

pub(crate) fn pill_row(ui: &mut egui::Ui, id: egui::Id, items: &[(&str, Option<usize>)], active: Option<usize>, idle: Color32, role: egui::Role) -> Option<usize> {
    let marge = if role == egui::Role::Tab && items.iter().all(|i| i.1.is_none()) { 11.0 } else { 16.0 };
    let font = FontId::new(14.0, gras());
    let mut cells = vec![];
    for (k, (label, count)) in items.iter().enumerate() {
        let lg = ui.painter().layout_no_wrap(label.to_string(), font.clone(), Color32::PLACEHOLDER);
        let cg = count.map(|c| ui.painter().layout_no_wrap(c.to_string(), FontId::proportional(13.0), Color32::PLACEHOLDER));
        let w = 2.0 * marge + lg.size().x + cg.as_ref().map_or(0.0, |g| 7.0 + g.size().x);
        let (r, resp) = ui.allocate_exact_size(Vec2::new(w, 34.0), Sense::click());
        let on = active == Some(k);
        let name = match count {
            Some(c) => format!("{label}, {c}"),
            None => label.to_string(),
        };
        resp.widget_info(|| egui::WidgetInfo::selected(role, true, on, &name));
        let h = fade(ui.ctx(), id.with(("survol", k)), resp.hovered() && !on, 0.12);
        cells.push((r, resp, lg, cg, h));
    }
    let p = ui.painter();
    for (r, _, _, _, h) in &cells {
        if idle != Color32::TRANSPARENT {
            p.rect_filled(*r, 17.0, idle);
        }
        if *h > 0.0 {
            p.rect_filled(*r, 17.0, Color32::from_white_alpha((30.0 * h) as u8));
        }
    }
    let ind = active.and_then(|a| cells.get(a).map(|c| (a, c.0))).map(|(a, r)| indicator(ui.ctx(), id, a, r, 0.22));
    if let Some(r) = ind {
        p.rect_filled(r, 17.0, Color32::WHITE);
    }
    let mut clicked = None;
    for (k, (r, resp, lg, cg, _)) in cells.into_iter().enumerate() {
        let cov = ind.map_or(0.0, |i| overlap(i, r));
        let x = r.min.x + marge;
        let lw = lg.size().x;
        p.galley(egui::pos2(x, r.center().y - lg.size().y / 2.0), lg, mix(Color32::WHITE, FOND, cov));
        if let Some(g) = cg {
            p.galley(egui::pos2(x + lw + 7.0, r.center().y - g.size().y / 2.0), g, mix(DOUX, GRIS_SUR_BLANC, cov));
        }
        if resp.clicked() {
            clicked = Some(k);
        }
    }
    clicked
}

pub(crate) fn one_line(p: &egui::Painter, text: &str, font: FontId, col: Color32, w: f32) -> std::sync::Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::simple(text.to_string(), font, col, w.max(10.0));
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    p.layout_job(job)
}

pub(crate) fn placeholder(name: &str) -> Color32 {
    let h = name.bytes().fold(7u32, |a, b| a.wrapping_mul(31).wrapping_add(b as u32));
    Color32::from_rgb(40 + (h % 40) as u8, 44 + ((h >> 8) % 40) as u8, 60 + ((h >> 16) % 50) as u8)
}

pub(crate) fn fmt_go(size: u64) -> String {
    let go = size as f64 / 1e9;
    if anglais() { format!("{go:.1} GB") } else { format!("{go:.1} Go").replace('.', ",") }
}

pub(crate) fn cap(s: &str) -> String {
    let mut c = s.chars();
    c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
}

pub(crate) fn section_title(ui: &mut egui::Ui, t: &str, count: Option<usize>) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(t).font(FontId::new(20.0, gras())).color(Color32::WHITE));
        if let Some(n) = count {
            ui.label(RichText::new(n.to_string()).size(16.0).color(DOUX));
        }
    });
}

pub(crate) fn round_image(ui: &egui::Ui, tex: Option<&TextureHandle>, r: egui::Rect, name: &str, a: f32) {
    match tex {
        Some(t) if a >= 1.0 => egui::Image::new(t).corner_radius(r.width() / 2.0).paint_at(ui, r),
        Some(t) => {
            round_image(ui, None, r, name, 1.0);
            egui::Image::new(t).corner_radius(r.width() / 2.0).tint(Color32::WHITE.gamma_multiply(a)).paint_at(ui, r);
        }
        None => {
            let h = name.bytes().fold(7u32, |a, b| a.wrapping_mul(31).wrapping_add(b as u32));
            ui.painter().circle_filled(r.center(), r.width() / 2.0, Color32::from_rgb(50 + (h % 50) as u8, 50 + ((h >> 8) % 40) as u8, 70 + ((h >> 16) % 50) as u8));
            let initial = name.chars().next().unwrap_or('?').to_uppercase().to_string();
            ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, initial, FontId::new(r.width() * 0.45, gras()), Color32::WHITE);
        }
    }
}
