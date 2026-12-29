//! Les sous-commandes. Chacune rend son code de sortie.

use crate::calcul::*;
use crate::systeme::*;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::time::Instant;
use windows_sys::Win32::UI::Input::XboxController::{XINPUT_GAMEPAD, XINPUT_STATE};

pub const OK: u8 = 0;
pub const ECHEC: u8 = 1;
pub const DOUBLE: u8 = 2;
pub const NON_CONCLUANT: u8 = 3;
pub const INTERROMPU: u8 = 130;

type Resultat = Result<u8, String>;

fn gauche(g: &XINPUT_GAMEPAD) -> Point {
    (normaliser(g.sThumbLX), normaliser(g.sThumbLY))
}

fn droit(g: &XINPUT_GAMEPAD) -> Point {
    (normaliser(g.sThumbRX), normaliser(g.sThumbRY))
}

fn exiger(slot: u32) -> Result<XINPUT_STATE, String> {
    etat(slot).ok_or(format!("aucune manette à l'emplacement XInput {slot}"))
}

fn code(interrompu: bool, sinon: u8) -> u8 {
    if interrompu {
        println!("Interrompu par Ctrl+C : bilan partiel.");
        INTERROMPU
    } else {
        sinon
    }
}

/// Appelle `lecture` à chaque échéance ; rend vrai si Ctrl+C a interrompu.
fn echantillonner(duree: f64, hz: f64, mut lecture: impl FnMut(f64)) -> Result<bool, String> {
    let mut rythme = Rythme::nouveau(duree, hz, false)?;
    loop {
        match rythme.attendre()? {
            Reveil::Tic => lecture(rythme.debut.elapsed().as_secs_f64()),
            Reveil::Messages => {}
            Reveil::Fin => return Ok(false),
            Reveil::Interrompu => return Ok(true),
        }
    }
}

fn nom_type(t: u8) -> String {
    if t == 1 { "manette".into() } else { format!("inconnu ({t})") }
}

fn nom_sous_type(t: u8) -> String {
    let nom = match t {
        0 => "inconnu",
        1 => "gamepad",
        2 => "volant",
        3 => "stick arcade",
        4 => "manche de vol",
        5 => "tapis de danse",
        6 | 7 | 11 => "guitare",
        8 => "batterie",
        19 => "borne arcade",
        _ => return format!("autre ({t})"),
    };
    nom.into()
}

pub fn liste() -> Resultat {
    println!("Emplacements XInput");
    let mut occupes = Vec::new();
    for slot in 0..4 {
        match (etat(slot), capacites(slot)) {
            (Some(e), c) => {
                occupes.push(slot);
                let (t, s) = c.map_or(("?".into(), "?".into()), |c| {
                    (nom_type(c.Type), nom_sous_type(c.SubType))
                });
                println!("  {slot} : occupé, type {t}, sous-type {s}, paquet {}", e.dwPacketNumber);
            }
            _ => println!("  {slot} : libre"),
        }
    }

    println!("\nPériphériques de jeu HID (page 1, usages 4 et 5)");
    let hid = peripheriques_jeu()?;
    for p in &hid {
        let usage = if p.usage == 4 { "joystick" } else { "manette" };
        let ig = if p.ig { "IG_ présent (aussi vue par XInput)" } else { "sans IG_" };
        println!("  VID_{:04X}&PID_{:04X}, usage {} ({usage}), {ig}", p.vid, p.pid, p.usage);
    }
    if hid.is_empty() {
        println!("  aucun");
    }

    println!("\nDiagnostic de double entrée");
    match occupes.len() {
        0 => println!("  Aucune manette XInput."),
        1 => println!("  Un seul emplacement occupé : pas de doublon XInput."),
        n => println!(
            "  ATTENTION : {n} emplacements occupés {occupes:?}. Un jeu peut lire la manette\n  \
             physique et la sortie virtuelle. La commande « double » le vérifie en mouvement."
        ),
    }
    if hid.iter().any(|p| (p.vid, p.pid) == (0x045E, 0x028E)) {
        println!(
            "  VID_045E&PID_028E présent : identité par défaut d'une manette X360 virtuelle ViGEm,\n  \
             mais aussi celle d'une vraie manette Xbox 360 filaire. Elle ne prouve rien seule."
        );
    } else {
        println!(
            "  VID_045E&PID_028E absent : pas de X360 virtuelle ViGEm à l'identité par défaut."
        );
    }
    println!("  L'API XInput publique ne dit pas quel VID/PID occupe quel emplacement.");
    Ok(OK)
}

fn ligne_etat(e: &XINPUT_STATE) -> String {
    let g = &e.Gamepad;
    let stick = |nom, x: i16, y: i16| {
        let p = (normaliser(x), normaliser(y));
        format!("{nom} {x:6} {y:6} {:+.3} {:+.3} n{:.3} {:4.0}°", p.0, p.1, norme(p), angle(p))
    };
    format!(
        "{} | {} | LT{:3} RT{:3} | {}",
        stick("G", g.sThumbLX, g.sThumbLY),
        stick("D", g.sThumbRX, g.sThumbRY),
        g.bLeftTrigger,
        g.bRightTrigger,
        noms_boutons(g.wButtons)
    )
}

pub fn lire(slot: u32, duree: f64, hz: f64) -> Resultat {
    exiger(slot)?;
    println!("Stick : brut x y, normalisé x y, n = norme, angle (0° droite, 90° haut).");
    let console = largeur_console().is_some();
    let mut precedente = String::new();
    let interrompu = echantillonner(duree, hz, |_| {
        let ligne = etat(slot).map_or("manette déconnectée".into(), |e| ligne_etat(&e));
        if ligne == precedente {
            return;
        }
        if console {
            // Relue à chaque fois : la fenêtre peut être redimensionnée.
            let l = largeur_console().unwrap_or(80) - 1;
            let visible: String = ligne.chars().take(l).collect();
            print!("\r{visible:<l$}");
            let _ = std::io::stdout().flush();
        } else {
            println!("{ligne}"); // sortie redirigée : une ligne par changement
        }
        precedente = ligne;
    })?;
    if console {
        println!();
    }
    Ok(code(interrompu, if etat(slot).is_some() { OK } else { ECHEC }))
}

struct Echantillon {
    t: f64,
    e: XINPUT_STATE,
    s: XINPUT_STATE,
}

fn ecrire_csv(fichier: File, donnees: &[Echantillon]) -> std::io::Result<()> {
    let mut f = BufWriter::new(fichier);
    write!(f, "t_ms")?;
    for cote in ["entree", "sortie"] {
        for champ in ["paquet", "lx", "ly", "rx", "ry"] {
            write!(f, ",{cote}_{champ}")?;
        }
    }
    writeln!(f)?;
    for d in donnees {
        write!(f, "{:.3}", d.t * 1000.0)?;
        for x in [&d.e, &d.s] {
            let (g, r) = (gauche(&x.Gamepad), droit(&x.Gamepad));
            write!(f, ",{},{:.6},{:.6},{:.6},{:.6}", x.dwPacketNumber, g.0, g.1, r.0, r.1)?;
        }
        writeln!(f)?;
    }
    f.flush()
}

fn bilan_stick(nom: &str, paires: &[(Point, Point)], hz: f64) {
    println!("\nStick {nom}");
    let ecarts: Vec<f64> = paires.iter().map(|p| ecart(p.0, p.1)).collect();
    let Some(s) = statistiques(&ecarts) else { return };
    println!(
        "  écart   moyenne {:.4}  médiane {:.4}  P95 {:.4}  P99 {:.4}  max {:.4}",
        s.moyenne, s.mediane, s.p95, s.p99, s.max
    );
    let axes = |f: fn(&(Point, Point)) -> Point| {
        let x = min_max(paires.iter().map(|p| f(p).0));
        let y = min_max(paires.iter().map(|p| f(p).1));
        format!("x [{:+.3} ; {:+.3}]  y [{:+.3} ; {:+.3}]", x.0, x.1, y.0, y.1)
    };
    println!("  entrée  {}", axes(|p| p.0));
    println!("  sortie  {}", axes(|p| p.1));
    let (e, s) = (
        norme_max_par_secteur(paires.iter().map(|p| p.0)),
        norme_max_par_secteur(paires.iter().map(|p| p.1)),
    );
    println!("  norme max par secteur (entrée / sortie, - si non visité)");
    let v = |m: Option<f64>| m.map_or("-".into(), |m| format!("{m:.3}"));
    for i in 0..8 {
        println!("    {:<12} {:>5} / {:>5}", SECTEURS[i], v(e[i]), v(s[i]));
    }

    // Verdict sur les positions tenues (50 ms) hors du centre : le décalage n'y joue plus.
    let Some((part, n)) = part_differente(paires, (hz * 0.05).ceil() as usize) else {
        println!("  Non concluant : aucune position tenue hors du centre (norme > 0.1).");
        return;
    };
    let verdict = if part >= 0.01 {
        "la sortie DIFFÈRE de l'entrée"
    } else {
        "sortie identique à l'entrée"
    };
    println!(
        "  Bilan : {verdict} ({:.1} % de {n} lectures tenues à plus de {SEUIL_ECART} d'écart).",
        part * 100.0
    );
}

pub fn comparer(entree: u32, sortie: u32, csv: Option<&str>, duree: f64, hz: f64) -> Resultat {
    exiger(entree)?;
    exiger(sortie)?;
    if entree == sortie {
        println!(
            "Même emplacement des deux côtés : autocontrôle de l'outil, écart attendu quasi nul."
        );
    }
    let fichier = csv
        .map(|c| File::create_new(c).map_err(|e| format!("création de « {c} » impossible : {e}")))
        .transpose()?;
    println!(
        "Comparaison de {entree} (entrée) et {sortie} (sortie) pendant {duree} s à {hz} Hz..."
    );

    let (mut donnees, mut perdus) = (Vec::new(), 0u32);
    let interrompu = echantillonner(duree, hz, |t| match (etat(entree), etat(sortie)) {
        (Some(e), Some(s)) => donnees.push(Echantillon { t, e, s }),
        _ => perdus += 1,
    })?;
    println!("{} échantillons, {perdus} perdus (manette déconnectée).", donnees.len());
    for (nom, stick) in [("gauche", gauche as fn(&XINPUT_GAMEPAD) -> Point), ("droit", droit)] {
        let paires: Vec<_> =
            donnees.iter().map(|d| (stick(&d.e.Gamepad), stick(&d.s.Gamepad))).collect();
        bilan_stick(nom, &paires, hz);
    }
    if !donnees.is_empty() {
        let n = donnees.len();
        let differents = donnees.iter().filter(|d| d.e.Gamepad.wButtons != d.s.Gamepad.wButtons);
        println!("\nBoutons : {} lecture(s) différentes sur {n}.", differents.count());
        for (i, nom) in [(4, "LT"), (5, "RT")] {
            let ecart =
                donnees.iter().map(|d| (axes(&d.e.Gamepad)[i] - axes(&d.s.Gamepad)[i]).abs());
            println!("{nom} : écart maximal {:.3}.", ecart.fold(0.0, f64::max));
        }
    }
    println!(
        "\nLimite : la sortie suit l'entrée avec un retard non mesuré ici. En mouvement, une partie\n\
         de l'écart vient de ce décalage ; tenez quelques positions pour juger la courbe."
    );
    if let Some(f) = fichier {
        ecrire_csv(f, &donnees).map_err(|e| format!("écriture du CSV impossible : {e}"))?;
        println!("CSV écrit : {}", csv.unwrap_or_default());
    }
    Ok(code(interrompu, if donnees.is_empty() || perdus > 0 { ECHEC } else { OK }))
}

pub fn attendu(
    slot: u32,
    cote_droit: bool,
    cible: Point,
    tol: f64,
    duree: f64,
    hz: f64,
) -> Resultat {
    exiger(slot)?;
    let (mut points, mut perdus) = (Vec::new(), 0u32);
    let interrompu = echantillonner(duree, hz, |_| match etat(slot) {
        Some(e) => points.push(if cote_droit { droit(&e.Gamepad) } else { gauche(&e.Gamepad) }),
        None => perdus += 1,
    })?;
    let hors = points
        .iter()
        .filter(|p| (p.0 - cible.0).abs() > tol || (p.1 - cible.1).abs() > tol)
        .count();
    if !points.is_empty() {
        let x = min_max(points.iter().map(|p| p.0));
        let y = min_max(points.iter().map(|p| p.1));
        println!("Attendu ({:+.3} ; {:+.3}), tolérance {tol} par axe", cible.0, cible.1);
        println!("Observé x [{:+.3} ; {:+.3}]  y [{:+.3} ; {:+.3}]", x.0, x.1, y.0, y.1);
    }
    println!("{hors} lecture(s) hors tolérance sur {}, {perdus} perdue(s).", points.len());
    let conforme = hors == 0 && perdus == 0 && !points.is_empty();
    if !interrompu {
        println!("{}", if conforme { "CONFORME" } else { "NON CONFORME" });
    }
    Ok(code(interrompu, if conforme { OK } else { ECHEC }))
}

const AXES: [&str; 6] = ["LX", "LY", "RX", "RY", "LT", "RT"];

fn axes(g: &XINPUT_GAMEPAD) -> [f64; 6] {
    let (l, r) = (gauche(g), droit(g));
    let gachette = |v: u8| f64::from(v) / 255.0;
    [l.0, l.1, r.0, r.1, gachette(g.bLeftTrigger), gachette(g.bRightTrigger)]
}

pub fn double(duree: f64, hz: f64) -> Resultat {
    const SEUIL: f64 = 0.9;
    let slots: Vec<u32> = (0..4).filter(|s| etat(*s).is_some()).collect();
    println!("Emplacements occupés au départ : {slots:?}");
    if slots.is_empty() {
        println!("Non concluant : aucune manette.");
        return Ok(NON_CONCLUANT);
    }
    if slots.len() == 1 {
        println!("Un seul emplacement : pas de double entrée XInput possible.");
        return Ok(OK);
    }
    println!("Bougez les sticks d'UNE seule manette pendant {duree} s...");
    let mut series = vec![[const { Vec::<f64>::new() }; 6]; slots.len()];
    let interrompu = echantillonner(duree, hz, |_| {
        for (serie, slot) in series.iter_mut().zip(&slots) {
            // Déconnexion : valeurs neutres, pour garder les séries alignées.
            let valeurs = etat(*slot).map_or([0.0; 6], |e| axes(&e.Gamepad));
            for (s, v) in serie.iter_mut().zip(valeurs) {
                s.push(v);
            }
        }
    })?;

    let mut trouve = false;
    for i in 0..slots.len() {
        for j in i + 1..slots.len() {
            for (k, axe) in AXES.iter().enumerate() {
                let (a, b) = (&series[i][k], &series[j][k]);
                if !bouge(a) || !bouge(b) {
                    continue;
                }
                let Some((r, d)) = correlation_decalee(a, b, (hz * 0.1).ceil() as usize) else {
                    continue;
                };
                trouve |= r.abs() >= SEUIL;
                println!(
                    "  {} et {}, axe {axe} : corrélation {r:+.3} (décalage {:+.0} ms)",
                    slots[i],
                    slots[j],
                    d as f64 * 1000.0 / hz
                );
            }
        }
    }
    if trouve {
        println!(
            "DOUBLE ENTRÉE PROBABLE : deux emplacements bougent ensemble (|r| >= {SEUIL}). Normal quand\n\
             VECTOR émet, mais un jeu qui lit les deux recevra chaque mouvement en double."
        );
        return Ok(DOUBLE);
    }
    if !series.iter().flatten().any(|s| bouge(s)) {
        println!("Non concluant : aucun mouvement observé.");
        return Ok(code(interrompu, NON_CONCLUANT));
    }
    println!("Aucun mouvement corrélé entre emplacements.");
    Ok(code(interrompu, OK))
}

fn bilan_intervalles(instants: &[f64]) {
    let ms: Vec<f64> = instants.windows(2).map(|w| (w[1] - w[0]) * 1000.0).collect();
    match statistiques(&ms) {
        Some(s) => println!(
            "    intervalles (ms) : moyenne {:.3}  médiane {:.3}  P95 {:.3}  P99 {:.3}  max {:.3}  ({:.0}/s)",
            s.moyenne,
            s.mediane,
            s.p95,
            s.p99,
            s.max,
            1000.0 / s.moyenne
        ),
        None => println!("    pas assez d'événements pour des intervalles"),
    }
}

pub fn cadence(slot: u32, duree: f64, hz: f64) -> Resultat {
    let mut paquet = exiger(slot)?.dwPacketNumber;
    let connus = peripheriques_jeu()?;
    let ecoute = EcouteRaw::nouvelle()?;
    println!("Mesure de l'emplacement {slot} pendant {duree} s, {hz} lectures/s demandées...");

    let (mut lectures, mut changements) = (Vec::new(), Vec::new());
    let (mut avance, mut perdues) = (0u64, 0u32);
    // Un compte par périphérique : Raw Input ne connaît pas les emplacements XInput.
    let mut messages: Vec<(_, Vec<f64>)> = Vec::new();
    let mut rythme = Rythme::nouveau(duree, hz, true)?;
    let debut: Instant = rythme.debut;
    let interrompu = loop {
        let reveil = rythme.attendre()?;
        ecoute.vider(|poignee| {
            let t = debut.elapsed().as_secs_f64();
            match messages.iter_mut().find(|m| m.0 == poignee) {
                Some(m) => m.1.push(t),
                None => messages.push((poignee, vec![t])),
            }
        });
        match reveil {
            Reveil::Tic => match etat(slot) {
                Some(e) => {
                    let t = debut.elapsed().as_secs_f64();
                    lectures.push(t);
                    if e.dwPacketNumber != paquet {
                        avance += u64::from(e.dwPacketNumber.wrapping_sub(paquet));
                        paquet = e.dwPacketNumber;
                        changements.push(t);
                    }
                }
                None => perdues += 1,
            },
            Reveil::Messages => {}
            Reveil::Fin => break false,
            Reveil::Interrompu => break true,
        }
    };

    println!("\n1. Lectures XInputGetState : {} réussies, {perdues} échouées", lectures.len());
    bilan_intervalles(&lectures);
    println!(
        "\n2. Changements de dwPacketNumber : {} observés, numéro avancé de {avance}",
        changements.len()
    );
    bilan_intervalles(&changements);
    println!("\n3. Messages WM_INPUT (usages 4 et 5)");
    if messages.is_empty() {
        println!("    aucun reçu");
    }
    for (poignee, instants) in &messages {
        match connus.iter().find(|p| p.poignee == *poignee) {
            Some(p) => print!("  VID_{:04X}&PID_{:04X}", p.vid, p.pid),
            None => print!("  périphérique apparu pendant la mesure"),
        }
        println!(" : {} messages", instants.len());
        bilan_intervalles(instants);
    }
    println!(
        "\nTrois mesures différentes : 1 est le rythme de cet outil ; 2 le rythme auquel l'état XInput\n\
         change, vu au mieux à la cadence de 1 ; 3 le rythme auquel Windows livre les rapports HID.\n\
         Aucune n'est une latence physique (du geste au jeu). Un stick immobile peut ne produire\n\
         aucun nouveau paquet : zéro changement ne signifie pas une manette en panne."
    );
    Ok(code(interrompu, if perdues == 0 { OK } else { ECHEC }))
}
