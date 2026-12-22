//! Jeux mis à jour depuis le dernier passage dans Vrac, et mises à jour qui attendent.
use crate::*;

/// Au-delà, « Mis à jour » n'est plus une nouvelle.
const DUREE: u64 = 14 * 86400;

/// Compare les versions installées à celles du dernier passage.
/// Renvoie les noms (mis à jour depuis, nouvelle mise à jour en attente).
pub(crate) fn note_versions(st: &mut State, games: &[Game], quand: u64) -> (Vec<String>, Vec<String>) {
    let (mut faites, mut attente) = (vec![], vec![]);
    for g in games {
        if !g.installed {
            // Désinstallé : une réinstallation ne sera pas prise pour une mise à jour.
            st.versions.remove(&g.id);
            st.maj.remove(&g.id);
            st.maj_attente.remove(&g.id);
            continue;
        }
        let masque = st.hidden.contains(&g.id);
        if g.update {
            if st.maj_attente.insert(g.id.clone()) && !masque {
                attente.push(g.name.clone());
            }
            continue;
        }
        st.maj_attente.remove(&g.id);
        if g.version.is_empty() {
            continue;
        }
        let avant = st.versions.insert(g.id.clone(), g.version.clone());
        if avant.is_some_and(|v| v != g.version) {
            st.maj.insert(g.id.clone(), quand);
            if !masque {
                faites.push(g.name.clone());
            }
        }
    }
    st.maj.retain(|_, t| quand.saturating_sub(*t) < DUREE);
    faites.sort();
    attente.sort();
    (faites, attente)
}

/// « Apex Legends, Steep et 3 autres ».
pub(crate) fn enumere(noms: &[String]) -> String {
    match noms {
        [] => String::new(),
        [a] => a.clone(),
        [a, b] => format!("{a} et {b}"),
        [a, b, c] => format!("{a}, {b} et {c}"),
        [a, b, r @ ..] => format!("{a}, {b} et {} autres", r.len()),
    }
}

impl App {
    /// Mis à jour depuis la dernière partie : l'étiquette disparaît dès qu'on relance le jeu.
    pub(crate) fn mis_a_jour(&self, g: &Game) -> bool {
        self.st.maj.get(&g.id).is_some_and(|&t| t > self.last(g))
    }

    pub(crate) fn annonce_versions(&mut self) {
        let avant = (self.st.versions.clone(), self.st.maj.clone(), self.st.maj_attente.clone());
        let (faites, attente) = note_versions(&mut self.st, &self.games, now());
        if avant != (self.st.versions.clone(), self.st.maj.clone(), self.st.maj_attente.clone()) {
            save_state(&self.st);
        }
        if self.st.maj_annonce {
            if !faites.is_empty() {
                self.notifs.push_back(format!("Mis à jour : {}", enumere(&faites)));
            }
            if !attente.is_empty() {
                self.notifs.push_back(format!("Mise à jour en attente : {}", enumere(&attente)));
            }
        }
    }
}
