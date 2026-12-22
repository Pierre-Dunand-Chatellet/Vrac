//! Notification de Windows, en bas à droite de l'écran. Une icône apparaît près de l'horloge le temps
//! de la notification, puis disparaît. Un clic dessus rouvre Vrac.
use std::sync::atomic::{AtomicIsize, Ordering::Relaxed};

/// La fenêtre de Vrac, notée au démarrage.
pub static FENETRE: AtomicIsize = AtomicIsize::new(0);

#[repr(C)]
struct Icone {
    taille: u32,
    fenetre: isize,
    id: u32,
    drapeaux: u32,
    message: u32,
    icone: isize,
    bulle: [u16; 128],
    etat: u32,
    masque: u32,
    texte: [u16; 256],
    version: u32,
    titre: [u16; 64],
    genre: u32,
    guid: [u8; 16],
    grande: isize,
}
const _: () = assert!(cfg!(not(target_pointer_width = "64")) || std::mem::size_of::<Icone>() == 976);
#[repr(C)]
struct Classe {
    style: u32,
    proc: unsafe extern "system" fn(isize, u32, usize, isize) -> isize,
    extra: [i32; 2],
    module: isize,
    icone: isize,
    curseur: isize,
    fond: isize,
    menu: *const u16,
    nom: *const u16,
}
#[repr(C)]
struct Msg {
    fenetre: isize,
    message: u32,
    w: usize,
    l: isize,
    temps: u32,
    point: [i32; 2],
}

#[link(name = "user32")]
extern "system" {
    fn RegisterClassW(c: *const Classe) -> u16;
    fn CreateWindowExW(ex: u32, classe: *const u16, titre: *const u16, style: u32, x: i32, y: i32, l: i32, h: i32, parent: isize, menu: isize, module: isize, param: *const u8) -> isize;
    fn DestroyWindow(h: isize) -> i32;
    fn DefWindowProcW(h: isize, m: u32, w: usize, l: isize) -> isize;
    fn PeekMessageW(m: *mut Msg, h: isize, min: u32, max: u32, retire: u32) -> i32;
    fn DispatchMessageW(m: *const Msg) -> isize;
    fn LoadIconW(module: isize, nom: usize) -> isize;
    fn PostMessageW(h: isize, m: u32, w: usize, l: isize) -> i32;
    fn IsIconic(h: isize) -> i32;
    fn ShowWindow(h: isize, cmd: i32) -> i32;
    fn SetForegroundWindow(h: isize) -> i32;
}
#[link(name = "shell32")]
extern "system" {
    fn Shell_NotifyIconW(quoi: u32, i: *const Icone) -> i32;
}
#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(nom: *const u16) -> isize;
}

const RETOUR: u32 = 0x8000 + 1; // WM_APP + 1
const FINI: u32 = 0x8000 + 2;
const CLIC_ICONE: isize = 0x0202; // WM_LBUTTONUP
const CACHEE: isize = 0x0403; // NIN_BALLOONHIDE
const PASSEE: isize = 0x0404; // NIN_BALLOONTIMEOUT
const CLIC: isize = 0x0405; // NIN_BALLOONUSERCLICK

/// Toutes les notifications sont-elles coupées dans les Paramètres de Windows ?
pub fn coupees() -> bool {
    let cle = winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER).open_subkey(r"Software\Microsoft\Windows\CurrentVersion\PushNotifications");
    cle.and_then(|k| k.get_value::<u32, _>("ToastEnabled")).is_ok_and(|v| v == 0)
}

pub fn reduite() -> bool {
    let h = FENETRE.load(Relaxed);
    h != 0 && unsafe { IsIconic(h) } != 0
}

unsafe extern "system" fn recoit(h: isize, m: u32, w: usize, l: isize) -> isize {
    if m == RETOUR {
        #[cfg(feature = "essais")]
        crate::essais::note(&format!("message {l:#x}"));
        if l == CLIC || l == CLIC_ICONE {
            const RESTAURE: i32 = 9;
            let f = FENETRE.load(Relaxed);
            ShowWindow(f, RESTAURE);
            SetForegroundWindow(f);
        }
        if [CLIC, CLIC_ICONE, CACHEE, PASSEE].contains(&l) {
            PostMessageW(h, FINI, 0, 0);
        }
        return 0;
    }
    DefWindowProcW(h, m, w, l)
}

fn copie<const N: usize>(s: &str) -> [u16; N] {
    let mut t = [0; N];
    let mut n = 0;
    for c in s.chars() {
        // Un caractère peut prendre deux cases : ne jamais le couper en deux.
        if n + c.len_utf16() >= N {
            break;
        }
        n += c.encode_utf16(&mut t[n..]).len();
    }
    t
}

pub fn montre(titre: String, texte: String) {
    std::thread::spawn(move || unsafe {
        let nom: Vec<u16> = "VracNotification\0".encode_utf16().collect();
        let module = GetModuleHandleW(std::ptr::null());
        // Échoue sans dommage à partir de la deuxième fois : la classe existe déjà.
        RegisterClassW(&Classe { style: 0, proc: recoit, extra: [0; 2], module, icone: 0, curseur: 0, fond: 0, menu: std::ptr::null(), nom: nom.as_ptr() });
        const SANS_ECRAN: isize = -3; // HWND_MESSAGE
        let h = CreateWindowExW(0, nom.as_ptr(), nom.as_ptr(), 0, 0, 0, 0, 0, SANS_ECRAN, 0, module, std::ptr::null());
        if h == 0 {
            return;
        }
        let icone = LoadIconW(module, 1);
        let i = Icone {
            taille: std::mem::size_of::<Icone>() as u32,
            fenetre: h,
            id: 1,
            drapeaux: 0x1 | 0x2 | 0x4 | 0x10, // message, icône, bulle, notification
            message: RETOUR,
            icone,
            bulle: copie("Vrac"),
            etat: 0,
            masque: 0,
            texte: copie(&texte),
            version: 0,
            titre: copie(&titre),
            genre: 0x4 | 0x10 | 0x20 | 0x80, // notre icône, sans son, respecte « Ne pas déranger »
            guid: [0; 16],
            grande: icone,
        };
        let ok = Shell_NotifyIconW(0, &i) != 0;
        #[cfg(feature = "essais")]
        {
            crate::essais::note(&format!("Windows a accepté : {ok}"));
            // Le clic d'essai : même message que celui de Windows.
            if std::env::var_os("VRAC_CLIC").is_some() {
                PostMessageW(h, RETOUR, 1, CLIC);
            }
        }
        if ok {
            let mut m: Msg = std::mem::zeroed();
            'attente: for _ in 0..600 {
                while PeekMessageW(&mut m, h, 0, 0, 1) != 0 {
                    if m.message == FINI {
                        break 'attente;
                    }
                    DispatchMessageW(&m);
                }
                std::thread::sleep(std::time::Duration::from_millis(50));
            }
            Shell_NotifyIconW(2, &i);
        }
        DestroyWindow(h);
    });
}
