//! Recherche de jeux : sans accents ni ponctuation, par début de mot ou par initiales (« cs2 », « gta5 »).

fn sans_accent(c: char) -> char {
    match c {
        'à' | 'â' | 'ä' | 'á' | 'ã' | 'å' | 'ā' => 'a',
        'ç' | 'č' => 'c',
        'é' | 'è' | 'ê' | 'ë' | 'ē' => 'e',
        'î' | 'ï' | 'í' | 'ì' | 'ī' => 'i',
        'ñ' => 'n',
        'ô' | 'ö' | 'ó' | 'ò' | 'õ' | 'ø' | 'ō' => 'o',
        'û' | 'ü' | 'ù' | 'ú' | 'ū' => 'u',
        'ÿ' | 'ý' => 'y',
        'š' => 's',
        'ž' => 'z',
        c => c,
    }
}

/// Minuscules, sans accents, chaque signe devient une seule espace. « R.E.P.O. » donne « repo ».
pub(crate) fn plie(s: &str) -> String {
    let mut out = String::new();
    for c in s.to_lowercase().chars() {
        match c {
            '\'' | '’' | '™' | '®' | '©' | '.' => {}
            'œ' => out.push_str("oe"),
            'æ' => out.push_str("ae"),
            c if c.is_alphanumeric() => out.push(sans_accent(c)),
            _ if !out.is_empty() && !out.ends_with(' ') => out.push(' '),
            _ => {}
        }
    }
    out.truncate(out.trim_end().len());
    out
}

fn initiales(nom: &str, chiffres: bool) -> String {
    let romain = |m: &str| Some(["ii", "iii", "iv", "v", "vi", "vii", "viii"].iter().position(|r| *r == m)? + 2);
    nom.split(' ')
        .map(|m| match romain(m) {
            Some(n) if chiffres => n.to_string(),
            None if m.starts_with(|c: char| c.is_ascii_digit()) => m.to_string(),
            _ => m.chars().take(1).collect(),
        })
        .collect()
}

/// Rien si le jeu ne correspond pas ; sinon, plus c'est petit, mieux ça correspond. `q` est déjà pliée.
pub(crate) fn score(nom: &str, q: &str) -> Option<u8> {
    let n = plie(nom);
    let colle = |s: &str| s.replace(' ', "");
    let qc = colle(q);
    if qc.is_empty() || n == q {
        Some(0)
    } else if n.starts_with(q) {
        Some(1)
    } else if n.contains(&format!(" {q}")) {
        Some(2)
    } else if qc.chars().count() >= 2 && (initiales(&n, true).starts_with(&qc) || initiales(&n, false).starts_with(&qc)) {
        Some(3)
    } else if colle(&n).contains(&qc) || q.split(' ').all(|m| n.contains(m)) {
        Some(4)
    } else {
        None
    }
}
