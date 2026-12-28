//! Le français ou l'anglais, pour tout ce que l'outil dit et écrit. Un projet choisit avec `langue` dans `memoire.toml`.

/// Un texte fixe, dans la langue du projet.
macro_rules! t {
    ($fr:expr, $en:expr) => {
        if crate::langue::anglais() { $en } else { $fr }
    };
}

/// Comme `format!`, avec le modèle français puis le modèle anglais.
macro_rules! f {
    ($fr:literal, $en:literal $($suite:tt)*) => {
        if crate::langue::anglais() { format!($en $($suite)*) } else { format!($fr $($suite)*) }
    };
}

use std::sync::atomic::{AtomicBool, Ordering};

static ANGLAIS: AtomicBool = AtomicBool::new(false);

pub fn choisir(anglais: bool) {
    ANGLAIS.store(anglais, Ordering::Relaxed);
}

pub fn anglais() -> bool {
    ANGLAIS.load(Ordering::Relaxed)
}

/// `langue = "en"` ou `"fr"` ; rien si le projet ne dit rien.
pub fn lire(mot: &str) -> Result<Option<bool>, String> {
    match mot {
        "" => Ok(None),
        "en" | "anglais" | "english" => Ok(Some(true)),
        "fr" | "français" | "francais" | "french" => Ok(Some(false)),
        _ => Err(f!("memoire.toml : langue = « {mot} » inconnue, choisis fr ou en", "memoire.toml: langue = “{mot}” unknown, choose fr or en")),
    }
}
