use crate::*;

pub(crate) static LIBRARY_UNREADABLE: AtomicBool = AtomicBool::new(false);

pub(crate) const fn rgb(c: u32) -> Color32 {
    Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, c as u8)
}
/// Les deux premières gardent leur place : ce sont les anciens réglages « violet » et « rose ».
pub(crate) const ACCENTS: [(Color32, &str); 12] = [
    (rgb(0x8b5cf6), "violet"),
    (rgb(0xf43f5e), "rose"),
    (rgb(0xef4444), "rouge"),
    (rgb(0xf97316), "orange"),
    (rgb(0xf59e0b), "ambre"),
    (rgb(0x84cc16), "citron vert"),
    (rgb(0x22c55e), "vert"),
    (rgb(0x14b8a6), "turquoise"),
    (rgb(0x0ea5e9), "bleu ciel"),
    (rgb(0x3b82f6), "bleu"),
    (rgb(0x6366f1), "indigo"),
    (rgb(0xd946ef), "fuchsia"),
];
pub(crate) const ROUGE: Color32 = ACCENTS[1].0;
pub(crate) const FOND: Color32 = Color32::from_rgb(0x0f, 0x10, 0x12);
pub(crate) const SURFACE: Color32 = Color32::from_rgb(0x19, 0x1b, 0x1f);
pub(crate) const DOUX: Color32 = Color32::from_rgb(0xb4, 0xb7, 0xbe);
pub(crate) const GRIS_SUR_BLANC: Color32 = Color32::from_rgb(0x5b, 0x5f, 0x68);
pub(crate) const EN_LIGNE: Color32 = Color32::from_rgb(0x57, 0xcb, 0xde);
/// Ce qui ne marche pas : la même couleur quel que soit l'accent choisi.
pub(crate) const ECHEC: Color32 = Color32::from_rgb(0xfb, 0x92, 0x3c);
pub(crate) const EN_JEU: Color32 = Color32::from_rgb(0x90, 0xd4, 0x4f);
pub(crate) const TEX_W: u32 = 300;
pub(crate) const TEX_H: u32 = 450;

/// Numéros des onglets, gardés dans state.json : ne jamais les changer.
pub(crate) const TOUT: usize = 3;
/// De quoi compter les jeux de chaque onglet.
pub(crate) const NB_ONGLETS: usize = 10;
pub(crate) const PLATEFORMES: [(usize, &str); 9] = [(0, "Steam"), (1, "Epic"), (4, "GOG"), (5, "EA"), (6, "Ubisoft"), (7, "Battle.net"), (8, "Xbox"), (9, "Amazon"), (2, "Autres")];

pub(crate) fn nom_plateforme(n: usize) -> &'static str {
    PLATEFORMES.iter().find(|p| p.0 == n).map_or(ln("Tout", "All"), |p| tr(p.1))
}

/// L'ordre choisi, sans doublon ni numéro inconnu, complété par les plateformes qui manquent.
pub(crate) fn ordre_plateformes(choix: &[usize]) -> Vec<usize> {
    let mut v: Vec<usize> = vec![];
    for n in choix.iter().copied().chain(PLATEFORMES.iter().map(|p| p.0)) {
        if PLATEFORMES.iter().any(|p| p.0 == n) && !v.contains(&n) {
            v.push(n);
        }
    }
    v
}

#[derive(Clone, Copy, PartialEq, Default)]
pub(crate) enum Store {
    #[default]
    Steam,
    Epic,
    Gog,
    Ea,
    Ubisoft,
    BattleNet,
    Xbox,
    Amazon,
    Other,
}

#[derive(Clone, Copy, PartialEq)]
#[repr(u8)]
pub(crate) enum Filter {
    All,
    Installed,
    Fav,
    Hidden,
    /// À installer seulement.
    Distant,
}

#[derive(Clone, Copy)]
pub(crate) enum Act {
    Play,
    Fav,
    Hide,
    Folder,
    StorePage,
    Uninstall,
    Cover,
    /// Un autre jeu au hasard (bandeau).
    Autre,
    CoverReset,
    /// Ajouter à la collection de ce numéro, ou l'en retirer.
    Ranger(usize),
    NouvelleCollection,
}

pub(crate) fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}
pub(crate) fn fmt_time(min: u32) -> String {
    match min {
        0..=59 => format!("{min} min"),
        60..=599 => lf!("{},{} h", "{}.{} h", min / 60, min % 60 / 6),
        _ => format!("{} h", (min + 30) / 60),
    }
}
pub(crate) fn days_between(now: u64, t: u64, offset: i64) -> u64 {
    let day = |x: u64| (x as i64 + offset).div_euclid(86_400);
    (day(now) - day(t)).max(0) as u64
}
pub(crate) fn fmt_ago(t: u64) -> String {
    match days_between(now(), t, plat::local_offset()) {
        0 => ln("aujourd'hui", "today").into(),
        1 => ln("hier", "yesterday").into(),
        d @ 2..=59 => lf!("il y a {d} jours", "{d} days ago"),
        d @ 60..=729 => lf!("il y a {} mois", "{} months ago", d / 30),
        d => lf!("il y a {} ans", "{} years ago", d / 365),
    }
}

#[derive(Clone)]
pub(crate) enum Src {
    File(PathBuf),
    Dir(PathBuf),
    Cache(PathBuf, String, &'static str),
    /// Une adresse d'image à lire dans une réponse JSON : (adresse, chemin dans le JSON, nom en cache).
    /// « ?Poster » : l'image du catalogue Microsoft qui a ce rôle.
    Json(String, &'static str, String),
    Url(String, String),
}

#[derive(Clone, Default)]
pub(crate) struct Game {
    pub(crate) id: String,
    pub(crate) name: String,
    pub(crate) store: Store,
    pub(crate) installed: bool,
    pub(crate) update: bool,
    /// Numéro de la version installée, vide si la boutique ne le dit pas.
    pub(crate) version: String,
    /// Premier téléchargement pas fini : le jeu n'est pas encore jouable.
    pub(crate) downloading: bool,
    pub(crate) launch_url: String,
    pub(crate) install_url: String,
    pub(crate) covers: Vec<Src>,
    pub(crate) hero: Vec<Src>,
    pub(crate) logo: Vec<Src>,
    /// La grande image en plus fin, pour le plein cadre. Souvent vide.
    pub(crate) affiche: Vec<Src>,
    pub(crate) last_played: u64,
    pub(crate) playtime: u32,
    pub(crate) dir: Option<PathBuf>,
    pub(crate) size: u64,
}

impl Game {
    pub(crate) fn group(&self) -> usize {
        match self.store {
            Store::Steam => 0,
            Store::Epic => 1,
            Store::Other => 2,
            Store::Gog => 4,
            Store::Ea => 5,
            Store::Ubisoft => 6,
            Store::BattleNet => 7,
            Store::Xbox => 8,
            Store::Amazon => 9,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(default)]
pub(crate) struct Collection {
    pub(crate) nom: String,
    pub(crate) jeux: HashSet<String>,
}

#[derive(Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct State {
    pub(crate) favs: HashSet<String>,
    pub(crate) last: HashMap<String, u64>,
    pub(crate) accent: usize,
    /// Couleur choisie dans la roue (« Autre »), prioritaire sur `accent`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) couleur: Option<[u8; 3]>,
    pub(crate) card_w: f32,
    /// Classique, éventail, scène, collage ou bibliothèque.
    pub(crate) disposition: usize,
    /// Sections repliées dans la liste de la bibliothèque.
    pub(crate) plis: HashSet<usize>,
    pub(crate) page: usize,
    pub(crate) tab: usize,
    pub(crate) sort: usize,
    pub(crate) hidden: HashSet<String>,
    pub(crate) on_launch: usize,
    pub(crate) win: Option<[f32; 2]>,
    pub(crate) maximized: bool,
    pub(crate) custom: Vec<(String, String)>,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub(crate) api_key: String,
    /// `None` : comme le système. Nouvelle clé (avant : « motion », qui valait « comme le
    /// système » par défaut) pour que tout le monde reparte sur Douces.
    #[serde(rename = "animations")]
    pub(crate) motion: Option<usize>,
    pub(crate) effects: bool,
    /// 0 : presque opaque, 1 : très transparent.
    pub(crate) transparence: f32,
    /// Ordre des plateformes (onglets et blocs de « Tout »).
    pub(crate) plateformes: Vec<usize>,
    pub(crate) plateformes_cachees: HashSet<usize>,
    /// « Tout » : une seule liste au lieu d'un bloc par plateforme.
    pub(crate) melange: bool,
    pub(crate) amis_epingles: HashSet<u64>,
    /// Statut des amis sans clé, lu sur leur page publique Steam.
    pub(crate) amis_statut: bool,
    pub(crate) amis_annonce: bool,
    /// Aussi par une notification de Windows quand Vrac est réduit.
    pub(crate) amis_windows: bool,
    pub(crate) nouvelle_version: bool,
    /// L'installer sans rien demander.
    pub(crate) maj_auto: bool,
    /// Version dont on a déjà dit « Plus tard ».
    #[serde(skip_serializing_if = "String::is_empty")]
    pub(crate) version_ignoree: String,
    pub(crate) collections: Vec<Collection>,
    /// Compter le temps de jeu des jeux hors Steam lancés depuis Vrac.
    pub(crate) compter: bool,
    /// Ouvrir Vrac directement en plein écran manette.
    pub(crate) grand_au_demarrage: bool,
    pub(crate) maj_annonce: bool,
    /// `None` : la langue du système. 0 : français, 1 : anglais.
    pub(crate) langue: Option<usize>,
    /// Dernière version de Vrac dont les nouveautés ont été vues.
    pub(crate) version_vue: String,
    /// Version de chaque jeu au dernier passage, jeux mis à jour depuis (et quand), mises à jour en attente déjà dites.
    pub(crate) versions: HashMap<String, String>,
    pub(crate) maj: HashMap<String, u64>,
    pub(crate) maj_attente: HashSet<String>,
}
impl Default for State {
    fn default() -> Self {
        State { favs: HashSet::new(), last: HashMap::new(), accent: 0, couleur: None, card_w: 170.0, disposition: 0, plis: HashSet::new(), page: 0, tab: 0, sort: 2, hidden: HashSet::new(), on_launch: 0, win: None, maximized: false, custom: vec![], api_key: String::new(), motion: Some(0), effects: true, transparence: 0.5, plateformes: ordre_plateformes(&[]), plateformes_cachees: HashSet::new(), melange: false, amis_epingles: HashSet::new(), amis_statut: true, amis_annonce: true, amis_windows: true, nouvelle_version: true, maj_auto: false, version_ignoree: String::new(), collections: vec![], compter: true, grand_au_demarrage: false, maj_annonce: true, langue: None, version_vue: String::new(), versions: HashMap::new(), maj: HashMap::new(), maj_attente: HashSet::new() }
    }
}
pub(crate) fn state_path() -> PathBuf {
    plat::config_dir().join("state.json")
}
pub(crate) fn load_state() -> State {
    load_state_from(&state_path())
}
/// Fichier abîmé : on le met de côté (`.abime`) et on repart de la dernière copie saine (`.bak`).
pub(crate) fn load_state_from(p: &Path) -> State {
    let lis = |p: &Path| fs::read(p).ok().and_then(|s| serde_json::from_slice::<State>(&s).ok());
    let bak = p.with_extension("json.bak");
    if let Some(s) = lis(p) {
        let _ = fs::copy(p, &bak);
        return s;
    }
    if p.exists() {
        let _ = fs::rename(p, p.with_extension("json.abime"));
    }
    lis(&bak).unwrap_or_default()
}
pub(crate) fn save_state(s: &State) {
    let p = state_path();
    let _ = fs::create_dir_all(p.parent().unwrap());
    let tmp = p.with_extension("json.tmp");
    if fs::write(&tmp, serde_json::to_string(s).unwrap_or_default()).is_ok() {
        let _ = fs::rename(&tmp, &p);
    }
}
