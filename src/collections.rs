//! Collections : des groupes de jeux faits à la main, toutes plateformes mélangées.
use crate::*;

/// Fenêtre « Nouvelle collection » : le nom en cours de frappe, et le jeu à y mettre.
pub(crate) struct Creation {
    pub(crate) nom: String,
    pub(crate) jeu: Option<String>,
}

pub(crate) fn nom_libre(collections: &[Collection], nom: &str) -> bool {
    let n = plie(nom);
    !n.is_empty() && !collections.iter().any(|c| plie(&c.nom) == n)
}

impl App {
    /// Nombre de jeux visibles dans une collection : ceux masqués ou plus présents ne comptent pas.
    fn taille_collection(&self, c: &Collection) -> usize {
        self.games.iter().filter(|g| c.jeux.contains(&g.id) && !self.st.hidden.contains(&g.id) && !self.st.plateformes_cachees.contains(&g.group())).count()
    }

    /// La rangée de pilules sous les filtres. Vrai si le choix a changé.
    pub(crate) fn rangee_collections(&mut self, ui: &mut egui::Ui) -> bool {
        let noms: Vec<(String, usize)> = self.st.collections.iter().map(|c| (c.nom.clone(), self.taille_collection(c))).collect();
        let items: Vec<(&str, Option<usize>)> = std::iter::once((ln("Toutes", "All"), None)).chain(noms.iter().map(|(n, k)| (n.as_str(), Some(*k)))).collect();
        let on = self.collection.as_ref().map_or(0, |c| noms.iter().position(|n| n.0 == *c).map_or(0, |k| k + 1));
        let mut change = false;
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(8.0, 8.0);
            let g = ui.painter().layout_no_wrap("Collections".into(), FontId::new(15.0, gras()), DOUX);
            let (r, _) = ui.allocate_exact_size(Vec2::new(g.size().x + 4.0, 34.0), Sense::hover());
            ui.painter().galley(egui::pos2(r.min.x, r.center().y - g.size().y / 2.0), g, DOUX);
            if let Some(k) = pill_row(ui, egui::Id::unique("collections"), &items, Some(on), Color32::TRANSPARENT, egui::Role::RadioButton) {
                self.collection = k.checked_sub(1).map(|k| noms[k].0.clone());
                // Une collection mélange les plateformes : on la montre en entier.
                self.st.tab = TOUT;
                self.sel = None;
                change = true;
            }
        });
        change
    }

    /// La partie des Réglages : renommer, supprimer. Vrai s'il faut enregistrer.
    pub(crate) fn regle_collections(&mut self, ui: &mut egui::Ui) -> bool {
        ui.label(RichText::new(ln("Clic droit sur un jeu > Collections pour l'y ranger. Supprimer une collection ne touche pas aux jeux.", "Right-click a game > Collections to add it to one. Deleting a collection doesn't touch the games.")).color(DOUX));
        ui.add_space(4.0);
        let (mut change, mut retire) = (false, None);
        for i in 0..self.st.collections.len() {
            let n = self.taille_collection(&self.st.collections[i]);
            ui.horizontal(|ui| {
                let ancien = self.st.collections[i].nom.clone();
                let id = egui::Id::unique(("collection", i));
                let mut nom = ui.data(|d| d.get_temp::<String>(id)).unwrap_or_else(|| ancien.clone());
                let r = ui.add(egui::TextEdit::singleline(&mut nom).desired_width(220.0).char_limit(40));
                r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, lf!("Nom de la collection {ancien}", "Name of the collection {ancien}")));
                if r.lost_focus() {
                    let autres: Vec<Collection> = self.st.collections.iter().enumerate().filter(|(k, _)| *k != i).map(|(_, c)| c.clone()).collect();
                    if nom.trim() != ancien && nom_libre(&autres, &nom) {
                        self.st.collections[i].nom = nom.trim().to_string();
                        if self.collection.as_ref() == Some(&ancien) {
                            self.collection = Some(nom.trim().to_string());
                        }
                        change = true;
                    }
                    ui.data_mut(|d| d.remove::<String>(id));
                } else if r.changed() {
                    ui.data_mut(|d| d.insert_temp(id, nom));
                }
                ui.label(RichText::new(format!("{n} {}", if n > 1 || (n == 0 && anglais()) { ln("jeux", "games") } else { ln("jeu", "game") })).color(DOUX));
                if ui.button(ln("Supprimer", "Delete")).clicked() {
                    retire = Some(i);
                }
            });
        }
        if let Some(i) = retire {
            let c = self.st.collections.remove(i);
            if self.collection.as_ref() == Some(&c.nom) {
                self.collection = None;
            }
            change = true;
        }
        change
    }

    /// Le sous-menu du clic droit.
    pub(crate) fn menu_collections(&self, ui: &mut egui::Ui, id: &str) -> Option<Act> {
        let mut act = None;
        ui.menu_button("Collections", |ui| {
            for (k, c) in self.st.collections.iter().enumerate() {
                let mut on = c.jeux.contains(id);
                if ui.checkbox(&mut on, &c.nom).changed() {
                    act = Some(Act::Ranger(k));
                    ui.close();
                }
            }
            if !self.st.collections.is_empty() {
                ui.separator();
            }
            if ui.button(ln("Nouvelle collection…", "New collection…")).clicked() {
                act = Some(Act::NouvelleCollection);
                ui.close();
            }
        });
        act
    }

    /// La fenêtre qui demande le nom. Vrai s'il faut enregistrer.
    pub(crate) fn fenetre_creation(&mut self, ctx: &egui::Context) -> bool {
        let Some(mut c) = self.creation.take() else { return false };
        let (mut cree, mut ferme) = (false, false);
        let libre = nom_libre(&self.st.collections, &c.nom);
        let cadre = egui::Frame::popup(&ctx.global_style()).inner_margin(20.0).corner_radius(14.0);
        let r = egui::Modal::new(egui::Id::unique("creation")).frame(cadre).show(ctx, |ui| {
            ui.set_width(320.0);
            ui.label(RichText::new(ln("Nouvelle collection", "New collection")).font(FontId::new(20.0, gras())).color(Color32::WHITE));
            ui.add_space(8.0);
            let r = ui.add(egui::TextEdit::singleline(&mut c.nom).hint_text(ln("Avec les potes, À finir…", "With friends, To finish…")).desired_width(f32::INFINITY).char_limit(40).background_color(FOND).margin(egui::Margin::symmetric(10, 8)));
            r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, ln("Nom de la collection", "Collection name")));
            let entree = r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            if !entree {
                r.request_focus();
            }
            if !libre && !plie(&c.nom).is_empty() {
                ui.label(RichText::new(ln("Ce nom est déjà pris.", "That name is already taken.")).color(DOUX));
            }
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                cree = (ui.add_enabled(libre, egui::Button::new(ln("Créer", "Create"))).clicked() || entree) && libre;
                ferme = ui.button(ln("Annuler", "Cancel")).clicked();
            });
        });
        if cree {
            let nom = c.nom.trim().to_string();
            self.dit(None, lf!("Collection « {nom} » créée", "Collection “{nom}” created"), if c.jeu.is_some() { ln("Le jeu y est rangé.", "The game is in it.") } else { ln("Clic droit sur un jeu pour l'y ranger.", "Right-click a game to add it.") });
            self.st.collections.push(Collection { nom, jeux: c.jeu.into_iter().collect() });
            return true;
        }
        if !ferme && !r.should_close() {
            self.creation = Some(c);
        }
        false
    }
}
