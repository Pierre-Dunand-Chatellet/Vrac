#![cfg_attr(windows, windows_subsystem = "windows")]
mod amis;
mod app;
mod bibliotheque;
mod boutiques;
mod cartes;
mod collections;
mod dessin;
mod epic;
mod grand;
mod historique;
#[cfg(feature = "essais")]
mod essais;
mod images;
mod jeux;
mod langue;
mod maj;
mod manette;
mod messages;
mod modele;
#[cfg(windows)]
mod notif;
mod nouveautes;
mod pages;
mod plat;
mod recherche;
mod steam;
mod temps;
mod version;
mod vitrine;
mod vue_amis;
#[cfg(test)]
mod tests;

use amis::*;
use app::*;
use boutiques::*;
use collections::*;
use dessin::*;
use epic::*;
use historique::*;
use images::*;
use jeux::*;
use langue::*;
use maj::*;
use manette::*;
use messages::*;
use modele::*;
use pages::*;
use recherche::*;
use steam::*;
use temps::*;
use version::*;
use vitrine::*;
use eframe::egui::{self, Align, Color32, ColorImage, FontId, Layout, RichText, Sense, TextureHandle, Vec2};
use serde::{Deserialize, Serialize};
use std::{
    collections::{HashMap, HashSet},
    fs,
    path::{Path, PathBuf},
    process::Command,
    sync::{
        atomic::{AtomicBool, AtomicU8, AtomicUsize, Ordering::Relaxed},
        mpsc, Arc, Mutex,
    },
    time::{SystemTime, UNIX_EPOCH},
};

fn main() -> eframe::Result {
    let args: Vec<std::ffi::OsString> = std::env::args_os().skip(1).collect();
    if let [quoi, id, cible] = args.as_slice() {
        if quoi == "--suivi" {
            suivi(&id.to_string_lossy(), Path::new(cible));
            return Ok(());
        }
    }
    // La nouvelle version se présente avant de remplacer l'ancienne : voir maj.rs.
    if args.first().is_some_and(|a| a == "--version") {
        use std::io::Write;
        let _ = writeln!(std::io::stdout(), "{}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    plat::reprend_zip();
    plat::reprend_lanceur();
    // Gardé jusqu'à la fin : une deuxième fenêtre écraserait les réglages de la première.
    let seul = if args.first().is_some_and(|a| a == RELANCE) {
        // L'ancienne version est en train de se fermer.
        (0..100).find_map(|_| plat::verrou("").or_else(|| {
            std::thread::sleep(std::time::Duration::from_millis(100));
            None
        }))
    } else {
        plat::seule_instance()
    };
    let Some(_seul) = seul else { return Ok(()) };
    au_demarrage();
    // Avant de lire les réglages : sans eux, c'est une première installation, sans nouveautés à raconter.
    let deja_installe = state_path().exists() || state_path().with_extension("json.bak").exists();
    let st = load_state();
    applique_langue(st.langue);
    let [w, h] = st.win.unwrap_or([1100.0, 720.0]);
    // Windows : 140 px de plus pour les boutons ─ ☐ ✕ de la barre du haut, sinon la recherche recouvre les onglets.
    let min_w = if cfg!(windows) { 1000.0 } else { 860.0 };
    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([w.clamp(min_w, 6000.0), h.clamp(420.0, 4000.0)])
        .with_min_inner_size([min_w, 420.0])
        .with_maximized(st.maximized)
        .with_title("Vrac")
        // Windows : pas de barre de titre du système, les boutons sont dans la barre du haut de l'appli.
        .with_decorations(!cfg!(windows))
        // Toujours transparente : le réglage « Effets visuels » s'applique sans redémarrer.
        .with_transparent(true);
    // « x,y » : ouvre la fenêtre à cet endroit, sans la mettre au premier plan (essais sur un autre écran).
    if let Some((x, y)) = std::env::var("VRAC_FENETRE").ok().and_then(|v| v.split_once(',').and_then(|(x, y)| Some((x.parse().ok()?, y.parse().ok()?)))) {
        viewport = viewport.with_position([x, y]).with_active(false).with_maximized(false);
    }
    if let Ok(img) = image::load_from_memory(include_bytes!("../assets/icon256.png")) {
        let rgba = img.to_rgba8();
        viewport = viewport.with_icon(egui::IconData { width: rgba.width(), height: rgba.height(), rgba: rgba.into_raw() });
    }
    #[cfg(target_os = "macos")]
    let opts = eframe::NativeOptions { viewport, renderer: eframe::Renderer::Wgpu, ..Default::default() };
    #[cfg(not(target_os = "macos"))]
    let opts = eframe::NativeOptions { viewport, ..Default::default() };
    eframe::run_native("Vrac", opts, Box::new(|cc| Ok(Box::new(App::new(cc, deja_installe)))))
}
