//! Seul module qui appelle Windows. Lecture seule : ni vibration, ni écriture vers la manette.

use crate::calcul::{est_xinput, vid_pid};
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicPtr, Ordering};
use std::time::{Duration, Instant};
use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, HWND};
use windows_sys::Win32::System::Console::{
    CONSOLE_SCREEN_BUFFER_INFO, CTRL_BREAK_EVENT, CTRL_C_EVENT, GetConsoleScreenBufferInfo,
    GetStdHandle, STD_OUTPUT_HANDLE, SetConsoleCtrlHandler,
};
use windows_sys::Win32::System::Threading::{
    CREATE_WAITABLE_TIMER_HIGH_RESOLUTION, CreateEventW, CreateWaitableTimerExW, SetEvent,
    SetWaitableTimer, TIMER_ALL_ACCESS,
};
use windows_sys::Win32::UI::Input::XboxController::{
    XINPUT_CAPABILITIES, XINPUT_STATE, XInputGetCapabilities, XInputGetState,
};
use windows_sys::Win32::UI::Input::{
    GetRawInputData, GetRawInputDeviceInfoW, GetRawInputDeviceList, RAWINPUTDEVICE,
    RAWINPUTDEVICELIST, RAWINPUTHEADER, RID_DEVICE_INFO, RID_HEADER, RIDEV_INPUTSINK, RIDEV_REMOVE,
    RIDI_DEVICEINFO, RIDI_DEVICENAME, RIM_TYPEHID, RegisterRawInputDevices,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DestroyWindow, DispatchMessageW, HWND_MESSAGE, MSG, MsgWaitForMultipleObjects,
    PM_REMOVE, PeekMessageW, QS_ALLINPUT, WM_INPUT,
};

const PAGE_BUREAU: u16 = 1;
/// Joystick et manette. Clavier (6) et souris (2) ne sont jamais demandés.
const USAGES_JEU: [u16; 2] = [4, 5];

pub fn etat(slot: u32) -> Option<XINPUT_STATE> {
    let mut e = XINPUT_STATE::default();
    // SAFETY: `e` est une structure valide, écrite par l'appel pendant sa durée.
    (unsafe { XInputGetState(slot, &mut e) } == 0).then_some(e)
}

pub fn capacites(slot: u32) -> Option<XINPUT_CAPABILITIES> {
    let mut c = XINPUT_CAPABILITIES::default();
    // SAFETY: `c` est une structure valide, écrite par l'appel pendant sa durée.
    (unsafe { XInputGetCapabilities(slot, 0, &mut c) } == 0).then_some(c)
}

pub struct Peripherique {
    pub poignee: HANDLE,
    pub usage: u16,
    pub vid: u16,
    pub pid: u16,
    pub ig: bool,
}

/// Périphériques HID de jeu connus de Raw Input. Le nom complet contient un identifiant
/// d'instance unique : il ne sort pas de cette fonction.
pub fn peripheriques_jeu() -> Result<Vec<Peripherique>, String> {
    let taille = size_of::<RAWINPUTDEVICELIST>() as u32;
    let mut n = 0;
    // SAFETY: tampon nul : seul le nombre est demandé, dans `n`.
    unsafe { GetRawInputDeviceList(null_mut(), &mut n, taille) };
    n += 8; // marge si un périphérique arrive entre les deux appels
    let mut liste = vec![RAWINPUTDEVICELIST::default(); n as usize];
    // SAFETY: `liste` contient exactement `n` éléments de la taille annoncée.
    let lus = unsafe { GetRawInputDeviceList(liste.as_mut_ptr(), &mut n, taille) };
    if lus == u32::MAX {
        return Err("GetRawInputDeviceList a échoué".into());
    }
    liste.truncate(lus as usize);
    Ok(liste
        .iter()
        .filter(|d| d.dwType == RIM_TYPEHID)
        .filter_map(|d| decrire(d.hDevice))
        .collect())
}

fn decrire(poignee: HANDLE) -> Option<Peripherique> {
    let mut taille = size_of::<RID_DEVICE_INFO>() as u32;
    let mut info = RID_DEVICE_INFO { cbSize: taille, ..Default::default() };
    // SAFETY: `info` est valide et `taille` est sa taille exacte.
    let r = unsafe {
        GetRawInputDeviceInfoW(poignee, RIDI_DEVICEINFO, (&raw mut info).cast(), &mut taille)
    };
    if r == u32::MAX || r == 0 {
        return None;
    }
    // SAFETY: l'appelant n'envoie que des périphériques RIM_TYPEHID : c'est ce champ de l'union qui est rempli.
    let hid = unsafe { info.Anonymous.hid };
    if hid.usUsagePage != PAGE_BUREAU || !USAGES_JEU.contains(&hid.usUsage) {
        return None;
    }
    let mut nom = [0u16; 512];
    let mut longueur = nom.len() as u32;
    // SAFETY: `longueur` est la capacité de `nom`, en caractères.
    let r = unsafe {
        GetRawInputDeviceInfoW(poignee, RIDI_DEVICENAME, nom.as_mut_ptr().cast(), &mut longueur)
    };
    let nom =
        if r == u32::MAX { String::new() } else { String::from_utf16_lossy(&nom[..r as usize]) };
    let (vid, pid) = vid_pid(&nom).unwrap_or((hid.dwVendorId as u16, hid.dwProductId as u16));
    Some(Peripherique { poignee, usage: hid.usUsage, vid, pid, ig: est_xinput(&nom) })
}

/// Largeur de la console, ou `None` si la sortie est redirigée.
pub fn largeur_console() -> Option<usize> {
    let mut i = CONSOLE_SCREEN_BUFFER_INFO::default();
    // SAFETY: `i` est valide ; une sortie redirigée fait échouer l'appel, sans écriture.
    let ok = unsafe { GetConsoleScreenBufferInfo(GetStdHandle(STD_OUTPUT_HANDLE), &mut i) };
    (ok != 0).then(|| (i.srWindow.Right - i.srWindow.Left + 1).max(1) as usize)
}

static ARRET: AtomicPtr<core::ffi::c_void> = AtomicPtr::new(null_mut());

unsafe extern "system" fn sur_ctrl(signal: u32) -> i32 {
    if signal != CTRL_C_EVENT && signal != CTRL_BREAK_EVENT {
        return 0;
    }
    // SAFETY: poignée créée par `installer_arret` avant l'abonnement, jamais fermée.
    unsafe { SetEvent(ARRET.load(Ordering::SeqCst)) };
    1
}

/// Ctrl+C signale un événement ; les boucles s'arrêtent d'elles-mêmes et affichent leur bilan.
pub fn installer_arret() -> Result<(), String> {
    // SAFETY: paramètres nuls permis ; l'échec est contrôlé juste après.
    let evenement = unsafe { CreateEventW(null(), 1, 0, null()) };
    if evenement.is_null() {
        return Err("création de l'événement d'arrêt impossible".into());
    }
    ARRET.store(evenement, Ordering::SeqCst);
    // Un parent peut avoir fait ignorer Ctrl+C : on rétablit d'abord le traitement normal.
    // SAFETY: `sur_ctrl` a la signature attendue et vit autant que le programme.
    unsafe {
        SetConsoleCtrlHandler(None, 0);
        SetConsoleCtrlHandler(Some(sur_ctrl), 1);
    }
    Ok(())
}

#[derive(PartialEq)]
pub enum Reveil {
    Tic,
    Messages,
    Fin,
    Interrompu,
}

/// Cadence par minuteur haute résolution : le processus dort entre deux lectures.
pub struct Rythme {
    minuteur: HANDLE,
    pub debut: Instant,
    fin: Instant,
    prochain: Instant,
    periode: Duration,
    messages: u32,
}

impl Rythme {
    pub fn nouveau(duree: f64, hz: f64, avec_messages: bool) -> Result<Self, String> {
        let creer =
            // SAFETY: paramètres nuls permis ; l'échec est contrôlé juste après.
            |options| unsafe { CreateWaitableTimerExW(null(), null(), options, TIMER_ALL_ACCESS) };
        let mut minuteur = creer(CREATE_WAITABLE_TIMER_HIGH_RESOLUTION);
        if minuteur.is_null() {
            minuteur = creer(0); // Windows antérieur à 10 1803 : résolution ordinaire
        }
        if minuteur.is_null() {
            return Err("création du minuteur impossible".into());
        }
        let debut = Instant::now();
        Ok(Self {
            minuteur,
            debut,
            fin: debut + Duration::from_secs_f64(duree),
            prochain: debut,
            periode: Duration::from_secs_f64(1.0 / hz),
            messages: if avec_messages { QS_ALLINPUT } else { 0 },
        })
    }

    /// Attend l'échéance suivante, l'arrivée de messages, la fin ou Ctrl+C.
    pub fn attendre(&mut self) -> Result<Reveil, String> {
        let maintenant = Instant::now();
        if maintenant >= self.fin {
            return Ok(Reveil::Fin);
        }
        let reste = self.prochain.min(self.fin).saturating_duration_since(maintenant);
        // Négatif : durée relative, en unités de 100 ns.
        let echeance = -((reste.as_nanos() / 100) as i64).max(1);
        // SAFETY: minuteur ouvert jusqu'à `drop` ; `echeance` vit pendant l'appel.
        let ok = unsafe { SetWaitableTimer(self.minuteur, &echeance, 0, None, null(), 0) };
        if ok == 0 {
            return Err("armement du minuteur impossible".into());
        }
        let poignees = [ARRET.load(Ordering::SeqCst), self.minuteur];
        let r =
            // SAFETY: deux poignées valides dans un tableau de deux.
            unsafe { MsgWaitForMultipleObjects(2, poignees.as_ptr(), 0, u32::MAX, self.messages) };
        match r {
            0 => Ok(Reveil::Interrompu),
            1 if Instant::now() >= self.fin => Ok(Reveil::Fin),
            1 => {
                // Une échéance manquée est sautée, pas rattrapée en rafale.
                self.prochain = (self.prochain + self.periode).max(Instant::now());
                Ok(Reveil::Tic)
            }
            2 => Ok(Reveil::Messages),
            _ => Err("attente du minuteur impossible".into()),
        }
    }
}

impl Drop for Rythme {
    fn drop(&mut self) {
        // SAFETY: poignée créée par `nouveau`, fermée une seule fois.
        unsafe { CloseHandle(self.minuteur) };
    }
}

/// Fenêtre invisible abonnée aux seuls usages « joystick » et « manette ».
pub struct EcouteRaw(HWND);

fn abonner(options: u32, fenetre: HWND) -> bool {
    let demandes = USAGES_JEU.map(|usage| RAWINPUTDEVICE {
        usUsagePage: PAGE_BUREAU,
        usUsage: usage,
        dwFlags: options,
        hwndTarget: fenetre,
    });
    let taille = size_of::<RAWINPUTDEVICE>() as u32;
    // SAFETY: pointeur et nombre décrivent le même tableau, de la taille annoncée.
    unsafe { RegisterRawInputDevices(demandes.as_ptr(), demandes.len() as u32, taille) != 0 }
}

impl EcouteRaw {
    pub fn nouvelle() -> Result<Self, String> {
        let classe = windows_sys::core::w!("STATIC");
        // SAFETY: classe système et paramètres nuls permis ; l'échec est contrôlé juste après.
        let f = unsafe {
            CreateWindowExW(
                0,
                classe,
                null(),
                0,
                0,
                0,
                0,
                0,
                HWND_MESSAGE,
                null_mut(),
                null_mut(),
                null(),
            )
        };
        if f.is_null() {
            return Err("création de la fenêtre de messages impossible".into());
        }
        let ecoute = Self(f);
        if !abonner(RIDEV_INPUTSINK, f) {
            return Err("abonnement Raw Input refusé".into());
        }
        Ok(ecoute)
    }

    /// Vide la file ; appelle `recu` avec le périphérique de chaque WM_INPUT.
    pub fn vider(&self, mut recu: impl FnMut(HANDLE)) {
        let mut m = MSG::default();
        // SAFETY: `m` est valide ; file du fil courant.
        while unsafe { PeekMessageW(&mut m, null_mut(), 0, 0, PM_REMOVE) } != 0 {
            if m.message == WM_INPUT {
                let mut entete = RAWINPUTHEADER::default();
                let mut taille = size_of::<RAWINPUTHEADER>() as u32;
                // SAFETY: `lParam` vient d'un WM_INPUT en cours ; `entete` fait la taille annoncée.
                let r = unsafe {
                    GetRawInputData(
                        m.lParam as _,
                        RID_HEADER,
                        (&raw mut entete).cast(),
                        &mut taille,
                        taille,
                    )
                };
                if r != u32::MAX && entete.dwType == RIM_TYPEHID {
                    recu(entete.hDevice);
                }
            }
            // SAFETY: message rempli par PeekMessageW.
            unsafe { DispatchMessageW(&m) };
        }
    }
}

impl Drop for EcouteRaw {
    fn drop(&mut self) {
        abonner(RIDEV_REMOVE, null_mut());
        // SAFETY: fenêtre créée par `nouvelle` sur ce même fil, détruite une seule fois.
        unsafe { DestroyWindow(self.0) };
    }
}
