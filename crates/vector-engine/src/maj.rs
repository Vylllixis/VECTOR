//! Mise à jour depuis la page officielle des versions. Rien n'est envoyé, hormis la demande elle-même.
//! Le fichier reçu n'est gardé que si sa taille et son empreinte sont celles que GitHub annonce.
use crate::win::{http_get, sha256, NetError, Server};
use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc};
use std::time::Duration;

const REPO: &str = "Vylllixis/VECTOR";
/// L'installateur fait moins de 10 Mo : au-delà de cette borne, ce n'est pas lui.
const MAX_SETUP: u64 = 100 << 20;
const MAX_ANSWER: usize = 1 << 20;
/// Caractères gardés des nouveautés : la fenêtre renvoie vers la page pour le reste.
const MAX_NOTES: usize = 8000;

/// Où chercher. L'adresse n'est jamais fournie par l'interface.
#[derive(Clone, Copy, Debug)]
pub struct Source {
    api: Server,
    files: Server,
}
impl Source {
    pub fn github() -> Self {
        Self {
            api: Server::secure("api.github.com"),
            files: Server::secure("github.com"),
        }
    }
    /// Serveur d'essai, sur cette machine seulement.
    pub fn local(port: u16) -> Self {
        let s = Server::local(port);
        Self { api: s, files: s }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Release {
    pub version: String,
    pub size: u64,
    /// Nouveautés, en texte : l'interface n'en affiche jamais le contenu comme une page.
    pub notes: String,
    #[serde(skip)]
    sha256: String,
}
impl Release {
    fn file(&self) -> String {
        format!("VECTOR-Setup-{}.exe", self.version)
    }
}

/// « 0.8.2 » et rien d'autre : ce texte sert ensuite à former une adresse et un nom de fichier.
fn numbers(v: &str) -> Option<[u32; 3]> {
    let mut p = v.split('.').map(|n| {
        let plain = !n.is_empty() && n.len() <= 6 && n.bytes().all(|b| b.is_ascii_digit());
        n.parse().ok().filter(|_| plain)
    });
    let out = [p.next()??, p.next()??, p.next()??];
    p.next().is_none().then_some(out)
}

/// Version annoncée par GitHub, si elle est plus récente que `current`.
pub fn read_answer(text: &str, current: &str) -> Result<Option<Release>, String> {
    const ODD: &str = "La réponse de GitHub n’est pas celle attendue. Réessayez plus tard.";
    let v: serde_json::Value = serde_json::from_str(text).map_err(|_| ODD)?;
    let version = v["tag_name"].as_str().and_then(|t| t.strip_prefix('v'));
    let version = version.ok_or(ODD)?;
    let (new, now) = (numbers(version).ok_or(ODD)?, numbers(current).ok_or(ODD)?);
    if new <= now || v["draft"] == true || v["prerelease"] == true {
        return Ok(None);
    }
    let mut r = Release {
        version: version.into(),
        size: 0,
        notes: v["body"]
            .as_str()
            .unwrap_or("")
            .chars()
            .take(MAX_NOTES)
            .collect(),
        sha256: String::new(),
    };
    let name = r.file();
    let assets = v["assets"].as_array().ok_or(ODD)?;
    let file = assets.iter().find(|a| a["name"] == *name).ok_or(ODD)?;
    r.size = file["size"]
        .as_u64()
        .filter(|s| (1..=MAX_SETUP).contains(s))
        .ok_or(ODD)?;
    let digest = file["digest"]
        .as_str()
        .and_then(|d| d.strip_prefix("sha256:"));
    r.sha256 = digest
        .filter(|d| d.len() == 64 && d.bytes().all(|b| b.is_ascii_hexdigit()))
        .ok_or("GitHub ne donne pas l’empreinte de la nouvelle version : elle ne peut pas être vérifiée. Passez par la page des versions.")?
        .to_lowercase();
    Ok(Some(r))
}

fn explain(e: NetError) -> String {
    match e {
        NetError::Status(404) => "GitHub ne donne pas accès aux versions de VECTOR pour le moment.",
        NetError::Status(403 | 429) => "GitHub reçoit trop de demandes de cette connexion. Réessayez dans une heure.",
        NetError::Status(_) => "GitHub ne répond pas correctement. Réessayez plus tard.",
        NetError::Cancelled => "Mise à jour annulée.",
        NetError::TooLong => "Le fichier reçu n’est pas celui attendu : il n’a pas été gardé.",
        NetError::Failed => "Connexion à GitHub impossible ou interrompue. Vérifiez votre accès à Internet, puis réessayez.",
    }
    .into()
}

/// Demande faite dans un fil à part : un réseau figé, que Windows attend une vingtaine de secondes, n'empêche
/// pas de renoncer. `on` est donc appelé même quand rien n'arrive.
fn get(
    s: Server,
    path: String,
    max: usize,
    on: &mut dyn FnMut(u64) -> bool,
) -> Result<Vec<u8>, NetError> {
    let (tx, rx) = mpsc::channel();
    let left = Arc::new(AtomicBool::new(false));
    let gone = left.clone();
    std::thread::Builder::new()
        .spawn(move || {
            let r = http_get(&s, &path, max, &mut |n| {
                let _ = tx.send(Err(n as u64));
                !gone.load(Ordering::Acquire)
            });
            let _ = tx.send(Ok(r));
        })
        .map_err(|_| NetError::Failed)?;
    let mut read = 0;
    loop {
        match rx.recv_timeout(Duration::from_millis(100)) {
            Ok(Ok(r)) => return r,
            Ok(Err(n)) => read = n,
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            Err(mpsc::RecvTimeoutError::Disconnected) => return Err(NetError::Failed),
        }
        if !on(read) {
            left.store(true, Ordering::Release); // ce fil s'arrêtera seul, sans rien écrire
            return Err(NetError::Cancelled);
        }
    }
}

pub fn check(from: &Source, current: &str) -> Result<Option<Release>, String> {
    check_while(from, current, &mut || true)
}
/// Même recherche, abandonnée dès que `go` répond faux.
pub fn check_while(
    from: &Source,
    current: &str,
    go: &mut dyn FnMut() -> bool,
) -> Result<Option<Release>, String> {
    let path = format!("/repos/{REPO}/releases/latest");
    let text = get(from.api, path, MAX_ANSWER, &mut |_| go()).map_err(explain)?;
    read_answer(&String::from_utf8_lossy(&text), current)
}

/// Télécharge dans `dir` et vérifie avant d'écrire. `on` reçoit les octets lus et peut renoncer à tout instant.
pub fn download(
    from: &Source,
    r: &Release,
    dir: &Path,
    on: &mut dyn FnMut(u64) -> bool,
) -> Result<PathBuf, String> {
    let path = format!("/{REPO}/releases/download/v{}/{}", r.version, r.file());
    let data = get(from.files, path, r.size as usize, on).map_err(|e| match e {
        NetError::Status(404) => "Le fichier de cette version n’est plus sur GitHub : elle a peut-être été retirée. Réessayez dans quelques minutes.".into(),
        e => explain(e),
    })?;
    if data.len() as u64 != r.size || sha256(&data) != r.sha256 {
        return Err("Le fichier reçu n’a pas l’empreinte annoncée : il n’a pas été gardé. Réessayez, ou passez par la page des versions.".into());
    }
    let file = dir.join(r.file());
    fs::create_dir_all(dir)
        .and_then(|()| fs::write(&file, &data))
        .map_err(|e| format!("La mise à jour n’a pas pu être écrite sur le disque. {e}"))?;
    Ok(file)
}

/// Efface l'installateur d'une mise à jour terminée.
pub fn clean(dir: &Path) {
    let _ = fs::remove_dir_all(dir);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;

    fn answer(tag: &str, size: usize, digest: &str) -> String {
        let name = format!("VECTOR-Setup-{}.exe", tag.trim_start_matches('v'));
        serde_json::json!({ "tag_name": tag, "draft": false, "prerelease": false,
            "assets": [{ "name": name, "size": size, "digest": digest }] })
        .to_string()
    }
    fn digest(d: &[u8]) -> String {
        format!("sha256:{}", sha256(d))
    }

    /// Serveur d'un seul essai : répond à chaque demande par l'entrée suivante.
    fn serve(answers: Vec<(u16, Vec<u8>)>) -> (Source, std::thread::JoinHandle<Vec<String>>) {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let from = Source::local(l.local_addr().unwrap().port());
        let t = std::thread::spawn(move || {
            let mut asked = Vec::new();
            for (code, body) in answers {
                let (mut s, _) = l.accept().unwrap();
                let (mut head, mut b) = (Vec::new(), [0; 1024]);
                while !head.ends_with(b"\r\n\r\n") {
                    let n = s.read(&mut b).unwrap();
                    head.extend_from_slice(&b[..n]);
                }
                asked.push(String::from_utf8(head).unwrap());
                // 302 : le corps est l'adresse suivante. 206 : connexion coupée avant la fin annoncée.
                let len = body.len() + if code == 206 { 5000 } else { 0 };
                let to = match code {
                    302 => format!("Location: {}\r\n", String::from_utf8_lossy(&body)),
                    _ => String::new(),
                };
                let code = if code == 206 { 200 } else { code };
                let _ = write!(
                    s,
                    "HTTP/1.1 {code} X\r\n{to}Content-Length: {len}\r\nConnection: close\r\n\r\n"
                );
                let _ = s.write_all(&body);
            }
            asked
        });
        (from, t)
    }

    /// GitHub renvoie vers un autre serveur ; une connexion coupée ne laisse rien.
    #[test]
    fn redirection_suivie_et_coupure_refusee() {
        let dir = std::env::temp_dir().join(format!("vector-maj-r-{}", std::process::id()));
        clean(&dir);
        let good = vec![9u8; 20_000];
        let (from, t) = serve(vec![
            (206, good[..15_000].to_vec()),
            (302, b"/ailleurs".to_vec()),
            (200, good.clone()),
        ]);
        let r = Release {
            version: "9.0.0".into(),
            size: good.len() as u64,
            notes: String::new(),
            sha256: sha256(&good),
        };
        assert!(download(&from, &r, &dir, &mut |_| true).is_err());
        assert!(!dir.exists());
        let f = download(&from, &r, &dir, &mut |_| true).unwrap();
        assert_eq!(fs::read(f).unwrap(), good);
        assert!(t.join().unwrap()[2].starts_with("GET /ailleurs "));
        clean(&dir);
    }

    /// Réseau figé au milieu d'un téléchargement, ou avant toute réponse.
    #[test]
    fn annulation_immediate_meme_si_rien_n_arrive() {
        for start in [
            &b""[..],
            b"HTTP/1.1 200 X\r\nContent-Length: 9000\r\n\r\nabc",
        ] {
            let l = TcpListener::bind("127.0.0.1:0").unwrap();
            let from = Source::local(l.local_addr().unwrap().port());
            let (done, wait) = mpsc::channel::<()>();
            let t = std::thread::spawn(move || {
                let (mut s, _) = l.accept().unwrap();
                // La demande d'abord : Windows rejette une réponse arrivée avant elle.
                let (mut head, mut b) = (Vec::new(), [0; 1024]);
                while !head.ends_with(b"\r\n\r\n") {
                    let n = s.read(&mut b).unwrap();
                    head.extend_from_slice(&b[..n]);
                }
                let _ = s.write_all(start);
                let _ = wait.recv();
            });
            let r = Release {
                version: "9.0.0".into(),
                size: 9000,
                notes: String::new(),
                sha256: String::new(),
            };
            let dir = std::env::temp_dir().join(format!("vector-maj-f-{}", std::process::id()));
            let t0 = std::time::Instant::now();
            let mut go = |_| t0.elapsed() < Duration::from_millis(400);
            let e = download(&from, &r, &dir, &mut go).unwrap_err();
            assert!(e.contains("annulée"), "{e}");
            assert!(t0.elapsed() < Duration::from_secs(3) && !dir.exists());
            drop(done);
            t.join().unwrap();
        }
    }

    #[test]
    fn version_retiree_dite() {
        let (from, t) = serve(vec![(404, Vec::new())]);
        let r = Release {
            version: "9.0.0".into(),
            size: 1,
            notes: String::new(),
            sha256: String::new(),
        };
        let e = download(&from, &r, Path::new("jamais"), &mut |_| true).unwrap_err();
        assert!(e.contains("retirée"), "{e}");
        t.join().unwrap();
    }

    #[test]
    fn empreinte_connue() {
        assert_eq!(
            sha256(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn seule_une_version_plus_recente_est_proposee() {
        let d = digest(b"x");
        let new = |tag: &str| read_answer(&answer(tag, 1, &d), "0.9.2").unwrap().is_some();
        assert!(new("v0.9.3") && new("v0.10.0") && new("v1.0.0"));
        assert!(!new("v0.9.2") && !new("v0.9.1") && !new("v0.8.9"));
        for (from, to) in [
            ("\"draft\":false", "\"draft\":true"),
            ("\"prerelease\":false", "\"prerelease\":true"),
        ] {
            let t = answer("v1.0.0", 1, &d).replace(from, to);
            assert_eq!(read_answer(&t, "0.9.2"), Ok(None));
        }
    }

    #[test]
    fn nouveautes_gardees_sans_exces() {
        let d = digest(b"x");
        let notes = |body: serde_json::Value| {
            let mut v: serde_json::Value = serde_json::from_str(&answer("v1.0.0", 1, &d)).unwrap();
            v["body"] = body;
            read_answer(&v.to_string(), "0.9.0").unwrap().unwrap().notes
        };
        assert_eq!(notes("### Ajouté\n- é".into()), "### Ajouté\n- é");
        assert_eq!(notes("é".repeat(20_000).into()).chars().count(), MAX_NOTES);
        assert_eq!(notes(serde_json::Value::Null), "");
        assert_eq!(notes(3.into()), "");
    }

    #[test]
    fn reponse_douteuse_refusee() {
        let d = digest(b"x");
        let bad = |t: &str| assert!(read_answer(t, "0.9.0").is_err(), "{t}");
        bad("");
        bad("{}");
        for tag in [
            "1.0.0",
            "v1.0",
            "v1.0.0.0",
            "v1.0.0-rc1",
            "v1.0.+1",
            "v../../x",
            "v1.0.99999999",
        ] {
            bad(&answer(tag, 1, &d));
        }
        bad(&answer("v1.0.0", 0, &d));
        bad(&answer("v1.0.0", 200 << 20, &d));
        bad(&answer("v1.0.0", 1, "sha256:abc"));
        bad(&answer("v1.0.0", 1, &d.replace("sha256", "md5")));
        bad(&answer("v1.0.0", 1, &d).replace("VECTOR-Setup-1.0.0", "Autre"));
    }

    #[test]
    fn telecharge_verifie_puis_efface() {
        let dir = std::env::temp_dir().join(format!("vector-maj-{}", std::process::id()));
        clean(&dir);
        let good: Vec<u8> = (0..300_000u32).map(|i| i as u8).collect();
        let mut wrong = good.clone();
        wrong[1234] ^= 1;
        let info = answer("v9.0.0", good.len(), &digest(&good));
        let longer = [good.clone(), vec![0; 10]].concat();
        let (from, t) = serve(vec![
            (200, info.into_bytes()),
            (200, wrong),
            (200, good[..1000].to_vec()),
            (200, longer),
            (500, Vec::new()),
            (200, good.clone()),
            (200, good.clone()),
            (404, Vec::new()),
        ]);
        let r = check(&from, "0.9.0").unwrap().unwrap();
        for why in ["empreinte", "empreinte", "pas été gardé", "ne répond pas"] {
            let e = download(&from, &r, &dir, &mut |_| true).unwrap_err();
            assert!(e.contains(why), "{e}");
        }
        assert!(download(&from, &r, &dir, &mut |n| n < 100_000)
            .unwrap_err()
            .contains("annulée"));
        assert!(!dir.exists(), "rien n'est écrit avant la vérification");
        let mut last = 0;
        let f = download(&from, &r, &dir, &mut |n| {
            last = n;
            true
        })
        .unwrap();
        assert_eq!(
            (fs::read(&f).unwrap(), last),
            (good.clone(), good.len() as u64)
        );
        assert!(f.ends_with("VECTOR-Setup-9.0.0.exe"));
        assert!(check(&from, "0.9.0").unwrap_err().contains("pas accès"));
        clean(&dir);
        assert!(!dir.exists());
        let asked = t.join().unwrap();
        assert!(asked[0].starts_with("GET /repos/Vylllixis/VECTOR/releases/latest "));
        assert!(asked[1]
            .starts_with("GET /Vylllixis/VECTOR/releases/download/v9.0.0/VECTOR-Setup-9.0.0.exe "));
        // Rien d'autre que le nom du programme et sa version n'accompagne la demande.
        for a in &asked {
            let names: Vec<_> = a
                .lines()
                .skip(1)
                .filter_map(|l| l.split_once(':'))
                .map(|l| l.0.to_lowercase())
                .collect();
            assert!(
                names
                    .iter()
                    .all(|n| ["host", "user-agent", "connection", "accept"].contains(&n.as_str())),
                "{a}"
            );
        }
    }
}
