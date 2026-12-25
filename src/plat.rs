use std::{
    path::{Path, PathBuf},
    process::Command,
};

use crate::langue::ln;
#[cfg(windows)]
use std::os::windows::process::CommandExt;

pub const OS: &str = if cfg!(windows) {
    "Windows"
} else if cfg!(target_os = "macos") {
    "macOS"
} else {
    "Linux"
};

/// Le code de la langue du système : « fr-FR », « en_US.UTF-8 »… Vide si on ne sait pas.
pub fn langue() -> String {
    #[cfg(windows)]
    {
        #[link(name = "kernel32")]
        extern "system" {
            fn GetUserDefaultUILanguage() -> u16;
        }
        // Les dix premiers bits sont la langue, le reste le pays : 0x0c, le français.
        if unsafe { GetUserDefaultUILanguage() } & 0x3ff == 0x0c { "fr" } else { "en" }.to_string()
    }
    #[cfg(target_os = "macos")]
    {
        // « ( "fr-FR", "en-US" ) » : la première est celle de l'interface.
        let lu = Command::new("defaults").args(["read", "-g", "AppleLanguages"]).output();
        lu.ok().and_then(|o| String::from_utf8_lossy(&o.stdout).split('"').nth(1).map(str::to_string)).unwrap_or_default()
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        ["LC_ALL", "LC_MESSAGES", "LANG"].iter().find_map(|v| std::env::var(v).ok().filter(|t| !t.is_empty())).unwrap_or_default()
    }
}

pub const REGLAGE_ANIMATIONS: &str = if cfg!(windows) {
    "Paramètres > Accessibilité > Effets visuels > Effets d'animation"
} else if cfg!(target_os = "macos") {
    "Réglages Système > Accessibilité > Affichage > Réduire les animations"
} else {
    "le réglage « Animations » de GNOME"
};

pub const PROGRAMME: &str = if cfg!(windows) {
    "Un .exe ou un raccourci"
} else if cfg!(target_os = "macos") {
    "Une application (.app) ou un programme"
} else {
    "Un programme ou un raccourci .desktop"
};
pub const TROUVES_SEULS: &str = if cfg!(windows) {
    "Roblox et Minecraft sont trouvés tout seuls."
} else if cfg!(target_os = "macos") {
    "Roblox et Minecraft sont trouvés tout seuls s'ils sont dans Applications."
} else {
    ""
};

pub fn quiet(cmd: &mut Command) -> &mut Command {
    #[cfg(windows)]
    {
        const NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(NO_WINDOW);
    }
    cmd
}

pub fn curl() -> &'static str {
    if cfg!(windows) {
        "curl.exe"
    } else {
        "curl"
    }
}

fn var_dir(var: &str) -> Option<PathBuf> {
    std::env::var_os(var).map(PathBuf::from).filter(|p| !p.as_os_str().is_empty())
}

pub fn home() -> PathBuf {
    var_dir(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).unwrap_or_default()
}

/// Transmet le paquet au suivi du temps, que Windows peut démarrer hors du paquet.
pub const PAQUET: &str = "VRAC_PAQUET";

/// Le nom du paquet si Vrac vient du Microsoft Store, rien pour la version en zip.
pub fn paquet() -> Option<&'static str> {
    static P: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();
    P.get_or_init(|| lit_paquet().or_else(|| std::env::var(PAQUET).ok().filter(|p| cfg!(windows) && !p.is_empty()))).as_deref()
}

#[cfg(windows)]
fn lit_paquet() -> Option<String> {
    #[link(name = "kernel32")]
    extern "system" {
        fn GetCurrentPackageFamilyName(taille: *mut u32, nom: *mut u16) -> i32;
    }
    let mut nom = [0u16; 256];
    let mut taille = nom.len() as u32;
    let ok = unsafe { GetCurrentPackageFamilyName(&mut taille, nom.as_mut_ptr()) } == 0;
    // La taille compte le zéro final.
    ok.then(|| String::from_utf16_lossy(&nom[..(taille as usize).saturating_sub(1)]))
}
#[cfg(not(windows))]
fn lit_paquet() -> Option<String> {
    None
}

/// Dans un paquet, Windows détourne ce que Vrac écrit dans AppData, et les programmes qu'il lance (curl)
/// ne le voient pas. Le dossier du paquet, lui, est le même pour tous.
fn dossier_paquet(genre: &str) -> Option<PathBuf> {
    Some(var_dir("LOCALAPPDATA")?.join("Packages").join(paquet()?).join(genre).join("Vrac"))
}

/// Premier lancement de la version du Store : reprend les réglages, les temps de jeu et les pochettes
/// choisies à la main de la version en zip, sans y toucher.
pub fn reprend_zip() {
    let (Some(config), Some(cache)) = (dossier_paquet("LocalState"), dossier_paquet("LocalCache")) else { return };
    if config.exists() {
        return;
    }
    let ancien = |v| var_dir(v).unwrap_or_default().join("Vrac");
    copie(&ancien("APPDATA"), &config, |n| n.starts_with("state.json"));
    copie(&ancien("APPDATA").join("temps"), &config.join("temps"), |n| n.ends_with(".json"));
    copie(&ancien("LOCALAPPDATA").join("covers"), &cache.join("covers"), |n| n.starts_with("custom_"));
}

/// Copie les fichiers (pas les sous-dossiers) dont le nom convient.
pub(crate) fn copie(de: &Path, vers: &Path, convient: impl Fn(&str) -> bool) {
    let _ = std::fs::create_dir_all(vers);
    for e in std::fs::read_dir(de).into_iter().flatten().flatten() {
        if e.path().is_file() && convient(&e.file_name().to_string_lossy()) {
            let _ = std::fs::copy(e.path(), vers.join(e.file_name()));
        }
    }
}

pub fn config_dir() -> PathBuf {
    if let Some(d) = dossier_paquet("LocalState") {
        return d;
    }
    if cfg!(windows) {
        var_dir("APPDATA").unwrap_or_default().join("Vrac")
    } else if cfg!(target_os = "macos") {
        home().join("Library/Application Support/Vrac")
    } else {
        var_dir("XDG_CONFIG_HOME").unwrap_or_else(|| home().join(".config")).join("Vrac")
    }
}

pub fn cache_dir() -> PathBuf {
    if let Some(d) = dossier_paquet("LocalCache") {
        return d;
    }
    if cfg!(windows) {
        var_dir("LOCALAPPDATA").unwrap_or_default().join("Vrac")
    } else if cfg!(target_os = "macos") {
        home().join("Library/Caches/Vrac")
    } else {
        var_dir("XDG_CACHE_HOME").unwrap_or_else(|| home().join(".cache")).join("Vrac")
    }
}

/// L'appli s'appelait « Lanceur » jusqu'à la v0.10 : on reprend ses réglages et ses pochettes.
pub fn reprend_lanceur() {
    reprend(&config_dir().with_file_name("Lanceur"), &config_dir());
    reprend(&cache_dir().with_file_name("Lanceur"), &cache_dir());
}

fn reprend(ancien: &Path, nouveau: &Path) {
    if nouveau.exists() || !ancien.is_dir() || std::fs::rename(ancien, nouveau).is_ok() {
        return;
    }
    // Dossier occupé (l'ancienne appli tourne encore) : copier au moins les réglages.
    let _ = std::fs::create_dir_all(nouveau);
    let _ = std::fs::copy(ancien.join("state.json"), nouveau.join("state.json"));
}

pub fn native_path(p: &Path) -> PathBuf {
    if cfg!(windows) {
        PathBuf::from(p.to_string_lossy().replace('/', "\\"))
    } else {
        p.to_path_buf()
    }
}

pub fn path_key(p: &Path) -> String {
    let s = p.to_string_lossy();
    if cfg!(windows) {
        s.trim_end_matches(['\\', '/']).to_lowercase()
    } else {
        s.trim_end_matches('/').to_string()
    }
}

pub fn steam_default() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        use winreg::{enums::HKEY_CURRENT_USER, RegKey};
        RegKey::predef(HKEY_CURRENT_USER)
            .open_subkey("Software\\Valve\\Steam")
            .ok()
            .and_then(|k| k.get_value::<String, _>("SteamPath").ok())
            .map(PathBuf::from)
            .or_else(|| Some(PathBuf::from(r"C:\Program Files (x86)\Steam")))
            .filter(|p| p.exists())
    }
    #[cfg(not(windows))]
    {
        let h = home();
        let candidats: Vec<PathBuf> = if cfg!(target_os = "macos") {
            vec![h.join("Library/Application Support/Steam")]
        } else {
            vec![
                h.join(".steam/steam"),
                h.join(".local/share/Steam"),
                h.join(".var/app/com.valvesoftware.Steam/.local/share/Steam"),
                h.join("snap/steam/common/.local/share/Steam"),
            ]
        };
        candidats.into_iter().find(|c| c.join("steamapps").is_dir() || c.join("config").is_dir())
    }
}

pub fn epic_candidates() -> Vec<PathBuf> {
    if cfg!(windows) {
        let pd = var_dir("ProgramData").unwrap_or_else(|| PathBuf::from(r"C:\ProgramData"));
        vec![pd.join(r"Epic\EpicGamesLauncher\Data")]
    } else if cfg!(target_os = "macos") {
        let a = home().join("Library/Application Support/Epic");
        vec![a.join("EpicGamesLauncher/Data"), a.join("Epic Games Launcher/Data"), PathBuf::from("/Users/Shared/Epic Games/Launcher/Data")]
    } else {
        vec![]
    }
}

/// Les données du lanceur Epic refait en décembre 2026, qui efface celles de l'ancien.
pub fn epic_neuf() -> PathBuf {
    let d = if cfg!(windows) { var_dir("LOCALAPPDATA").unwrap_or_default() } else { home().join("Library/Application Support") };
    d.join("com.epicgames.eglv2")
}

pub fn local_offset() -> i64 {
    #[cfg(windows)]
    {
        #[repr(C)]
        struct Tzi {
            bias: i32,
            _std_name: [u16; 32],
            _std_date: [u16; 8],
            std_bias: i32,
            _dl_name: [u16; 32],
            _dl_date: [u16; 8],
            dl_bias: i32,
        }
        #[link(name = "kernel32")]
        extern "system" {
            fn GetTimeZoneInformation(tzi: *mut Tzi) -> u32;
        }
        let mut t = std::mem::MaybeUninit::<Tzi>::zeroed();
        let (r, t) = unsafe { (GetTimeZoneInformation(t.as_mut_ptr()), t.assume_init()) };
        let saison = match r {
            1 => t.std_bias,
            2 => t.dl_bias,
            _ => 0,
        };
        -60 * (t.bias + saison) as i64
    }
    #[cfg(not(windows))]
    {
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as libc::time_t).unwrap_or(0);
        unsafe {
            let mut tm: libc::tm = std::mem::zeroed();
            if libc::localtime_r(&now, &mut tm).is_null() {
                return 0;
            }
            tm.tm_gmtoff as i64
        }
    }
}

/// Sépare un programme de ses arguments dans une adresse de lancement (jamais dans un chemin).
pub const ARGS: &str = "\u{1f}";

/// Les programmes ouverts en ce moment, avec leur chemin complet.
#[cfg(windows)]
pub fn programmes_ouverts() -> Vec<PathBuf> {
    #[link(name = "kernel32")]
    extern "system" {
        fn K32EnumProcesses(ids: *mut u32, octets: u32, ecrits: *mut u32) -> i32;
        fn OpenProcess(acces: u32, herite: i32, id: u32) -> isize;
        fn QueryFullProcessImageNameW(h: isize, drapeaux: u32, nom: *mut u16, taille: *mut u32) -> i32;
        fn CloseHandle(h: isize) -> i32;
    }
    const LIRE_UN_PEU: u32 = 0x1000;
    let mut ids = vec![0u32; 8192];
    let mut ecrits = 0;
    unsafe {
        if K32EnumProcesses(ids.as_mut_ptr(), (ids.len() * 4) as u32, &mut ecrits) == 0 {
            return vec![];
        }
        ids.truncate(ecrits as usize / 4);
        ids.into_iter()
            .filter_map(|id| {
                let h = OpenProcess(LIRE_UN_PEU, 0, id);
                if h == 0 {
                    return None;
                }
                let mut nom = [0u16; 1024];
                let mut n = nom.len() as u32;
                let ok = QueryFullProcessImageNameW(h, 0, nom.as_mut_ptr(), &mut n) != 0;
                CloseHandle(h);
                ok.then(|| PathBuf::from(String::from_utf16_lossy(&nom[..n as usize])))
            })
            .collect()
    }
}
#[cfg(target_os = "macos")]
pub fn programmes_ouverts() -> Vec<PathBuf> {
    let out = Command::new("ps").args(["-axo", "comm="]).output();
    out.map(|o| String::from_utf8_lossy(&o.stdout).lines().map(PathBuf::from).collect()).unwrap_or_default()
}
#[cfg(all(unix, not(target_os = "macos")))]
pub fn programmes_ouverts() -> Vec<PathBuf> {
    std::fs::read_dir("/proc").into_iter().flatten().flatten().filter_map(|e| std::fs::read_link(e.path().join("exe")).ok()).collect()
}

/// (numéro, nom, dossier) des jeux Amazon installés. Leur liste est une base SQLite : Windows sait la lire.
#[cfg(windows)]
pub fn amazon_installes() -> Vec<(String, String, String)> {
    let Some(d) = var_dir("LOCALAPPDATA") else { return vec![] };
    lis_amazon(&d.join("Amazon Games/Data/Games/Sql/GameInstallInfo.sqlite")).unwrap_or_default()
}
#[cfg(windows)]
pub fn lis_amazon(base: &Path) -> Option<Vec<(String, String, String)>> {
    use std::ffi::{c_void, CStr};
    #[link(name = "kernel32")]
    extern "system" {
        fn LoadLibraryExA(nom: *const u8, fichier: isize, drapeaux: u32) -> isize;
        fn GetProcAddress(module: isize, nom: *const u8) -> *const c_void;
    }
    const SYSTEM32: u32 = 0x800;
    const LECTURE: i32 = 1;
    const LIGNE: i32 = 100;
    if !base.is_file() {
        return None;
    }
    let chemin = std::ffi::CString::new(base.to_string_lossy().as_bytes()).ok()?;
    unsafe {
        let m = LoadLibraryExA(c"winsqlite3.dll".as_ptr().cast(), 0, SYSTEM32);
        let f = |nom: &CStr| Some(GetProcAddress(m, nom.as_ptr().cast())).filter(|p| m != 0 && !p.is_null());
        type Ouvre = unsafe extern "system" fn(*const i8, *mut *mut c_void, i32, *const i8) -> i32;
        type Prepare = unsafe extern "system" fn(*mut c_void, *const i8, i32, *mut *mut c_void, *mut *const i8) -> i32;
        type Simple = unsafe extern "system" fn(*mut c_void) -> i32;
        type Texte = unsafe extern "system" fn(*mut c_void, i32) -> *const i8;
        let ouvre: Ouvre = std::mem::transmute(f(c"sqlite3_open_v2")?);
        let prepare: Prepare = std::mem::transmute(f(c"sqlite3_prepare_v2")?);
        let avance: Simple = std::mem::transmute(f(c"sqlite3_step")?);
        let finit: Simple = std::mem::transmute(f(c"sqlite3_finalize")?);
        let ferme: Simple = std::mem::transmute(f(c"sqlite3_close")?);
        let texte: Texte = std::mem::transmute(f(c"sqlite3_column_text")?);
        let (mut db, mut req) = (std::ptr::null_mut(), std::ptr::null_mut());
        let mut out = vec![];
        if ouvre(chemin.as_ptr(), &mut db, LECTURE, std::ptr::null()) == 0 && prepare(db, c"SELECT Id, ProductTitle, InstallDirectory FROM DbSet WHERE Installed = 1".as_ptr(), -1, &mut req, std::ptr::null_mut()) == 0 {
            let lis = |n| {
                let t = texte(req, n);
                if t.is_null() { String::new() } else { CStr::from_ptr(t).to_string_lossy().into_owned() }
            };
            while avance(req) == LIGNE {
                out.push((lis(0), lis(1), lis(2)));
            }
        }
        finit(req);
        ferme(db);
        Some(out)
    }
}

pub fn open(target: &str) {
    #[cfg(feature = "essais")]
    if std::env::var_os("VRAC_ESSAIS").is_some() {
        crate::essais::note(&format!("ouvrir {target}"));
        return;
    }
    #[cfg(windows)]
    if let Some((exe, args)) = target.split_once(ARGS) {
        use std::os::windows::process::CommandExt;
        let _ = Command::new(exe).raw_arg(args).spawn();
        return;
    }
    #[cfg(windows)]
    {
        // Un .exe est lancé depuis son dossier : beaucoup de jeux y cherchent leurs fichiers.
        // S'il demande les droits d'administrateur, ce lancement échoue et l'Explorateur prend le relais.
        let p = Path::new(target);
        if p.extension().is_some_and(|e| e.eq_ignore_ascii_case("exe")) && p.is_file() {
            if let Some(d) = p.parent() {
                if Command::new(p).current_dir(d).spawn().is_ok() {
                    return;
                }
            }
        }
        let _ = quiet(Command::new("explorer.exe").arg(target)).spawn();
    }
    #[cfg(target_os = "macos")]
    {
        let _ = Command::new("open").arg(target).spawn();
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let p = Path::new(target);
        if !target.contains("://") && p.is_file() && target.ends_with(".desktop") {
            if Command::new("gio").args(["launch", target]).spawn().is_ok() {
                return;
            }
        } else if !target.contains("://") && p.is_file() && is_executable(p) {
            let mut c = Command::new(p);
            if let Some(d) = p.parent() {
                c.current_dir(d);
            }
            let _ = c.spawn();
            return;
        }
        let _ = Command::new("xdg-open").arg(target).spawn();
    }
}

#[cfg(all(unix, not(target_os = "macos")))]
fn is_executable(p: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    std::fs::metadata(p).is_ok_and(|m| m.permissions().mode() & 0o111 != 0)
}

/// La lecture d'une manette : numéro (0 à 3) -> (boutons, stick gauche x, y), ou rien si elle n'est pas branchée.
#[cfg(windows)]
pub fn xinput() -> Option<impl Fn(u32) -> Option<(u16, i16, i16)>> {
    #[repr(C)]
    #[derive(Default)]
    struct Etat {
        paquet: u32,
        boutons: u16,
        gachettes: [u8; 2],
        gauche: [i16; 2],
        droite: [i16; 2],
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn LoadLibraryA(nom: *const u8) -> isize;
        fn GetProcAddress(module: isize, nom: *const u8) -> *const std::ffi::c_void;
    }
    type GetState = unsafe extern "system" fn(u32, *mut Etat) -> u32;
    let f: GetState = unsafe {
        let m = LoadLibraryA(c"xinput1_4.dll".as_ptr().cast());
        if m == 0 {
            return None;
        }
        let f = GetProcAddress(m, c"XInputGetState".as_ptr().cast());
        if f.is_null() {
            return None;
        }
        std::mem::transmute::<*const std::ffi::c_void, GetState>(f)
    };
    Some(move |n| {
        let mut e = Etat::default();
        (unsafe { f(n, &mut e) } == 0).then_some((e.boutons, e.gauche[0], e.gauche[1]))
    })
}

/// Un verrou au nom donné, gardé jusqu'à la fin du programme ; rien s'il est déjà pris.
#[cfg(windows)]
pub fn verrou(nom: &str) -> Option<isize> {
    #[link(name = "kernel32")]
    extern "system" {
        fn CreateMutexW(attrs: *const std::ffi::c_void, owner: i32, name: *const u16) -> isize;
        fn GetLastError() -> u32;
        fn CloseHandle(h: isize) -> i32;
    }
    const EXISTE_DEJA: u32 = 183;
    let dossier: String = path_key(&config_dir()).chars().map(|c| if c.is_alphanumeric() { c } else { '_' }).collect();
    let nom: Vec<u16> = format!("Local\\Vrac_{dossier}{nom}").encode_utf16().chain(Some(0)).collect();
    unsafe {
        let m = CreateMutexW(std::ptr::null(), 0, nom.as_ptr());
        if m != 0 && GetLastError() == EXISTE_DEJA {
            // Gardé ouvert, il resterait pris même une fois l'autre Vrac fermé.
            CloseHandle(m);
            return None;
        }
        Some(m)
    }
}
#[cfg(unix)]
pub fn verrou(nom: &str) -> Option<Option<std::fs::File>> {
    use std::os::fd::AsRawFd;
    let _ = std::fs::create_dir_all(config_dir());
    let nom = if nom.is_empty() { ln("ouvert", "open") } else { nom };
    let Ok(f) = std::fs::File::create(config_dir().join(format!("{nom}.lock"))) else { return Some(None) };
    let pris = unsafe { libc::flock(f.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } != 0;
    (!pris).then_some(Some(f))
}

/// Rien si Vrac est déjà ouvert avec les mêmes réglages : sa fenêtre passe devant.
#[cfg(windows)]
pub fn seule_instance() -> Option<isize> {
    #[link(name = "user32")]
    extern "system" {
        fn FindWindowW(classe: *const u16, titre: *const u16) -> isize;
        fn IsIconic(h: isize) -> i32;
        fn ShowWindow(h: isize, cmd: i32) -> i32;
        fn SetForegroundWindow(h: isize) -> i32;
    }
    const SW_RESTORE: i32 = 9;
    let wide = |s: &str| s.encode_utf16().chain(Some(0)).collect::<Vec<u16>>();
    if let Some(m) = verrou("") {
        return Some(m);
    }
    unsafe {
        let h = FindWindowW(wide("Window Class").as_ptr(), wide("Vrac").as_ptr());
        if h != 0 {
            if IsIconic(h) != 0 {
                ShowWindow(h, SW_RESTORE);
            }
            SetForegroundWindow(h);
        }
        None
    }
}
#[cfg(unix)]
pub fn seule_instance() -> Option<Option<std::fs::File>> {
    verrou("")
}

pub fn choose_file(images: bool) -> Result<Option<String>, String> {
    #[cfg(windows)]
    {
        let filtre = if images { "Images|*.jpg;*.jpeg;*.png" } else { ln("Jeux et raccourcis|*.exe;*.lnk;*.url", "Games and shortcuts|*.exe;*.lnk;*.url") };
        let script = format!(
            "Add-Type -AssemblyName System.Windows.Forms; [Console]::OutputEncoding=[Text.Encoding]::UTF8; \
             $f=New-Object Windows.Forms.Form -Property @{{TopMost=$true}}; $d=New-Object Windows.Forms.OpenFileDialog; \
             $d.Filter='{filtre}'; $d.DereferenceLinks=$false; if($d.ShowDialog($f) -eq 'OK'){{$d.FileName}}"
        );
        let out = quiet(Command::new("powershell.exe").args(["-NoProfile", "-STA", "-Command", &script])).output().map_err(|e| e.to_string())?;
        Ok(texte(&out.stdout))
    }
    #[cfg(target_os = "macos")]
    {
        let script = if images {
            ln("POSIX path of (choose file of type {\"public.image\"} with prompt \"Choisis une image\")", "POSIX path of (choose file of type {\"public.image\"} with prompt \"Choose an image\")")
        } else {
            ln("POSIX path of (choose file with prompt \"Choisis une application ou un programme\")", "POSIX path of (choose file with prompt \"Choose an app or a program\")")
        };
        let out = Command::new("osascript").args(["-e", script]).output().map_err(|e| e.to_string())?;
        Ok(texte(&out.stdout))
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let essais: [(&str, Vec<&str>); 2] = [
            ("zenity", if images { vec!["--file-selection", ln("--title=Choisis une image", "--title=Choose an image"), "--file-filter=Images | *.jpg *.jpeg *.png"] } else { vec!["--file-selection", ln("--title=Choisis un programme", "--title=Choose a program")] }),
            ("kdialog", if images { vec!["--getopenfilename", ".", "*.jpg *.jpeg *.png|Images"] } else { vec!["--getopenfilename", "."] }),
        ];
        for (prog, args) in essais {
            if let Ok(out) = Command::new(prog).args(args).output() {
                return Ok(texte(&out.stdout));
            }
        }
        Err(ln("Pour choisir un fichier, installe zenity ou kdialog.", "To choose a file, install zenity or kdialog.").to_string())
    }
}

fn texte(octets: &[u8]) -> Option<String> {
    Some(String::from_utf8_lossy(octets).trim().to_string()).filter(|s| !s.is_empty())
}

pub fn autres_jeux() -> Vec<(&'static str, &'static str, String)> {
    #[cfg(windows)]
    {
        const MINECRAFT: &str = "Microsoft.4297127D64EC6_8wekyb3d8bbwe";
        let local = var_dir("LOCALAPPDATA").unwrap_or_default();
        let mut v = vec![];
        let roblox = std::fs::read_dir(local.join("Roblox/Versions")).into_iter().flatten().flatten().map(|e| e.path().join("RobloxPlayerBeta.exe")).filter(|p| p.exists());
        if let Some(exe) = roblox.max_by_key(|p| std::fs::metadata(p).and_then(|m| m.modified()).ok()).map(|p| native_path(&p)) {
            v.push(("other:roblox", "Roblox", exe.to_string_lossy().into_owned()));
        }
        if local.join("Packages").join(MINECRAFT).exists() {
            v.push(("other:minecraft", "Minecraft", format!("shell:AppsFolder\\{MINECRAFT}!Minecraft")));
        }
        v
    }
    #[cfg(target_os = "macos")]
    {
        let mut v = vec![];
        for (id, nom, app) in [("other:roblox", "Roblox", "Roblox.app"), ("other:minecraft", "Minecraft", "Minecraft.app")] {
            for dossier in [PathBuf::from("/Applications"), home().join("Applications")] {
                let p = dossier.join(app);
                if p.exists() {
                    v.push((id, nom, p.to_string_lossy().into_owned()));
                    break;
                }
            }
        }
        v
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        vec![]
    }
}

pub const TROUSSEAU: &str = if cfg!(windows) {
    "le Gestionnaire d'identification de Windows"
} else if cfg!(target_os = "macos") {
    "le trousseau de macOS"
} else {
    "le trousseau du bureau (secret-tool)"
};

const CLE: &str = "steam-api-key";

pub fn key_load() -> Option<String> {
    cred_load(CLE).map(|k| k.trim().to_string()).filter(|k| !k.is_empty())
}

pub fn key_save(key: &str) -> bool {
    cred::save("Vrac", CLE, key)
}

/// La clé enregistrée sous l'ancien nom de l'appli passe sous le nouveau.
fn cred_load(name: &str) -> Option<String> {
    cred::load("Vrac", name).or_else(|| {
        let k = cred::load("Lanceur", name)?;
        if cred::save("Vrac", name, &k) {
            cred::save("Lanceur", name, "");
        }
        Some(k)
    })
}

#[cfg(windows)]
mod cred {
    use std::ffi::c_void;
    use std::ptr::null_mut;

    #[repr(C)]
    struct Credential {
        flags: u32,
        kind: u32,
        target: *mut u16,
        comment: *mut u16,
        written: [u32; 2],
        blob_size: u32,
        blob: *mut u8,
        persist: u32,
        attr_count: u32,
        attrs: *mut c_void,
        alias: *mut u16,
        user: *mut u16,
    }

    #[link(name = "advapi32")]
    extern "system" {
        fn CredWriteW(c: *const Credential, flags: u32) -> i32;
        fn CredReadW(target: *const u16, kind: u32, flags: u32, out: *mut *mut Credential) -> i32;
        fn CredDeleteW(target: *const u16, kind: u32, flags: u32) -> i32;
        fn CredFree(p: *mut c_void);
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn GetLastError() -> u32;
    }

    const GENERIQUE: u32 = 1;
    const PAR_UTILISATEUR: u32 = 2;
    const INTROUVABLE: u32 = 1168;

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(Some(0)).collect()
    }

    fn cible(app: &str, name: &str) -> Vec<u16> {
        wide(&format!("{app}/{name}"))
    }

    pub fn load(app: &str, name: &str) -> Option<String> {
        let t = cible(app, name);
        let mut p: *mut Credential = null_mut();
        unsafe {
            if CredReadW(t.as_ptr(), GENERIQUE, 0, &mut p) == 0 || p.is_null() {
                return None;
            }
            let c = &*p;
            let bytes = if c.blob.is_null() { vec![] } else { std::slice::from_raw_parts(c.blob, c.blob_size as usize).to_vec() };
            CredFree(p as *mut c_void);
            String::from_utf8(bytes).ok()
        }
    }

    pub fn save(app: &str, name: &str, key: &str) -> bool {
        let mut t = cible(app, name);
        if key.is_empty() {
            return unsafe { CredDeleteW(t.as_ptr(), GENERIQUE, 0) != 0 || GetLastError() == INTROUVABLE };
        }
        let mut user = wide(app);
        let mut blob = key.as_bytes().to_vec();
        let c = Credential {
            flags: 0,
            kind: GENERIQUE,
            target: t.as_mut_ptr(),
            comment: null_mut(),
            written: [0, 0],
            blob_size: blob.len() as u32,
            blob: blob.as_mut_ptr(),
            persist: PAR_UTILISATEUR,
            attr_count: 0,
            attrs: null_mut(),
            alias: null_mut(),
            user: user.as_mut_ptr(),
        };
        unsafe { CredWriteW(&c, 0) != 0 }
    }
}

#[cfg(target_os = "macos")]
mod cred {
    use std::ffi::c_void;
    use std::ptr::{null, null_mut};

    #[link(name = "Security", kind = "framework")]
    extern "C" {
        fn SecKeychainFindGenericPassword(kc: *const c_void, sl: u32, s: *const u8, al: u32, a: *const u8, pl: *mut u32, pd: *mut *mut c_void, item: *mut *mut c_void) -> i32;
        fn SecKeychainAddGenericPassword(kc: *mut c_void, sl: u32, s: *const u8, al: u32, a: *const u8, pl: u32, pd: *const c_void, item: *mut *mut c_void) -> i32;
        fn SecKeychainItemModifyAttributesAndData(item: *mut c_void, attrs: *const c_void, len: u32, data: *const c_void) -> i32;
        fn SecKeychainItemDelete(item: *mut c_void) -> i32;
        fn SecKeychainItemFreeContent(attrs: *mut c_void, data: *mut c_void) -> i32;
    }
    #[link(name = "CoreFoundation", kind = "framework")]
    extern "C" {
        fn CFRelease(cf: *const c_void);
    }

    const INTROUVABLE: i32 = -25300;

    pub fn load(app: &str, name: &str) -> Option<String> {
        let (mut len, mut data) = (0u32, null_mut::<c_void>());
        unsafe {
            let st = SecKeychainFindGenericPassword(null(), app.len() as u32, app.as_ptr(), name.len() as u32, name.as_ptr(), &mut len, &mut data, null_mut());
            if st != 0 || data.is_null() {
                return None;
            }
            let v = std::slice::from_raw_parts(data as *const u8, len as usize).to_vec();
            SecKeychainItemFreeContent(null_mut(), data);
            String::from_utf8(v).ok()
        }
    }

    pub fn save(app: &str, name: &str, key: &str) -> bool {
        let mut item = null_mut::<c_void>();
        unsafe {
            let st = SecKeychainFindGenericPassword(null(), app.len() as u32, app.as_ptr(), name.len() as u32, name.as_ptr(), null_mut(), null_mut(), &mut item);
            if st == 0 && !item.is_null() {
                let r = if key.is_empty() { SecKeychainItemDelete(item) } else { SecKeychainItemModifyAttributesAndData(item, null(), key.len() as u32, key.as_ptr() as *const c_void) };
                CFRelease(item);
                return r == 0;
            }
            if key.is_empty() {
                return st == INTROUVABLE;
            }
            SecKeychainAddGenericPassword(null_mut(), app.len() as u32, app.as_ptr(), name.len() as u32, name.as_ptr(), key.len() as u32, key.as_ptr() as *const c_void, null_mut()) == 0
        }
    }
}

#[cfg(all(unix, not(target_os = "macos")))]
mod cred {
    use std::io::Write;
    use std::process::{Command, Stdio};

    pub fn load(app: &str, name: &str) -> Option<String> {
        let out = Command::new("secret-tool").arg("lookup").args(["application", &app.to_lowercase(), "key", name]).stderr(Stdio::null()).output().ok()?;
        if !out.status.success() {
            return None;
        }
        super::texte(&out.stdout)
    }

    pub fn save(app: &str, name: &str, key: &str) -> bool {
        if key.is_empty() {
            return Command::new("secret-tool").arg("clear").args(["application", &app.to_lowercase(), "key", name]).stderr(Stdio::null()).status().is_ok_and(|s| s.success());
        }
        let Ok(mut child) = Command::new("secret-tool").args(["store", "--label=Vrac - Steam API key"]).args(["application", &app.to_lowercase(), "key", name]).stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null()).spawn() else {
            return false;
        };
        let ok = child.stdin.take().is_some_and(|mut i| i.write_all(key.as_bytes()).is_ok());
        child.wait().is_ok_and(|s| s.success()) && ok
    }
}

pub fn system_motion() -> u8 {
    #[cfg(windows)]
    {
        #[link(name = "user32")]
        extern "system" {
            fn SystemParametersInfoW(action: u32, param: u32, out: *mut std::ffi::c_void, ini: u32) -> i32;
        }
        const SPI_GETCLIENTAREAANIMATION: u32 = 0x1042;
        let mut on: i32 = 1;
        let ok = unsafe { SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, &mut on as *mut i32 as *mut std::ffi::c_void, 0) };
        if ok != 0 && on == 0 {
            2
        } else {
            0
        }
    }
    #[cfg(target_os = "macos")]
    {
        let out = Command::new("defaults").args(["read", "com.apple.universalaccess", "reduceMotion"]).output();
        if out.is_ok_and(|o| String::from_utf8_lossy(&o.stdout).trim() == "1") {
            1
        } else {
            0
        }
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let out = Command::new("gsettings").args(["get", "org.gnome.desktop.interface", "enable-animations"]).stderr(std::process::Stdio::null()).output();
        if out.is_ok_and(|o| String::from_utf8_lossy(&o.stdout).trim() == "false") {
            2
        } else {
            0
        }
    }
}

/// La fenêtre native, pour `backdrop` (HWND sous Windows, 0 ailleurs).
pub fn native_window(cc: &eframe::CreationContext<'_>) -> isize {
    #[cfg(windows)]
    {
        use raw_window_handle::{HasWindowHandle, RawWindowHandle};
        if let Ok(h) = cc.window_handle() {
            if let RawWindowHandle::Win32(w) = h.as_raw() {
                crate::notif::FENETRE.store(w.hwnd.get(), std::sync::atomic::Ordering::Relaxed);
                return w.hwnd.get();
            }
        }
    }
    let _ = cc;
    0
}

/// Vrac est-il réduit dans la barre des tâches ? (Windows seulement.)
pub fn fenetre_reduite() -> bool {
    #[cfg(windows)]
    return crate::notif::reduite();
    #[cfg(not(windows))]
    false
}

/// Notification du système (Windows seulement pour l'instant).
pub fn notifie(_titre: String, _texte: String) {
    #[cfg(windows)]
    crate::notif::montre(_titre, _texte);
}

/// Windows 11 : flou « Acrylique » derrière la fenêtre (et barre de titre sombre).
/// Renvoie vrai si le flou est actif. Ailleurs : rien, la fenêtre est juste transparente.
pub fn backdrop(window: isize, on: bool) -> bool {
    #[cfg(windows)]
    {
        use std::ffi::c_void;
        #[link(name = "dwmapi")]
        extern "system" {
            fn DwmSetWindowAttribute(h: isize, attr: u32, val: *const c_void, size: u32) -> i32;
        }

        const DWMWA_USE_IMMERSIVE_DARK_MODE: u32 = 20;
        const DWMWA_SYSTEMBACKDROP_TYPE: u32 = 38;
        const DWMSBT_NONE: i32 = 1;
        const DWMSBT_TRANSIENTWINDOW: i32 = 3;
        if window == 0 {
            return false;
        }
        let sombre: i32 = 1;
        let kind = if on { DWMSBT_TRANSIENTWINDOW } else { DWMSBT_NONE };
        unsafe {
            DwmSetWindowAttribute(window, DWMWA_USE_IMMERSIVE_DARK_MODE, &sombre as *const i32 as *const c_void, 4);
            // Pas de DwmExtendFrameIntoClientArea : sans barre de titre, le cadre étendu ferait
            // apparaître en transparence les boutons ─ ☐ ✕ de Windows ; le flou marche sans.
            // Échoue avant Windows 11 22H2 : la fenêtre reste transparente, sans flou.
            DwmSetWindowAttribute(window, DWMWA_SYSTEMBACKDROP_TYPE, &kind as *const i32 as *const c_void, 4) >= 0 && on
        }
    }
    #[cfg(not(windows))]
    {
        let _ = (window, on);
        false
    }
}

/// Prévient quand le réglage d'animations du système change pendant que l'appli
/// est ouverte. Linux : `gsettings monitor` (rien ne tourne tant que rien ne
/// change). Windows et macOS : relecture toutes les 2 s dans un fil à part
/// (un appel système sous Windows, un petit `defaults read` sous macOS).
pub fn watch_motion(mut last: u8, on_change: impl Fn(u8) + Send + 'static) {
    std::thread::spawn(move || {
        #[cfg(all(unix, not(target_os = "macos")))]
        {
            use std::io::BufRead;
            let mut cmd = Command::new("gsettings");
            cmd.args(["monitor", "org.gnome.desktop.interface", "enable-animations"])
                .stdout(std::process::Stdio::piped())
                .stderr(std::process::Stdio::null());
            // Le noyau arrête `gsettings monitor` quand l'appli se ferme (ou plante).
            #[cfg(target_os = "linux")]
            unsafe {
                use std::os::unix::process::CommandExt;
                cmd.pre_exec(|| {
                    libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM);
                    Ok(())
                });
            }
            let Ok(mut child) = cmd.spawn() else {
                return;
            };
            let Some(out) = child.stdout.take() else { return };
            for line in std::io::BufReader::new(out).lines().map_while(Result::ok) {
                let now = if line.trim_end().ends_with("false") { 2 } else { 0 };
                if now != last {
                    last = now;
                    on_change(now);
                }
            }
            let _ = child.wait();
        }
        #[cfg(any(windows, target_os = "macos"))]
        loop {
            std::thread::sleep(std::time::Duration::from_secs(2));
            let now = system_motion();
            if now != last {
                last = now;
                on_change(now);
            }
        }
    });
}

#[cfg(test)]
mod tests {
    #[test]
    #[cfg(windows)]
    fn windows_credentials() {
        let name = "essai-vrac";
        assert!(super::cred::save("Vrac", name, "0123456789abcdef0123456789ABCDEF"));
        assert_eq!(super::cred::load("Vrac", name).as_deref(), Some("0123456789abcdef0123456789ABCDEF"));
        assert!(super::cred::save("Vrac", name, "fedcba9876543210fedcba9876543210"));
        assert_eq!(super::cred::load("Vrac", name).as_deref(), Some("fedcba9876543210fedcba9876543210"));
        assert!(super::cred::save("Vrac", name, ""));
        assert_eq!(super::cred::load("Vrac", name), None);
        assert!(super::cred::save("Vrac", name, ""));

        assert!(super::cred::save("Lanceur", name, "ancienne"));
        assert_eq!(super::cred_load(name).as_deref(), Some("ancienne"), "clé de l'ancien nom perdue");
        assert_eq!(super::cred::load("Lanceur", name), None);
        assert_eq!(super::cred::load("Vrac", name).as_deref(), Some("ancienne"));
        assert!(super::cred::save("Vrac", name, ""));
    }

    #[test]
    fn reprend_les_reglages_de_lanceur() {
        let d = std::env::temp_dir().join(format!("vrac-reprise-{}", std::process::id()));
        let (ancien, nouveau) = (d.join("Lanceur"), d.join("Vrac"));
        std::fs::create_dir_all(&ancien).unwrap();
        std::fs::write(ancien.join("state.json"), "1").unwrap();
        super::reprend(&ancien, &nouveau);
        assert_eq!(std::fs::read_to_string(nouveau.join("state.json")).unwrap(), "1");
        // Vrac a déjà ses réglages : un ancien dossier qui réapparaît ne les écrase pas.
        std::fs::create_dir_all(&ancien).unwrap();
        std::fs::write(ancien.join("state.json"), "2").unwrap();
        super::reprend(&ancien, &nouveau);
        assert_eq!(std::fs::read_to_string(nouveau.join("state.json")).unwrap(), "1");
        std::fs::remove_dir_all(&d).unwrap();
    }
}
