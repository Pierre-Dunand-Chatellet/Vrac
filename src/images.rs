use crate::*;

pub(crate) fn fetch(url: &str, to: &Path) -> bool {
    let ok = plat::quiet(Command::new(plat::curl()).args(["-s", "-f", "-L", "-m", "15", "-o"]).arg(to).arg(url)).status().is_ok_and(|s| s.success());
    if !ok || fs::metadata(to).map(|m| m.len()).unwrap_or(0) < 1000 {
        let _ = fs::remove_file(to);
        return false;
    }
    true
}

pub(crate) fn open_image(p: &Path) -> Option<image::DynamicImage> {
    image::ImageReader::open(p).ok()?.with_guessed_format().ok()?.decode().ok()
}

pub(crate) fn resolve(src: &Src, cache: &Path) -> Option<image::DynamicImage> {
    match src {
        Src::File(p) => open_image(p),
        Src::Dir(d) => open_image(&folder_image(d)?),
        Src::Cache(root, id, name) => open_image(&cache_file(root, id, name)?),
        Src::Url(u, name) => {
            let f = cache.join(name);
            if !f.exists() && !fetch(u, &f) {
                return None;
            }
            let img = open_image(&f);
            if img.is_none() {
                let _ = fs::remove_file(&f);
            }
            img
        }
        Src::Json(u, chemin, name) => {
            if cache.join(name).exists() {
                return resolve(&Src::Url(String::new(), name.clone()), cache);
            }
            let v: serde_json::Value = serde_json::from_str(&curl_get(u).ok()?).ok()?;
            let image = match chemin.strip_prefix('?') {
                Some(role) => image_microsoft(&v, role)?,
                None => v.pointer(chemin)?.as_str().filter(|i| i.starts_with("https://"))?.to_string(),
            };
            resolve(&Src::Url(image, name.clone()), cache)
        }
    }
}

/// Le catalogue de Microsoft donne une liste d'images sans ordre fixe, chacune avec son rôle.
pub(crate) fn image_microsoft(v: &serde_json::Value, role: &str) -> Option<String> {
    let images = v.pointer("/Products/0/LocalizedProperties/0/Images")?.as_array()?;
    let uri = images.iter().find(|i| i["ImagePurpose"] == role)?["Uri"].as_str()?;
    uri.starts_with("//").then(|| format!("https:{uri}?w=1920"))
}

pub(crate) fn fit(img: image::DynamicImage, crop: bool, k: u32) -> image::RgbaImage {
    let (tw, th) = (TEX_W * k, TEX_H * k);
    let f = image::imageops::FilterType::Triangle;
    let r = img.width() as f32 / img.height().max(1) as f32;
    if crop || (0.55..=0.8).contains(&r) {
        return img.resize_to_fill(tw, th, f).to_rgba8();
    }
    let h = img.resize(tw, th, f).to_rgba8();
    // image trop large ou trop haute : les bandes vides sont remplies par la même image, floutée et assombrie
    let fond = image::imageops::blur(&img.resize_to_fill(TEX_W / 8, TEX_H / 8, f).to_rgba8(), 1.5);
    let mut c = image::imageops::resize(&fond, tw, th, f);
    for p in c.pixels_mut() {
        for k in 0..3 {
            p[k] = (p[k] as u16 * 45 / 100) as u8;
        }
        p[3] = 255;
    }
    image::imageops::overlay(&mut c, &h, ((tw - h.width()) / 2) as i64, ((th - h.height()) / 2) as i64);
    c
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Kind {
    Cover,
    /// La pochette en 600 × 900, pour l'éventail et la scène.
    Grande,
    Hero,
    /// La même en deux fois plus fin, pour remplir la fenêtre.
    Affiche,
    /// L'image large, réduite pour le collage.
    Bande,
    Logo,
    Avatar,
}

pub(crate) struct Job {
    pub(crate) key: String,
    pub(crate) srcs: Vec<Src>,
    pub(crate) fallback: Vec<Src>,
    pub(crate) kind: Kind,
}

pub(crate) fn is_hero(s: &Src) -> bool {
    matches!(s, Src::Url(_, n) if n.contains("hero")) || matches!(s, Src::Cache(_, _, n) if n.contains("hero"))
}

pub(crate) fn color_image(img: image::RgbaImage) -> ColorImage {
    ColorImage::from_rgba_unmultiplied([img.width() as usize, img.height() as usize], img.as_raw())
}

pub(crate) fn blurred(img: image::DynamicImage) -> image::RgbaImage {
    let f = image::imageops::FilterType::Triangle;
    let small = image::imageops::blur(&img.resize_to_fill(64, 32, f).to_rgba8(), 1.6);
    image::imageops::resize(&small, 1024, 512, f)
}

pub(crate) fn process(job: &Job, cache: &Path) -> Option<ColorImage> {
    let f = image::imageops::FilterType::Triangle;
    if let Some((img, src)) = job.srcs.iter().find_map(|s| resolve(s, cache).map(|i| (i, s))) {
        let shrink = |img: image::DynamicImage, w: u32, h: u32| if img.width() > w || img.height() > h { img.resize(w, h, f) } else { img };
        return Some(match job.kind {
            Kind::Cover => color_image(fit(img, is_hero(src), 1)),
            Kind::Grande => color_image(fit(img, is_hero(src), 2)),
            Kind::Bande => color_image(shrink(img, 900, 900).to_rgba8()),
            Kind::Affiche => color_image(shrink(img, 3840, 2160).to_rgba8()),
            Kind::Hero => color_image(shrink(img, 1920, 1920).to_rgba8()),
            Kind::Logo => color_image(shrink(img, 960, 480).to_rgba8()),
            Kind::Avatar => color_image(img.resize_to_fill(64, 64, f).to_rgba8()),
        });
    }
    let img = job.fallback.iter().find_map(|s| resolve(s, cache))?;
    Some(color_image(blurred(img)))
}

pub(crate) fn spawn_loader(ctx: egui::Context) -> (mpsc::Sender<Job>, mpsc::Receiver<(String, Option<ColorImage>)>) {
    let cache = plat::cache_dir().join("covers");
    let _ = fs::create_dir_all(&cache);
    let (job_tx, job_rx) = mpsc::channel::<Job>();
    let job_rx = Arc::new(Mutex::new(job_rx));
    let (tx, rx) = mpsc::channel();
    for _ in 0..4 {
        let (tx, ctx, cache, job_rx) = (tx.clone(), ctx.clone(), cache.clone(), job_rx.clone());
        std::thread::spawn(move || loop {
            let job = job_rx.lock().unwrap().recv();
            let Ok(job) = job else { return };
            let ci = process(&job, &cache);
            if tx.send((job.key, ci)).is_err() {
                return;
            }
            ctx.request_repaint();
        });
    }
    (job_tx, rx)
}
