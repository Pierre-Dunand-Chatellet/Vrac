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
pub(crate) const BARRE: Color32 = Color32::from_rgb(0x0a, 0x0b, 0x0d);
pub(crate) const GRIS_SUR_BLANC: Color32 = Color32::from_rgb(0x5b, 0x5f, 0x68);
pub(crate) const EN_LIGNE: Color32 = Color32::from_rgb(0x57, 0xcb, 0xde);
pub(crate) const EN_JEU: Color32 = Color32::from_rgb(0x90, 0xd4, 0x4f);
pub(crate) const TEX_W: u32 = 200;
pub(crate) const TEX_H: u32 = 300;

#[derive(Clone, Copy, PartialEq, Default)]
pub(crate) enum Store {
    #[default]
    Steam,
    Epic,
    Other,
}

#[derive(Clone, Copy, PartialEq)]
#[repr(u8)]
pub(crate) enum Filter {
    All,
    Installed,
    Fav,
    Hidden,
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
    CoverReset,
}

pub(crate) fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}
pub(crate) fn fmt_time(min: u32) -> String {
    match min {
        0..=59 => format!("{min} min"),
        60..=599 => format!("{},{} h", min / 60, min % 60 / 6),
        _ => format!("{} h", (min + 30) / 60),
    }
}
pub(crate) fn days_between(now: u64, t: u64, offset: i64) -> u64 {
    let day = |x: u64| (x as i64 + offset).div_euclid(86_400);
    (day(now) - day(t)).max(0) as u64
}
pub(crate) fn fmt_ago(t: u64) -> String {
    match days_between(now(), t, plat::local_offset()) {
        0 => "aujourd'hui".into(),
        1 => "hier".into(),
        d @ 2..=59 => format!("il y a {d} jours"),
        d @ 60..=729 => format!("il y a {} mois", d / 30),
        d => format!("il y a {} ans", d / 365),
    }
}

#[derive(Clone)]
pub(crate) enum Src {
    File(PathBuf),
    Dir(PathBuf),
    Cache(PathBuf, String, &'static str),
    Url(String, String),
}

#[derive(Clone, Default)]
pub(crate) struct Game {
    pub(crate) id: String,
    pub(crate) name: String,
    pub(crate) store: Store,
    pub(crate) installed: bool,
    pub(crate) update: bool,
    pub(crate) launch_url: String,
    pub(crate) install_url: String,
    pub(crate) covers: Vec<Src>,
    pub(crate) hero: Vec<Src>,
    pub(crate) logo: Vec<Src>,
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
        }
    }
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
}
impl Default for State {
    fn default() -> Self {
        State { favs: HashSet::new(), last: HashMap::new(), accent: 0, couleur: None, card_w: 170.0, page: 0, tab: 0, sort: 2, hidden: HashSet::new(), on_launch: 0, win: None, maximized: false, custom: vec![], api_key: String::new(), motion: Some(0), effects: true, transparence: 0.5 }
    }
}
pub(crate) fn state_path() -> PathBuf {
    plat::config_dir().join("state.json")
}
pub(crate) fn load_state() -> State {
    fs::read_to_string(state_path()).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
}
pub(crate) fn save_state(s: &State) {
    let p = state_path();
    let _ = fs::create_dir_all(p.parent().unwrap());
    let tmp = p.with_extension("json.tmp");
    if fs::write(&tmp, serde_json::to_string(s).unwrap_or_default()).is_ok() {
        let _ = fs::rename(&tmp, &p);
    }
}
