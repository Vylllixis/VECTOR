//! Petites enveloppes Windows : minuteur, services, périphériques de jeu, processus, messages.
use crate::masquage::{Driver, List, Machine};
use serde::Serialize;
use std::io;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use vector_core::stats::{Ring, Summary};
use windows_sys::Wdk::System::SystemServices::RtlGetVersion;
use windows_sys::Win32::Devices::DeviceAndDriverInstallation::*;
use windows_sys::Win32::Devices::Properties::DEVPKEY_Device_ContainerId;
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED};
use windows_sys::Win32::Networking::WinHttp::*;
use windows_sys::Win32::Security::Cryptography::{BCryptHash, BCRYPT_SHA256_ALG_HANDLE};
use windows_sys::Win32::Storage::FileSystem::*;
use windows_sys::Win32::System::Diagnostics::ToolHelp::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::RemoteDesktop::*;
use windows_sys::Win32::System::Services::*;
use windows_sys::Win32::System::SystemInformation::OSVERSIONINFOW;
use windows_sys::Win32::System::Threading::*;
use windows_sys::Win32::System::IO::DeviceIoControl;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    RegisterHotKey, UnregisterHotKey, MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, VK_F11, VK_F12,
};
use windows_sys::Win32::UI::Input::*;
use windows_sys::Win32::UI::Shell::ShellExecuteW;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

/// Minuteur haute résolution (Windows 10 1803+), sans attente active ni changement
/// de la résolution globale du système. Repli sur `sleep` s'il est indisponible.
pub struct Ticker {
    timer: HANDLE,
}
// SAFETY: le handle est utilisé par un seul fil à la fois, propriétaire de la structure.
unsafe impl Send for Ticker {}

impl Default for Ticker {
    fn default() -> Self {
        // SAFETY: paramètres nuls autorisés par la documentation.
        let timer = unsafe {
            CreateWaitableTimerExW(
                std::ptr::null(),
                std::ptr::null(),
                CREATE_WAITABLE_TIMER_HIGH_RESOLUTION,
                TIMER_ALL_ACCESS,
            )
        };
        Self { timer }
    }
}

impl Ticker {
    pub fn wait(&self, d: Duration) {
        if d.is_zero() {
            return;
        }
        if !self.timer.is_null() {
            let due = -((d.as_nanos() / 100).max(1) as i64);
            // SAFETY: handle valide tant que self existe ; l'attente est bornée à 1 s.
            unsafe {
                if SetWaitableTimer(self.timer, &due, 0, None, std::ptr::null(), 0) != 0
                    && WaitForSingleObject(self.timer, 1000) == WAIT_OBJECT_0
                {
                    return;
                }
            }
        }
        std::thread::sleep(d);
    }
}

impl Drop for Ticker {
    fn drop(&mut self) {
        if !self.timer.is_null() {
            // SAFETY: handle créé par cette structure.
            unsafe { CloseHandle(self.timer) };
        }
    }
}

/// Priorité relevée pour le seul fil appelant, qui dort presque tout le temps (docs/mesures.md), et refus de
/// l'économie d'énergie que Windows 11 applique aux programmes cachés ou réduits : VECTOR l'est justement pendant
/// un jeu. Sans effet sur un Windows ancien.
pub fn raise_thread_priority() {
    let fast = THREAD_POWER_THROTTLING_STATE {
        Version: THREAD_POWER_THROTTLING_CURRENT_VERSION,
        ControlMask: THREAD_POWER_THROTTLING_EXECUTION_SPEED,
        StateMask: 0,
    };
    let timer = PROCESS_POWER_THROTTLING_STATE {
        Version: PROCESS_POWER_THROTTLING_CURRENT_VERSION,
        ControlMask: PROCESS_POWER_THROTTLING_IGNORE_TIMER_RESOLUTION,
        StateMask: 0,
    };
    // SAFETY: pseudo-handles du fil et du processus courants ; structures locales de la taille annoncée.
    unsafe {
        SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_HIGHEST);
        SetThreadInformation(
            GetCurrentThread(),
            ThreadPowerThrottling,
            (&raw const fast).cast(),
            size_of_val(&fast) as u32,
        );
        SetProcessInformation(
            GetCurrentProcess(),
            ProcessPowerThrottling,
            (&raw const timer).cast(),
            size_of_val(&timer) as u32,
        );
    }
}

/// Version de Windows, par exemple « 10.0.26200 ».
pub fn windows_version() -> String {
    // SAFETY: la structure est à zéro, sa taille est renseignée et elle vit pendant tout l'appel.
    let v = unsafe {
        let mut v: OSVERSIONINFOW = std::mem::zeroed();
        v.dwOSVersionInfoSize = size_of::<OSVERSIONINFOW>() as u32;
        RtlGetVersion(&mut v);
        v
    };
    format!(
        "{}.{}.{}",
        v.dwMajorVersion, v.dwMinorVersion, v.dwBuildNumber
    )
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ServiceState {
    Absent,
    Stopped,
    Running,
    /// Windows a refusé la consultation : ni présent, ni absent avec certitude.
    Unknown,
}

/// État d'un service ou pilote, en lecture seule.
pub fn service_state(name: &str) -> ServiceState {
    let name = wide(name);
    // SAFETY: tous les handles ouverts sont refermés ; droits de consultation uniquement.
    unsafe {
        let scm = OpenSCManagerW(std::ptr::null(), std::ptr::null(), SC_MANAGER_CONNECT);
        if scm.is_null() {
            return ServiceState::Unknown;
        }
        let svc = OpenServiceW(scm, name.as_ptr(), SERVICE_QUERY_STATUS);
        let mut out = if svc.is_null() && GetLastError() != ERROR_SERVICE_DOES_NOT_EXIST {
            ServiceState::Unknown
        } else {
            ServiceState::Absent
        };
        if !svc.is_null() {
            let mut st: SERVICE_STATUS = std::mem::zeroed();
            out = if QueryServiceStatus(svc, &mut st) == 0 {
                ServiceState::Unknown
            } else if st.dwCurrentState == SERVICE_RUNNING {
                ServiceState::Running
            } else {
                ServiceState::Stopped
            };
            CloseServiceHandle(svc);
        }
        CloseServiceHandle(scm);
        out
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameDevice {
    pub vid: u16,
    pub pid: u16,
    pub name: String,
    /// Périphérique HID miroir d'une manette XInput.
    pub xinput: bool,
}

pub fn device_name(vid: u16, pid: u16) -> String {
    match (vid, pid) {
        (0x1532, 0x0A74) => "Razer Wolverine V4 Pro".into(),
        (0x1532, _) => format!("Manette Razer ({pid:04X})"),
        (0x045E, 0x028E) => "Manette Xbox 360 (réelle ou virtuelle ViGEm)".into(),
        (0x045E, _) => format!("Manette Microsoft ({pid:04X})"),
        (0x054C, _) => format!("Manette Sony ({pid:04X})"),
        _ => format!("Manette {vid:04X}:{pid:04X}"),
    }
}

/// Identifiant après `KEY_` (USB) ou `KEY&` (Bluetooth, précédé de l'origine du numéro).
fn hex_after(s: &str, key: &str) -> Option<u16> {
    let i = s.find(key)? + key.len();
    let digits = s.get(i + 1..)?;
    let n = digits
        .find(|c: char| !c.is_ascii_hexdigit())
        .unwrap_or(digits.len());
    match s.as_bytes().get(i)? {
        b'_' if n >= 4 => u16::from_str_radix(&digits[..4], 16).ok(),
        b'&' if n >= 4 => u16::from_str_radix(&digits[n - 4..n], 16).ok(),
        _ => None,
    }
}

pub fn parse_ids(path: &str) -> Option<(u16, u16, bool)> {
    let p = path.to_ascii_uppercase();
    Some((
        hex_after(&p, "VID")?,
        hex_after(&p, "PID")?,
        p.contains("IG_"),
    ))
}

/// Manettes HID visibles (page 1, usages 4 et 5). Clavier et souris ne sont pas consultés.
pub fn game_devices() -> Vec<GameDevice> {
    raw_devices().into_iter().map(|d| d.0).collect()
}

/// Les mêmes, avec le chemin donné par Windows.
fn raw_devices() -> Vec<(GameDevice, String)> {
    let size = std::mem::size_of::<RAWINPUTDEVICELIST>() as u32;
    let mut out = Vec::new();
    // SAFETY: appels en deux temps documentés ; tampons dimensionnés par l'API, ou fixe avec sa capacité pour le nom.
    unsafe {
        let mut n = 0;
        if GetRawInputDeviceList(std::ptr::null_mut(), &mut n, size) == u32::MAX || n == 0 {
            return out;
        }
        n += 8;
        let mut list: Vec<RAWINPUTDEVICELIST> = vec![std::mem::zeroed(); n as usize];
        let got = GetRawInputDeviceList(list.as_mut_ptr(), &mut n, size);
        if got == u32::MAX {
            return out;
        }
        for d in &list[..got as usize] {
            if d.dwType != RIM_TYPEHID {
                continue;
            }
            let mut info: RID_DEVICE_INFO = std::mem::zeroed();
            info.cbSize = std::mem::size_of::<RID_DEVICE_INFO>() as u32;
            let mut len = info.cbSize;
            if GetRawInputDeviceInfoW(d.hDevice, RIDI_DEVICEINFO, (&raw mut info).cast(), &mut len)
                == u32::MAX
            {
                continue;
            }
            let hid = info.Anonymous.hid;
            if hid.usUsagePage != 1 || !(hid.usUsage == 4 || hid.usUsage == 5) {
                continue;
            }
            let mut buf = [0u16; 512];
            let mut len = buf.len() as u32;
            let k = GetRawInputDeviceInfoW(
                d.hDevice,
                RIDI_DEVICENAME,
                buf.as_mut_ptr().cast(),
                &mut len,
            );
            if k == u32::MAX || k == 0 {
                continue;
            }
            let path = String::from_utf16_lossy(&buf[..(k as usize).min(512)]);
            if let Some((vid, pid, xinput)) = parse_ids(&path) {
                let name = device_name(vid, pid);
                let d = GameDevice {
                    vid,
                    pid,
                    name,
                    xinput,
                };
                out.push((d, path.trim_end_matches('\0').into()));
            }
        }
    }
    out
}

/// Cette session est-elle à l'écran ? Faux après un changement d'utilisateur, ou un bureau à distance fermé.
/// Une session verrouillée reste à l'écran. Sans réponse de Windows, rien n'est supposé.
pub fn session_on_screen() -> bool {
    let mut state: *mut u16 = std::ptr::null_mut();
    let mut size = 0u32;
    // SAFETY: Windows alloue le tampon, lu seulement s'il contient l'état entier, puis rendu une seule fois.
    unsafe {
        let ok = WTSQuerySessionInformationW(
            WTS_CURRENT_SERVER_HANDLE,
            WTS_CURRENT_SESSION,
            WTSConnectState,
            &mut state,
            &mut size,
        );
        if ok == 0 || state.is_null() {
            return true;
        }
        let known = size as usize >= std::mem::size_of::<WTS_CONNECTSTATE_CLASS>();
        let on = !known || state.cast::<WTS_CONNECTSTATE_CLASS>().read_unaligned() == WTSActive;
        WTSFreeMemory(state.cast());
        on
    }
}

/// Programmes de cette session seulement : le jeu d'une autre personne n'active pas un profil d'ici.
/// Numéro et nom de chaque programme.
fn own_processes() -> Option<Vec<(u32, String)>> {
    let mut list: *mut WTS_PROCESS_INFOW = std::ptr::null_mut();
    let mut count = 0u32;
    let mut mine = 0u32;
    // SAFETY: liste allouée par Windows, parcourue dans la limite annoncée, puis rendue une seule fois.
    unsafe {
        if ProcessIdToSessionId(GetCurrentProcessId(), &mut mine) == 0
            || WTSEnumerateProcessesW(WTS_CURRENT_SERVER_HANDLE, 0, 1, &mut list, &mut count) == 0
            || list.is_null()
        {
            return None;
        }
        let out = std::slice::from_raw_parts(list, count as usize)
            .iter()
            .filter(|p| p.SessionId == mine && !p.pProcessName.is_null())
            .map(|p| {
                let n = (0..).take_while(|i| *p.pProcessName.add(*i) != 0).count();
                let name = std::slice::from_raw_parts(p.pProcessName, n);
                (p.ProcessId, String::from_utf16_lossy(name))
            })
            .collect();
        WTSFreeMemory(list.cast());
        Some(out)
    }
}

/// Fenêtres de Windows, pas des programmes choisis par la personne. `ApplicationFrameHost` porte toutes les applications
/// du Store à la fois : une règle à ce nom s'appliquerait à n'importe laquelle.
const HOSTS: [&str; 3] = [
    "explorer.exe",
    "applicationframehost.exe",
    "textinputhost.exe",
];

/// Programmes de la personne qui ont une fenêtre, à proposer pour une règle. Ni VECTOR, ni ceux de Windows.
/// Aucun programme n'est ouvert, et aucun titre de fenêtre n'est lu : il peut être personnel.
pub fn windowed_programs() -> Vec<String> {
    unsafe extern "system" fn each(w: HWND, out: LPARAM) -> i32 {
        // SAFETY: `out` est la liste ci-dessous, vivante et seule utilisée pendant EnumWindows ; `w` vient de Windows,
        // et une fenêtre fermée entre-temps est acceptée par ces fonctions.
        unsafe {
            let tool = GetWindowLongW(w, GWL_EXSTYLE) as u32 & WS_EX_TOOLWINDOW != 0;
            // Visible selon Windows, mais masquée à l'écran : application suspendue, ou autre bureau virtuel.
            let mut cloaked = 0u32;
            DwmGetWindowAttribute(
                w,
                DWMWA_CLOAKED as u32,
                (&raw mut cloaked).cast(),
                std::mem::size_of::<u32>() as u32,
            );
            if IsWindowVisible(w) != 0 && cloaked == 0 && !tool && GetWindowTextLengthW(w) > 0 {
                let mut pid = 0;
                GetWindowThreadProcessId(w, &mut pid);
                (*(out as *mut Vec<u32>)).push(pid);
            }
        }
        1
    }
    let mut pids: Vec<u32> = Vec::new();
    // SAFETY: la fonction n'est appelée que pendant cet appel, avec l'adresse de `pids`.
    unsafe { EnumWindows(Some(each), &raw mut pids as LPARAM) };
    let me = std::process::id();
    let mut names: Vec<String> = own_processes()
        .unwrap_or_default()
        .into_iter()
        .filter(|(pid, n)| {
            *pid != me && pids.contains(pid) && !HOSTS.contains(&n.to_lowercase().as_str())
        })
        .map(|(_, n)| n)
        .collect();
    names.sort_by_key(|n| n.to_lowercase());
    names.dedup_by(|a, b| a.eq_ignore_ascii_case(b));
    names
}

/// Noms des exécutables en cours, sans ouvrir aucun processus. Si Windows refuse la liste par session,
/// celle de tout le PC.
pub fn running_executables() -> Vec<String> {
    if let Some(own) = own_processes() {
        return own.into_iter().map(|(_, n)| n.to_lowercase()).collect();
    }
    let mut out = Vec::new();
    // SAFETY: instantané refermé en fin de parcours, structure dimensionnée.
    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snap == INVALID_HANDLE_VALUE {
            return out;
        }
        let mut e: PROCESSENTRY32W = std::mem::zeroed();
        e.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
        let mut ok = Process32FirstW(snap, &mut e);
        while ok != 0 {
            let n = e
                .szExeFile
                .iter()
                .position(|c| *c == 0)
                .unwrap_or(e.szExeFile.len());
            out.push(String::from_utf16_lossy(&e.szExeFile[..n]).to_lowercase());
            ok = Process32NextW(snap, &mut e);
        }
        CloseHandle(snap);
    }
    out
}

/// Mesures issues des messages WM_INPUT de la manette.
#[derive(Clone, Copy, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReportStats {
    pub active: bool,
    pub messages: u64,
    /// Rapports annoncés par les messages (dwCount peut dépasser 1).
    pub reports: u64,
    pub elapsed_s: f64,
    pub interval_us: Option<Summary>,
}

#[derive(Clone)]
struct Observed {
    ring: Ring<f64>,
    last: Option<Instant>,
    first: Option<Instant>,
    messages: u64,
    reports: u64,
}

/// Fil de messages : arrêt d'urgence Ctrl+Alt+F12, échange de profils Ctrl+Alt+F11 et, sur demande, comptage des
/// rapports de la manette. Les raccourcis sont déclarés auprès de Windows : aucune frappe n'est interceptée.
pub struct MessageThread {
    id: Arc<AtomicU32>,
    active: Arc<AtomicBool>,
    data: Arc<Mutex<Observed>>,
    hotkey: Arc<AtomicBool>,
    swap: Arc<AtomicBool>,
    join: Option<std::thread::JoinHandle<()>>,
}

const MSG_OBSERVE: u32 = WM_APP + 1;

impl MessageThread {
    pub fn start(
        on_emergency: impl Fn() + Send + 'static,
        on_swap: impl Fn() + Send + 'static,
    ) -> Self {
        let id = Arc::new(AtomicU32::new(0));
        let active = Arc::new(AtomicBool::new(false));
        let hotkey = Arc::new(AtomicBool::new(false));
        let swap = Arc::new(AtomicBool::new(false));
        let data = Arc::new(Mutex::new(Observed {
            ring: Ring::new(16_384),
            last: None,
            first: None,
            messages: 0,
            reports: 0,
        }));
        let (i, d) = (id.clone(), data.clone());
        let (h, s) = (hotkey.clone(), swap.clone());
        let join = std::thread::Builder::new()
            .name("vector-messages".into())
            .spawn(move || message_loop(&i, &d, [&h, &s], [&on_emergency, &on_swap]))
            .ok();
        Self {
            id,
            active,
            data,
            hotkey,
            swap,
            join,
        }
    }

    pub fn hotkey_ready(&self) -> bool {
        self.hotkey.load(Ordering::Relaxed)
    }
    pub fn swap_ready(&self) -> bool {
        self.swap.load(Ordering::Relaxed)
    }

    pub fn observe(&self, on: bool) {
        if on {
            let mut d = self.data.lock().unwrap_or_else(|e| e.into_inner());
            *d = Observed {
                ring: Ring::new(16_384),
                last: None,
                first: None,
                messages: 0,
                reports: 0,
            };
        }
        self.active.store(on, Ordering::Relaxed);
        let id = self.id.load(Ordering::Acquire);
        if id != 0 {
            // SAFETY: envoi d'un message applicatif à notre propre fil.
            unsafe { PostThreadMessageW(id, MSG_OBSERVE, usize::from(on), 0) };
        }
    }

    pub fn stats(&self) -> ReportStats {
        // Copie sous verrou, tri après : le fil des messages daterait les rapports en retard.
        let d = self.data.lock().unwrap_or_else(|e| e.into_inner()).clone();
        ReportStats {
            active: self.active.load(Ordering::Relaxed),
            messages: d.messages,
            reports: d.reports,
            elapsed_s: d
                .first
                .zip(d.last)
                .map_or(0.0, |(a, b)| (b - a).as_secs_f64()),
            interval_us: Summary::of(d.ring.iter()),
        }
    }
}

impl Drop for MessageThread {
    fn drop(&mut self) {
        let id = self.id.load(Ordering::Acquire);
        // SAFETY: WM_QUIT à notre propre fil, attendu ensuite s'il a bien été posté.
        if id != 0 && unsafe { PostThreadMessageW(id, WM_QUIT, 0, 0) } != 0 {
            if let Some(j) = self.join.take() {
                let _ = j.join();
            }
        }
    }
}

fn register_reports(hwnd: HWND, on: bool) {
    let (flags, target) = if on {
        (RIDEV_INPUTSINK, hwnd)
    } else {
        (RIDEV_REMOVE, std::ptr::null_mut())
    };
    let devs = [4u16, 5].map(|u| RAWINPUTDEVICE {
        usUsagePage: 1,
        usUsage: u,
        dwFlags: flags,
        hwndTarget: target,
    });
    // SAFETY: tableau local lu pendant l'appel ; usages manette uniquement.
    unsafe {
        RegisterRawInputDevices(
            devs.as_ptr(),
            2,
            std::mem::size_of::<RAWINPUTDEVICE>() as u32,
        )
    };
}

fn message_loop(
    id: &AtomicU32,
    data: &Mutex<Observed>,
    ready: [&AtomicBool; 2],
    on_key: [&dyn Fn(); 2],
) {
    let class = wide("STATIC");
    // Tampon aligné : RAWINPUT exige un alignement de 8 octets.
    let mut buf = vec![0u64; 512];
    // SAFETY: fenêtre de messages créée, utilisée et détruite dans ce seul fil. `buf`, aligné sur 8 octets et plus
    // grand que RAWINPUT, n'est relu qu'après contrôle de la taille reçue.
    unsafe {
        let hwnd = CreateWindowExW(
            0,
            class.as_ptr(),
            std::ptr::null(),
            0,
            0,
            0,
            0,
            0,
            HWND_MESSAGE,
            std::ptr::null_mut(),
            GetModuleHandleW(std::ptr::null()),
            std::ptr::null(),
        );
        let mut msg: MSG = std::mem::zeroed();
        PeekMessageW(&mut msg, std::ptr::null_mut(), 0, 0, PM_NOREMOVE); // crée la file de messages
        id.store(GetCurrentThreadId(), Ordering::Release);
        for (i, key) in [VK_F12, VK_F11].into_iter().enumerate() {
            let on = RegisterHotKey(
                std::ptr::null_mut(),
                i as i32 + 1,
                MOD_CONTROL | MOD_ALT | MOD_NOREPEAT,
                u32::from(key),
            );
            ready[i].store(on != 0, Ordering::Relaxed);
        }
        while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
            match msg.message {
                WM_HOTKEY => {
                    if let Some(f) = on_key.get(msg.wParam.wrapping_sub(1)) {
                        f();
                    }
                }
                MSG_OBSERVE => register_reports(hwnd, msg.wParam != 0),
                WM_INPUT => {
                    let now = Instant::now();
                    let mut len = (buf.len() * 8) as u32;
                    let head = std::mem::size_of::<RAWINPUTHEADER>() as u32;
                    let got = GetRawInputData(
                        msg.lParam as HRAWINPUT,
                        RID_INPUT,
                        buf.as_mut_ptr().cast(),
                        &mut len,
                        head,
                    );
                    let mut count = 1;
                    if got != u32::MAX && got >= head + 8 {
                        let r = &*buf.as_ptr().cast::<RAWINPUT>();
                        if r.header.dwType == RIM_TYPEHID {
                            count = u64::from(r.data.hid.dwCount);
                        }
                    }
                    if let Ok(mut d) = data.lock() {
                        if let Some(l) = d.last {
                            d.ring.push((now - l).as_secs_f64() * 1e6);
                        }
                        d.first.get_or_insert(now);
                        d.last = Some(now);
                        d.messages += 1;
                        d.reports += count;
                    }
                    DefWindowProcW(msg.hwnd, msg.message, msg.wParam, msg.lParam);
                }
                _ => {
                    DispatchMessageW(&msg);
                }
            }
        }
        for i in [1, 2] {
            UnregisterHotKey(std::ptr::null_mut(), i);
        }
        register_reports(hwnd, false);
        DestroyWindow(hwnd);
        id.store(0, Ordering::Release);
    }
}

/// Message d'erreur système, pour les échecs survenus avant que la fenêtre existe.
pub fn error_box(title: &str, text: &str) {
    let (title, text) = (wide(title), wide(text));
    // SAFETY: chaînes terminées par zéro, vivantes pendant l'appel ; aucune fenêtre parente.
    unsafe {
        MessageBoxW(
            std::ptr::null_mut(),
            text.as_ptr(),
            title.as_ptr(),
            MB_OK | MB_ICONERROR | MB_SETFOREGROUND,
        )
    };
}

/// Confie une adresse ou un dossier à Windows : navigateur par défaut ou Explorateur. VECTOR n'ouvre
/// lui-même aucune connexion. L'appelant ne transmet que des cibles connues à l'avance.
pub fn open_in_windows(target: &str) -> Result<(), String> {
    let (verb, target) = (wide("open"), wide(target));
    // SAFETY: chaînes terminées par zéro, vivantes pendant l'appel ; paramètres facultatifs nuls.
    let code = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            verb.as_ptr(),
            target.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            SW_SHOWNORMAL,
        )
    } as isize;
    // Valeur documentée : 32 ou moins signale un échec.
    if code > 32 {
        Ok(())
    } else {
        Err(format!(
            "Windows n’a pas pu ouvrir cette cible (code {code})."
        ))
    }
}

/// Classe propre à la fenêtre de VECTOR : un dossier nommé « VECTOR » ouvert dans l'Explorateur porte le
/// même titre. L'installateur s'en sert aussi pour demander la fermeture (`src-tauri/nsis/hooks.nsh`).
pub const WINDOW_CLASS: &str = "VectorFenetre";

/// Empêche deux VECTOR simultanés. Renvoie None si une instance existe déjà (elle est mise au premier plan).
pub struct SingleInstance(HANDLE);
// SAFETY: le handle n'est que fermé, une seule fois, à l'abandon.
unsafe impl Send for SingleInstance {}
// SAFETY: aucune méthode ne touche au handle par référence partagée.
unsafe impl Sync for SingleInstance {}

/// Fenêtre visible, réduite comprise. Pendant la fermeture, elle est cachée mais existe encore : elle ne compte plus.
fn shown_window(class: &str, title: &str) -> HWND {
    // SAFETY: chaînes terminées par zéro, vivantes pendant l'appel ; un handle périmé est accepté.
    unsafe {
        let w = FindWindowW(wide(class).as_ptr(), wide(title).as_ptr());
        if w.is_null() || IsWindowVisible(w) == 0 {
            return std::ptr::null_mut();
        }
        w
    }
}

/// Temps laissé à un VECTOR sans fenêtre pour finir de se fermer, ou de s'ouvrir.
const CLOSING: Duration = Duration::from_secs(10);

impl SingleInstance {
    /// `trial` : verrou distinct pour les essais automatiques.
    pub fn acquire(title: &str, trial: bool) -> Option<Self> {
        let name = wide(if trial {
            "Local\\VECTOR-Advanced-Controller-Studio-essai"
        } else {
            "Local\\VECTOR-Advanced-Controller-Studio"
        });
        let start = Instant::now();
        // SAFETY: chaînes terminées par zéro ; handle fermé ici si une instance existe, sinon par `Drop`.
        unsafe {
            loop {
                let h = CreateMutexW(std::ptr::null(), 0, name.as_ptr());
                let e = GetLastError();
                // Refusé : un VECTOR lancé en administrateur tient déjà ce nom.
                let refused = h.is_null() && e == ERROR_ACCESS_DENIED;
                if refused || (!h.is_null() && e == ERROR_ALREADY_EXISTS) {
                    if !h.is_null() {
                        CloseHandle(h);
                    }
                    let w = shown_window(WINDOW_CLASS, title);
                    if !w.is_null() {
                        // Sans attendre : l'autre VECTOR peut être occupé.
                        ShowWindowAsync(w, SW_RESTORE);
                        SetForegroundWindow(w);
                    }
                    // Windows interdit d'agir sur la fenêtre d'un programme administrateur : sans ce message, rien ne se passerait.
                    if refused && !trial {
                        error_box(title, "VECTOR est déjà ouvert en administrateur. Utilisez sa fenêtre, ou fermez-le d’abord.");
                    }
                    // Verrou sans fenêtre visible : l'autre VECTOR se ferme, ou s'ouvre à peine. Le double-clic ne doit pas rester sans effet.
                    if w.is_null() && !refused {
                        if start.elapsed() < CLOSING {
                            std::thread::sleep(Duration::from_millis(100));
                            continue;
                        }
                        if !trial {
                            error_box(title, "VECTOR est déjà lancé, mais sa fenêtre n’est pas disponible : il s’ouvre, se ferme ou affiche un message. Réessayez dans un instant.\n\nSi ce message revient, redémarrez Windows.");
                        }
                    }
                    return None;
                }
                return Some(Self(h));
            }
        }
    }
}
impl Drop for SingleInstance {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: handle créé par cette structure.
            unsafe { CloseHandle(self.0) };
        }
    }
}

/// `\\?\HID#VID_…#7&…#{guid}` devient l'identifiant d'instance `HID\VID_…\7&…`.
fn instance_id(path: &str) -> Option<String> {
    let p = path.strip_prefix(r"\\?\")?;
    Some(p.rsplit_once("#{")?.0.replace('#', "\\"))
}

/// Le périphérique, puis ses parents tant qu'ils appartiennent au même appareil physique : XInput peut
/// passer par l'un ou par l'autre.
fn family(id: &str) -> Vec<String> {
    fn container(node: u32) -> Option<[u8; 16]> {
        let (mut kind, mut v, mut size) = (0, [0u8; 16], 16);
        // SAFETY: tampon de 16 octets, taille d'un GUID, annoncée à Windows.
        let r = unsafe {
            CM_Get_DevNode_PropertyW(
                node,
                &DEVPKEY_Device_ContainerId,
                &mut kind,
                v.as_mut_ptr(),
                &mut size,
                0,
            )
        };
        // Nul ou « système » : l'appareil n'a pas d'identité propre, son parent serait celui de tout le PC.
        let own = v[..8] != [0; 8];
        (r == CR_SUCCESS && size == 16 && own).then_some(v)
    }
    let mut node = 0;
    // SAFETY: chaîne terminée par un zéro, vivante pendant l'appel.
    if unsafe { CM_Locate_DevNodeW(&mut node, wide(id).as_ptr(), CM_LOCATE_DEVNODE_NORMAL) }
        != CR_SUCCESS
    {
        return Vec::new();
    }
    let own = container(node);
    let mut out = Vec::new();
    while out.len() < 8 {
        let mut b = [0u16; 201]; // MAX_DEVICE_ID_LEN et son zéro
                                 // SAFETY: tampon et taille concordent.
        if unsafe { CM_Get_Device_IDW(node, b.as_mut_ptr(), b.len() as u32, 0) } != CR_SUCCESS {
            break;
        }
        let n = b.iter().position(|c| *c == 0).unwrap_or(b.len());
        out.push(String::from_utf16_lossy(&b[..n]));
        let mut up = 0;
        // SAFETY: simple lecture de l'arbre des périphériques.
        let r = unsafe { CM_Get_Parent(&mut up, node, 0) };
        if r != CR_SUCCESS || own.is_none() || container(up) != own {
            break;
        }
        node = up;
    }
    out
}

/// Accès à HidHide par son interface publique. Codes et formats : `FilterDriverProxy.cpp`, version 1.5.230.
struct HidHide(HANDLE);

impl HidHide {
    fn open() -> io::Result<Self> {
        let name = wide(r"\\.\HidHide");
        let mut tries = 0;
        loop {
            // SAFETY: nom terminé par un zéro ; handle vérifié, refermé par `Drop`.
            let h = unsafe {
                CreateFileW(
                    name.as_ptr(),
                    GENERIC_READ,
                    FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
                    std::ptr::null(),
                    OPEN_EXISTING,
                    FILE_ATTRIBUTE_NORMAL,
                    std::ptr::null_mut(),
                )
            };
            if h != INVALID_HANDLE_VALUE {
                return Ok(Self(h));
            }
            let e = io::Error::last_os_error();
            tries += 1;
            // Un seul programme à la fois : un autre a pu passer un instant.
            if e.kind() != io::ErrorKind::PermissionDenied || tries == 5 {
                return Err(e);
            }
            std::thread::sleep(std::time::Duration::from_millis(40));
        }
    }

    fn call(&self, function: u32, input: &[u8], out: &mut [u8]) -> io::Result<usize> {
        // CTL_CODE(32769, fonction, METHOD_BUFFERED, FILE_READ_DATA)
        let code = (32769 << 16) | (1 << 14) | (function << 2);
        let mut n = 0;
        let (i, o) = (
            if input.is_empty() {
                std::ptr::null()
            } else {
                input.as_ptr()
            },
            if out.is_empty() {
                std::ptr::null_mut()
            } else {
                out.as_mut_ptr()
            },
        );
        // SAFETY: chaque tampon est donné avec sa taille exacte, ou nul avec une taille nulle.
        let ok = unsafe {
            DeviceIoControl(
                self.0,
                code,
                i.cast(),
                input.len() as u32,
                o.cast(),
                out.len() as u32,
                &mut n,
                std::ptr::null_mut(),
            )
        };
        if ok == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(n as usize)
    }

    fn flag(&self, function: u32) -> io::Result<bool> {
        let mut b = [0u8];
        if self.call(function, &[], &mut b)? != 1 {
            return Err(io::ErrorKind::InvalidData.into());
        }
        Ok(b[0] != 0)
    }
}

impl Drop for HidHide {
    fn drop(&mut self) {
        // SAFETY: handle valide, fermé une seule fois.
        unsafe { CloseHandle(self.0) };
    }
}

/// Chaînes terminées par un zéro, puis un zéro final.
fn to_multi(v: &[String]) -> Vec<u8> {
    let text = v.iter().flat_map(|s| s.encode_utf16().chain([0]));
    text.chain([0]).flat_map(u16::to_le_bytes).collect()
}
fn from_multi(b: &[u8]) -> Vec<String> {
    let w: Vec<u16> = b
        .as_chunks::<2>()
        .0
        .iter()
        .map(|c| u16::from_le_bytes(*c))
        .collect();
    w.split(|c| *c == 0)
        .filter(|s| !s.is_empty())
        .map(String::from_utf16_lossy)
        .collect()
}

impl Driver for HidHide {
    fn list(&mut self, l: List) -> io::Result<Vec<String>> {
        let f = if l == List::Apps { 2048 } else { 2050 };
        // Comme le code officiel : deux octets par unité annoncée, et le tampon entier, mis à zéro, est lu.
        let size = self.call(f, &[], &mut [])?;
        let mut b = vec![0; size * 2];
        self.call(f, &[], &mut b)?;
        Ok(from_multi(&b))
    }
    fn set_list(&mut self, l: List, v: &[String]) -> io::Result<()> {
        let f = if l == List::Apps { 2049 } else { 2051 };
        self.call(f, &to_multi(v), &mut []).map(|_| ())
    }
    fn active(&mut self) -> io::Result<bool> {
        self.flag(2052)
    }
    fn set_active(&mut self, on: bool) -> io::Result<()> {
        self.call(2053, &[on as u8], &mut []).map(|_| ())
    }
    fn inverse(&mut self) -> io::Result<bool> {
        self.flag(2054)
    }
}

/// Ce PC. Un essai ne touche jamais au vrai HidHide.
pub struct ThisPc {
    pub trial: bool,
}

impl Machine for ThisPc {
    fn driver(&self) -> io::Result<Box<dyn Driver>> {
        if self.trial {
            return Err(io::ErrorKind::NotFound.into());
        }
        Ok(Box::new(HidHide::open()?))
    }
    fn installed(&self) -> bool {
        !self.trial && service_state("HidHide") != ServiceState::Absent
    }
    fn app(&self) -> Option<String> {
        let mut b = vec![0u16; 32768];
        let mut n = b.len() as u32;
        // SAFETY: pseudo-handle du processus courant ; tampon et capacité concordent.
        let ok = unsafe {
            QueryFullProcessImageNameW(
                GetCurrentProcess(),
                PROCESS_NAME_NATIVE,
                b.as_mut_ptr(),
                &mut n,
            )
        };
        (ok != 0).then(|| String::from_utf16_lossy(&b[..n as usize]))
    }
    fn pads(&self) -> Vec<Vec<String>> {
        // Toutes les entrées de jeu d'un appareil XInput, même celles que XInput n'utilise pas.
        let mut out: Vec<(bool, Vec<String>)> = Vec::new();
        for (d, path) in raw_devices() {
            let ids = instance_id(&path).map(|i| family(&i)).unwrap_or_default();
            let Some(base) = ids.last() else {
                continue;
            };
            // Plusieurs périphériques d'un même appareil ne font qu'une manette.
            match out.iter_mut().find(|p| p.1.last() == Some(base)) {
                Some((x, p)) => {
                    *x |= d.xinput;
                    let new: Vec<_> = ids.iter().filter(|i| !p.contains(i)).cloned().collect();
                    p.splice(0..0, new);
                }
                None => out.push((d.xinput, ids)),
            }
        }
        out.into_iter().filter(|p| p.0).map(|p| p.1).collect()
    }
    /// `vector-verify`, installé à côté de VECTOR, n'est pas autorisé dans HidHide : il voit ce que voit un jeu.
    fn seen(&self) -> Option<usize> {
        use std::os::windows::process::CommandExt;
        let tool = std::env::current_exe()
            .ok()?
            .with_file_name("vector-verify.exe");
        let mut c = std::process::Command::new(tool)
            .arg("liste")
            .creation_flags(CREATE_NO_WINDOW)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::null())
            .spawn()
            .ok()?;
        // Quelques lignes : elles tiennent dans le tube, le programme n'attend pas d'être lu.
        for _ in 0..30 {
            if c.try_wait().ok()?.is_some() {
                let out = c.wait_with_output().ok()?;
                return count_slots(&String::from_utf8_lossy(&out.stdout));
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        let _ = c.kill();
        let _ = c.wait();
        None
    }
}

/// Emplacements occupés dans la réponse de `vector-verify liste`. Rien si elle n'a pas la forme prévue.
fn count_slots(text: &str) -> Option<usize> {
    let slots: Vec<_> = (0..4)
        .filter_map(|s| {
            let head = format!("  {s} : ");
            text.lines()
                .find_map(|l| l.strip_prefix(&head).map(str::to_owned))
        })
        .collect();
    (slots.len() == 4).then(|| slots.iter().filter(|l| l.starts_with("occupé")).count())
}

/// Serveur joignable par VECTOR : toujours chiffré, sauf sur cette machine pendant un essai.
#[derive(Clone, Copy, Debug)]
pub struct Server {
    host: &'static str,
    port: u16,
    secure: bool,
}
impl Server {
    pub fn secure(host: &'static str) -> Self {
        Self {
            host,
            port: 443,
            secure: true,
        }
    }
    pub fn local(port: u16) -> Self {
        Self {
            host: "127.0.0.1",
            port,
            secure: false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NetError {
    Failed,
    Status(u32),
    TooLong,
    Cancelled,
}

struct Http(*mut core::ffi::c_void);
impl Http {
    fn new(h: *mut core::ffi::c_void) -> Result<Self, NetError> {
        if h.is_null() {
            Err(NetError::Failed)
        } else {
            Ok(Self(h))
        }
    }
}
impl Drop for Http {
    fn drop(&mut self) {
        // SAFETY: handle WinHTTP valide, fermé une seule fois.
        unsafe { WinHttpCloseHandle(self.0) };
    }
}

/// Lit une ressource en entier, sans cookie ni identifiant. Windows vérifie le certificat et refuse de passer
/// d'une adresse chiffrée à une adresse qui ne l'est pas. `on` reçoit les octets lus et peut renoncer.
pub fn http_get(
    s: &Server,
    path: &str,
    max: usize,
    on: &mut dyn FnMut(usize) -> bool,
) -> Result<Vec<u8>, NetError> {
    let agent = wide(concat!("VECTOR/", env!("CARGO_PKG_VERSION")));
    let (host, path, verb) = (wide(s.host), wide(path), wide("GET"));
    let ok = |r: i32| {
        if r == 0 {
            Err(NetError::Failed)
        } else {
            Ok(())
        }
    };
    let none = std::ptr::null();
    // SAFETY: les chaînes finissent par zéro et vivent pendant les appels ; chaque handle est vérifié avant
    // usage, puis fermé dans l'ordre inverse ; chaque taille passée est celle du tampon donné.
    unsafe {
        let access = if s.secure {
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY
        } else {
            WINHTTP_ACCESS_TYPE_NO_PROXY
        };
        let session = Http::new(WinHttpOpen(agent.as_ptr(), access, none, none, 0))?;
        ok(WinHttpSetTimeouts(
            session.0, 10_000, 10_000, 15_000, 20_000,
        ))?;
        let link = Http::new(WinHttpConnect(session.0, host.as_ptr(), s.port, 0))?;
        let flags = if s.secure { WINHTTP_FLAG_SECURE } else { 0 };
        let ask = Http::new(WinHttpOpenRequest(
            link.0,
            verb.as_ptr(),
            path.as_ptr(),
            none,
            none,
            std::ptr::null(),
            flags,
        ))?;
        let off = WINHTTP_DISABLE_COOKIES | WINHTTP_DISABLE_AUTHENTICATION;
        ok(WinHttpSetOption(
            ask.0,
            WINHTTP_OPTION_DISABLE_FEATURE,
            (&raw const off).cast(),
            size_of_val(&off) as u32,
        ))?;
        ok(WinHttpSendRequest(
            ask.0,
            none,
            0,
            std::ptr::null(),
            0,
            0,
            0,
        ))?;
        ok(WinHttpReceiveResponse(ask.0, std::ptr::null_mut()))?;
        let (mut code, mut len) = (0u32, 4u32);
        ok(WinHttpQueryHeaders(
            ask.0,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            none,
            (&raw mut code).cast(),
            &mut len,
            std::ptr::null_mut(),
        ))?;
        if code != 200 {
            return Err(NetError::Status(code));
        }
        let mut data = Vec::new();
        let mut part = vec![0u8; 64 * 1024];
        loop {
            let mut n = 0;
            ok(WinHttpReadData(
                ask.0,
                part.as_mut_ptr().cast(),
                part.len() as u32,
                &mut n,
            ))?;
            if n == 0 {
                return Ok(data);
            }
            data.extend_from_slice(&part[..n as usize]);
            if data.len() > max {
                return Err(NetError::TooLong);
            }
            if !on(data.len()) {
                return Err(NetError::Cancelled);
            }
        }
    }
}

/// Empreinte SHA-256 en hexadécimal, calculée par Windows. Vide en cas d'échec : elle ne correspond alors à rien.
pub fn sha256(data: &[u8]) -> String {
    let mut out = [0u8; 32];
    let Ok(len) = u32::try_from(data.len()) else {
        return String::new();
    };
    // SAFETY: l'algorithme est un pseudo-handle permanent ; les deux tampons ont la taille annoncée.
    let r = unsafe {
        BCryptHash(
            BCRYPT_SHA256_ALG_HANDLE,
            std::ptr::null(),
            0,
            data.as_ptr(),
            len,
            out.as_mut_ptr(),
            32,
        )
    };
    if r != 0 {
        return String::new();
    }
    out.iter().map(|b| format!("{b:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identifiants_et_listes_de_hidhide() {
        assert_eq!(
            instance_id(r"\\?\HID#VID_1532&PID_0A74&IG_00#7&1a&0&0000#{4d1e55b2-f16f}").unwrap(),
            r"HID\VID_1532&PID_0A74&IG_00\7&1a&0&0000"
        );
        assert_eq!(instance_id("autre"), None);
        let v = vec!["é\\a".to_string(), "b".into()];
        assert_eq!(from_multi(&to_multi(&v)), v);
        assert_eq!(to_multi(&[]), [0, 0]);
        assert!(from_multi(&[0, 0]).is_empty());
    }

    #[test]
    fn reponse_de_vector_verify() {
        let t = "Emplacements XInput\r\n  0 : occupé, type manette\r\n  1 : libre\r\n  2 : occupé, x\r\n  3 : libre\r\n";
        assert_eq!(count_slots(t), Some(2));
        assert_eq!(count_slots("Erreur"), None);
    }

    /// Vrais appels à Windows : la liste contient au moins ce test, une seule session est lue.
    #[test]
    fn programmes_de_cette_session() {
        let me = std::env::current_exe().unwrap();
        let me = me.file_name().unwrap().to_string_lossy().to_lowercase();
        assert!(running_executables().contains(&me));
        // Windows peut refuser cette liste : le programme se rabat alors sur l'autre.
        assert!(own_processes().is_none_or(|own| own.iter().any(|(_, n)| n.to_lowercase() == me)));
        // Les programmes proposés sont tous reconnus par l'activation automatique.
        let all = running_executables();
        for n in windowed_programs() {
            let n = n.to_lowercase();
            assert!(
                n != me && all.contains(&n) && !HOSTS.contains(&n.as_str()),
                "{n}"
            );
        }
        session_on_screen(); // la réponse dépend de la machine, l'appel doit seulement aboutir
    }

    /// Relancé pendant que l'ancien finit de se fermer : il attend, puis démarre.
    #[test]
    fn relance_pendant_la_fermeture() {
        let old = SingleInstance::acquire("fenêtre absente", true).unwrap();
        let start = Instant::now();
        let t = std::thread::spawn(move || {
            let new = SingleInstance::acquire("fenêtre absente", true);
            (new.is_some(), start.elapsed())
        });
        std::thread::sleep(Duration::from_millis(400));
        drop(old);
        let (started, waited) = t.join().unwrap();
        assert!(started && waited >= Duration::from_millis(400));
    }

    /// Une fenêtre cachée, comme celle d'un VECTOR qui se ferme, ne doit pas arrêter la relance.
    #[test]
    fn fenetre_cachee_ignoree() {
        let (class, title) = (wide("STATIC"), wide("VECTOR, essai de fenêtre cachée"));
        // SAFETY: classe fournie par Windows, chaînes vivantes, fenêtre détruite par le même fil.
        unsafe {
            let w = CreateWindowExW(
                0,
                class.as_ptr(),
                title.as_ptr(),
                WS_POPUP,
                0,
                0,
                1,
                1,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null(),
            );
            assert!(!w.is_null() && FindWindowW(class.as_ptr(), title.as_ptr()) == w);
            assert!(shown_window("STATIC", "VECTOR, essai de fenêtre cachée").is_null());
            DestroyWindow(w);
        }
    }

    #[test]
    fn identifiants() {
        assert_eq!(
            parse_ids(r"\\?\HID#VID_1532&PID_0A74&IG_00#x"),
            Some((0x1532, 0x0A74, true))
        );
        assert_eq!(
            parse_ids(r"\\?\hid#vid_054c&pid_0ce6#x"),
            Some((0x054C, 0x0CE6, false))
        );
        assert_eq!(
            parse_ids(r"\\?\HID#{00001124-0000-1000-8000-00805f9b34fb}_VID&0002054c_PID&09cc#x"),
            Some((0x054C, 0x09CC, false))
        );
        assert_eq!(parse_ids("VID_15"), None);
    }

    #[test]
    fn minuteur_ne_revient_pas_trop_tot() {
        let t = Ticker::default();
        let s = Instant::now();
        for _ in 0..20 {
            t.wait(Duration::from_millis(1));
        }
        let e = s.elapsed().as_secs_f64();
        assert!(e > 0.015 && e < 0.5, "{e}");
    }

    #[test]
    fn service_inexistant() {
        assert_eq!(
            service_state("VectorServiceInexistant"),
            ServiceState::Absent
        );
    }
}
