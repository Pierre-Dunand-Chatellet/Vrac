#![cfg_attr(windows, windows_subsystem = "windows")]
mod amis;
mod app;
mod cartes;
mod dessin;
mod epic;
mod images;
mod jeux;
mod modele;
mod pages;
mod plat;
mod steam;
mod vue_amis;
#[cfg(test)]
mod tests;

use amis::*;
use app::*;
use dessin::*;
use epic::*;
use images::*;
use jeux::*;
use modele::*;
use steam::*;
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
    plat::reprend_lanceur();
    let st = load_state();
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
    if let Ok(img) = image::load_from_memory(include_bytes!("../assets/icon256.png")) {
        let rgba = img.to_rgba8();
        viewport = viewport.with_icon(egui::IconData { width: rgba.width(), height: rgba.height(), rgba: rgba.into_raw() });
    }
    #[cfg(target_os = "macos")]
    let opts = eframe::NativeOptions { viewport, renderer: eframe::Renderer::Wgpu, ..Default::default() };
    #[cfg(not(target_os = "macos"))]
    let opts = eframe::NativeOptions { viewport, ..Default::default() };
    eframe::run_native("Vrac", opts, Box::new(|cc| Ok(Box::new(App::new(cc)))))
}
