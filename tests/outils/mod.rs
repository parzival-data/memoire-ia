#![allow(dead_code)]
//! Un dossier d'essai, supprimé à la fin.

use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

/// `MEMOIRE_PROGRAMME` permet d'essayer un programme déjà construit, par exemple sur une autre machine.
pub fn programme() -> Command {
    Command::new(std::env::var("MEMOIRE_PROGRAMME").unwrap_or(env!("CARGO_BIN_EXE_memoire").into()))
}

pub struct Essai(PathBuf);

impl Essai {
    pub fn nouveau(nom: &str) -> Essai {
        // Un numéro de processus resert, et le programme garde sous ce chemin ce qu'il a déjà dit sans Git.
        let instant = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() % 100_000_000;
        let d = std::env::temp_dir().join(format!("memoire-{}-{instant}-{nom}", std::process::id()));
        fs::create_dir_all(&d).unwrap();
        // Le même chemin que celui affiché par le programme : /var est un lien sur Mac.
        Essai(if cfg!(windows) { d } else { d.canonicalize().unwrap() })
    }

    pub fn chemin(&self, nom: &str) -> PathBuf {
        self.0.join(nom)
    }

    pub fn racine(&self) -> String {
        self.0.to_string_lossy().replace('\\', "/")
    }

    pub fn ecrire(&self, nom: &str, texte: &str) {
        let f = self.chemin(nom);
        fs::create_dir_all(f.parent().unwrap()).unwrap();
        fs::write(f, texte).unwrap();
    }

    pub fn lire(&self, nom: &str) -> String {
        fs::read_to_string(self.chemin(nom)).unwrap()
    }

    pub fn note(&self, chemin: &str, champs: &str, texte: &str) {
        let titre = chemin.rsplit('/').next().unwrap();
        self.ecrire(&format!("{chemin}.md"), &format!("---\nresume: Résumé de {titre}\nmaj: 2026-06-01\n{champs}---\n# {titre}\n\n{texte}\n"));
    }

    pub fn projet(&self, nom: &str, acces: &[&str], relies: &[&str]) {
        let mut t = format!("[projet]\nnom = \"{nom}\"\nacces = {acces:?}\n");
        for p in relies {
            t += &format!("[[projets]]\nnom = \"{p}\"\nchemin = \"../{p}\"\n");
        }
        self.ecrire(&format!("{nom}/memoire.toml"), &t);
        self.ecrire(&format!("{nom}/AGENTS.md"), "# Règles\n\nPour trouver : `memoire chercher`.\n");
        self.ecrire(&format!("{nom}/ETAT.md"), "# État\n");
    }

    pub fn commit(&self, nom: &str) {
        for mots in [&["init", "-q", "-b", "main"][..], &["config", "user.email", "t@example.com"], &["add", "-A"],
                     &["commit", "-q", "--allow-empty", "-m", "x"]] {
            let r = Command::new("git").args(["-c", "user.name=t", "-c", "core.autocrlf=false"])
                .args(mots).current_dir(self.chemin(nom)).output().unwrap();
            assert!(r.status.success(), "{}", String::from_utf8_lossy(&r.stderr));
        }
    }

    /// Ce que dit le contrôle de fin de réponse.
    pub fn fin(&self, nom: &str) -> String {
        let mut p = programme().arg("--racine").arg(self.chemin(nom)).arg("fin").env("MEMOIRE_JOUR", "2026-06-15")
            .stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
        p.stdin.take().unwrap().write_all(br#"{"session_id": "s"}"#).unwrap();
        String::from_utf8(p.wait_with_output().unwrap().stdout).unwrap()
    }

    /// Code, puis sortie et erreurs réunies.
    pub fn lancer(&self, nom: &str, mots: &[&str]) -> (i32, String) {
        let r = programme().arg("--racine").arg(self.chemin(nom)).args(mots)
            .env("MEMOIRE_JOUR", "2026-06-15").stdin(std::process::Stdio::null()).output().unwrap();
        let texte = String::from_utf8_lossy(&r.stdout).into_owned() + &String::from_utf8_lossy(&r.stderr);
        (r.status.code().unwrap(), texte)
    }
}

impl Drop for Essai {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Git dans un dossier de l'essai.
pub fn git(e: &Essai, dossier: &str, mots: &[&str]) {
    let r = Command::new("git").args(["-c", "user.name=t", "-c", "user.email=t@example.com", "-c", "core.autocrlf=false"])
        .args(mots).current_dir(e.chemin(dossier)).output().unwrap();
    assert!(r.status.success(), "{mots:?} {}", String::from_utf8_lossy(&r.stderr));
}

/// La fin d'une réponse, dans une conversation nommée.
pub fn session(e: &Essai, nom: &str, session: &str) -> String {
    let mut p = programme().arg("--racine").arg(e.chemin(nom)).arg("fin").env("MEMOIRE_JOUR", "2026-06-15")
        .stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
    p.stdin.take().unwrap().write_all(format!("{{\"session_id\": \"{session}\"}}").as_bytes()).unwrap();
    String::from_utf8(p.wait_with_output().unwrap().stdout).unwrap()
}
