use chrono::Utc;
use futures_util::{SinkExt, StreamExt};
use portable_pty::{native_pty_system, ChildKiller, CommandBuilder, MasterPty, PtySize};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;
use tauri::{Emitter, Manager};

mod rustdesk_update;
mod menubar;
mod desklet;
mod vbox;
mod reverse_share;
mod linux_audio;
mod krdp_audio;
mod rdp_options;
mod cups;
#[cfg(target_os = "macos")]
mod cosmic_resize;
#[cfg(target_os = "macos")]
mod wayland;
mod pc;

// Die App heisst seit der Umbenennung RemoteDeskRDP. Die folgenden drei
// Bezeichner behalten trotzdem den alten Namen: An ihnen haengen der
// Profilordner, die Kennwoerter im Schluesselbund und die Umgebungsvariable
// aus der Dokumentation. Eine Umbenennung wuerde bestehende Profile und
// Kennwoerter unauffindbar machen.
const PROFILE_DIRECTORY: &str = "RemoteDesk";
const PROFILE_FILE: &str = "profiles.json";
const KEYCHAIN_SERVICE: &str = "com.nojan.remotedesk.password";
// Eigener Dienst, damit das Gatewaykennwort neben dem Sitzungskennwort unter
// derselben Profil-ID liegen kann. KEYCHAIN_SERVICE darf nicht angetastet
// werden -- daran hängen die bereits gespeicherten Kennwörter.
const GATEWAY_KEYCHAIN_SERVICE: &str = "com.nojan.remotedesk.gateway";
/// S3 Secret Access Key und Swift-Kennwort sind nicht mit RDP/VNC-Passwörtern
/// vermischt. So kann ein Objekt-Storage-Profil niemals ein Sitzungskennwort
/// eines älteren Profils übernehmen.
const OBJECT_STORAGE_KEYCHAIN_SERVICE: &str = "com.nojan.remotedesk.object-storage";
const DEFAULT_GATEWAY_PORT: u16 = 443;
const DEFAULT_VNC_PORT: u16 = 5900;
const DEFAULT_SSH_PORT: u16 = 22;
const DEFAULT_SSH_TERMINAL: &str = "xterm-256color";
const DEFAULT_SWIFT_IDENTITY_PATH: &str = "/identity/v3";
const BACKEND_OVERRIDE: &str = "REMOTEDESK_RDP_EXECUTABLE";
static PROFILE_WRITE_SEQUENCE: AtomicU64 = AtomicU64::new(0);
static SSH_SESSION_SEQUENCE: AtomicU64 = AtomicU64::new(0);
/// Serialisiert Deskriptor-Erzeugung und `fork` von Sitzungsprozessen; macOS
/// hat kein `pipe2`, das atomar mit CLOEXEC anlegt.
static SPAWN_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

// Fehler gehen als Code an die Oberfläche, nicht als fertiger Satz -- sonst
// bliebe die Meldung deutsch, auch wenn der Nutzer auf Englisch umschaltet.
// Das Frontend schlägt den Code in seinen Wörterbüchern nach.
// Parameter hängen hinter dem Unit-Separator und ersetzen dort {0}, {1} …

/// Fehlercode mit einem Parameter, etwa einer Meldung des Betriebssystems.
fn err1(code: &str, argument: impl std::fmt::Display) -> String {
    format!("{code}\u{1f}{argument}")
}
const DEFAULT_WIDTH: u16 = 1600;
const DEFAULT_HEIGHT: u16 = 1000;

#[derive(Clone, Copy, Debug, Default, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
enum FolderMode {
    #[default]
    Native,
    Off,
    Sshfs,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct RemoteProfile {
    #[serde(default)]
    pc: pc::Settings,
    #[serde(default)]
    vm_ssh: String,
    #[serde(default)]
    vm_console: String,
    #[serde(default)]
    vm_guest: String,
    #[serde(default)]
    vm_name: String,
    #[serde(default = "default_vm_wait")]
    vm_wait: u16,
    #[serde(default)]
    vm_stop: bool,
    #[serde(skip)]
    started: Option<Arc<vbox::Started>>,
    id: String,
    name: String,
    /// Fehlte dieses Feld in älteren Dateien, war das Profil immer ein
    /// FreeRDP-Profil. Der Default hält diese Profile unverändert lauffähig.
    #[serde(default)]
    protocol: Protocol,
    #[serde(default)]
    rustdesk_mode: RustDeskMode,
    #[serde(default)]
    rustdesk_relay: bool,
    #[serde(default)]
    rustdesk_approval: bool,
    #[serde(default)]
    rustdesk_confirm: bool,
    #[serde(default)]
    rustdesk_minimize: bool,
    host: String,
    username: String,
    domain: String,
    rdp_tcp_port: u16,
    rdp_udp_port: u16,
    #[serde(default = "default_vnc_port")]
    vnc_port: u16,
    #[serde(default = "default_ssh_port")]
    ssh_port: u16,
    #[serde(default = "default_ssh_terminal")]
    ssh_terminal: String,
    /// Optionaler Serverbefehl für SSH ohne X11; alte Profile öffnen eine Shell.
    #[serde(default)]
    ssh_command: String,
    /// Startet einen Serverprozess ohne Remote-PTY und mit umgeleiteten Streams.
    #[serde(default)]
    ssh_command_detached: bool,
    /// Erst nach erfolgreicher Übergabe schließen; SSH-Fehler bleiben sichtbar.
    #[serde(default)]
    ssh_close_after_launch: bool,
    /// X11-Fenster werden nur für reguläre SSH-Sitzungen weitergeleitet.
    #[serde(default)]
    x11_forwarding: bool,
    /// Optionaler, bewusst vom Profilinhaber bestimmter Befehl auf dem Server.
    /// Er wird erst nach dem SSH-Ziel übergeben und daher nie lokal ausgeführt.
    #[serde(default)]
    x11_command: String,
    /// Nur auf ausdrücklichen Wunsch beendet die App XQuartz nach der
    /// zugehörigen X11-Sitzung. Der Standard schützt andere X11-Programme.
    #[serde(default)]
    x11_close_xquartz: bool,
    /// Gemeinsame Objekt-Storage-Angaben. Die Geheimnisse selbst liegen nie in
    /// profiles.json, sondern ausschließlich im macOS-Schlüsselbund.
    #[serde(default)]
    object_endpoint: String,
    #[serde(default)]
    object_region: String,
    #[serde(default)]
    object_access_key: String,
    #[serde(default)]
    object_container: String,
    #[serde(default = "default_true")]
    object_path_style: bool,
    #[serde(default)]
    swift_project: String,
    #[serde(default)]
    swift_user_domain: String,
    #[serde(default)]
    swift_project_domain: String,
    /// Keystone-Endpunkte sind anbieterspezifisch. Er bleibt getrennt vom
    /// Standort, damit zum Beispiel /v3 oder /identity/v3 auswählbar ist.
    #[serde(default = "default_swift_identity_path")]
    swift_identity_path: String,
    #[serde(default)]
    swift_auth_version: SwiftAuthVersion,
    udp_preferred: bool,
    clipboard: bool,
    audio: bool,
    #[serde(default)]
    audio_ssh: String,
    #[serde(default)]
    krdp_audio_ssh: String,
    #[serde(default)]
    rdp_target: cups::Target,
    #[serde(default)]
    cups_ssh: String,
    #[serde(default)]
    mac_printer: String,
    // Ältere Profile kennen die Anzeigefelder noch nicht.
    #[serde(default)]
    display_mode: DisplayMode,
    #[serde(default = "default_width")]
    width: u16,
    #[serde(default = "default_height")]
    height: u16,
    #[serde(default)]
    resize_behavior: ResizeBehavior,
    #[serde(default)]
    color_depth: ColorDepth,
    #[serde(default)]
    shared_folders: Vec<SharedFolder>,
    #[serde(default)]
    folder_mode: FolderMode,
    #[serde(default)]
    resize_guest: String,
    #[serde(default)]
    resize_output: String,
    #[serde(default)]
    share_guest: String,
    #[serde(default)]
    share_write: bool,
    #[serde(default)]
    ssh_folders: Vec<SharedFolder>,
    // Ältere Profile kennen die Druckerfreigabe noch nicht.
    #[serde(default)]
    printer: bool,
    #[serde(default)]
    smartcard: bool,
    #[serde(default)]
    video: bool,
    /// Wiederverbindung nach einem kurzen Aussetzer.
    ///
    /// In FreeRDP ist `AutoReconnectionEnabled` per Vorgabe **FALSE**
    /// (libfreerdp/core/settings.c, Z. 1215); ein einziger verlorener Takt
    /// beendet die Sitzung sonst endgültig. Bestandsprofile bekommen die
    /// Option daher **eingeschaltet** – sie wurde genau deswegen eingeführt.
    #[serde(default = "default_true")]
    auto_reconnect: bool,
    // Gateway (RD Gateway / RDS-Gatewayserver). Ältere Profile kennen es nicht.
    #[serde(default)]
    gateway_enabled: bool,
    #[serde(default)]
    gateway_host: String,
    #[serde(default = "default_gateway_port")]
    gateway_port: u16,
    #[serde(default)]
    gateway_username: String,
    #[serde(default)]
    gateway_domain: String,
    /// Mikrofon in die Sitzung umleiten (Kanal audin).
    #[serde(default)]
    microphone: bool,
    /// Skalierung der Gegenstelle in Prozent. 0 überlässt sie dem Server.
    /// FreeRDP nimmt für `/scale:` nur 100, 140 und 180 an.
    #[serde(default)]
    scale: u16,
    /// Skalierung des entfernten Desktops in Prozent (100–500), 0 = Vorgabe.
    #[serde(default)]
    scale_desktop: u16,
    /// Verbindet zur Konsolen- bzw. Administratorsitzung (`+admin`).
    #[serde(default)]
    admin_session: bool,
    /// Anmeldung über Microsoft Entra ID (`/sec:aad`). Die Anmeldeseite
    /// öffnet RemoteDeskRDP in einem eigenen Fenster.
    #[serde(default)]
    entra_id: bool,
    /// Sitzung über mehrere Monitore (`/multimon`).
    #[serde(default)]
    multimon: bool,
    /// Kommagetrennte Monitorkennungen für `/monitors:`; leer = alle.
    #[serde(default)]
    monitors: String,
    /// Tastaturlayout als Hex-Kennung (z. B. 0x00000407) oder Name.
    #[serde(default)]
    keyboard_layout: String,
    #[serde(default)]
    keyboard_remap: String,
    #[serde(default)]
    extra_rdp_args: String,
    /// Windows-Zeitzonenname, z. B. "W. Europe Standard Time".
    #[serde(default)]
    timezone: String,
    /// Frühere RemoteApp-Felder. Die Funktion ist entfernt, weil der SDL-Client
    /// RAIL-Fenster nicht darstellt; die Felder bleiben nur, damit alte
    /// Profile weiterhin laden.
    #[serde(default)]
    remote_app_program: String,
    #[serde(default)]
    remote_app_cmd: String,
    #[serde(default)]
    remote_app_name: String,
    certificate_mode: CertificateMode,
    updated_at: String,
}

/// Das Protokoll bestimmt sowohl die Eingabemaske als auch den gestarteten
/// Client. VNC wird in einem eigenen Fenster mit dem eingebetteten
/// noVNC-Viewer dargestellt.
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "lowercase")]
enum Protocol {
    #[default]
    Rdp,
    Vrde,
    Rustdesk,
    Vnc,
    Ssh,
    Sftp,
    Mosh,
    S3,
    Swift,
}

/// v2 bleibt ausschließlich für ältere Clouds auswählbar. Aktuelle Keystone-
/// Installationen unterstützen laut OpenStack nur noch v3; neue Profile
/// starten deshalb zwingend mit v3.
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "lowercase")]
enum SwiftAuthVersion {
    V2,
    #[default]
    V3,
}

fn default_width() -> u16 {
    DEFAULT_WIDTH
}

fn default_gateway_port() -> u16 {
    DEFAULT_GATEWAY_PORT
}

fn default_vm_wait() -> u16 { 30 }

fn default_vnc_port() -> u16 {
    DEFAULT_VNC_PORT
}

fn default_ssh_port() -> u16 { DEFAULT_SSH_PORT }
fn default_ssh_terminal() -> String { DEFAULT_SSH_TERMINAL.into() }
fn default_swift_identity_path() -> String { DEFAULT_SWIFT_IDENTITY_PATH.into() }

fn default_true() -> bool {
    true
}

fn default_height() -> u16 {
    DEFAULT_HEIGHT
}

#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "lowercase")]
enum DisplayMode {
    /// Fenster mit der im Profil hinterlegten Größe.
    #[default]
    Window,
    /// Fenster füllt die nutzbare Bildschirmfläche ohne Menü- und Dock-Bereich.
    WorkArea,
    Fullscreen,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "lowercase")]
enum ResizeBehavior {
    /// Der Server passt die Auflösung an die Fenstergröße an (benötigt Serverunterstützung).
    #[default]
    Dynamic,
    /// Das Bild wird auf die Fenstergröße skaliert; funktioniert mit jedem Server.
    Scale,
    /// Feste Auflösung, das Fenster bleibt unveränderlich.
    Fixed,
}

/// Ein als Laufwerk in die Sitzung gereichter Ordner.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
struct SharedFolder {
    name: String,
    path: String,
}

/// FreeRDP nimmt nur 32, 24, 16, 15 und 8 entgegen und bricht sonst mit einem
/// Argumentfehler ab.
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq)]
enum ColorDepth {
    /// Ohne `/bpp` handeln Client und Server die Farbtiefe selbst aus.
    #[default]
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "32")]
    Bits32,
    #[serde(rename = "24")]
    Bits24,
    #[serde(rename = "16")]
    Bits16,
    #[serde(rename = "15")]
    Bits15,
    #[serde(rename = "8")]
    Bits8,
}

impl ColorDepth {
    fn bits(self) -> Option<u8> {
        match self {
            ColorDepth::Auto => None,
            ColorDepth::Bits32 => Some(32),
            ColorDepth::Bits24 => Some(24),
            ColorDepth::Bits16 => Some(16),
            ColorDepth::Bits15 => Some(15),
            ColorDepth::Bits8 => Some(8),
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
enum CertificateMode {
    Prompt,
    Tofu,
    Ignore,
}

fn config_dir() -> Result<PathBuf, String> {
    let base = dirs::data_dir().ok_or_else(|| "err.configDirMissing".to_string())?;
    Ok(base.join(PROFILE_DIRECTORY))
}

fn profile_path() -> Result<PathBuf, String> {
    Ok(config_dir()?.join(PROFILE_FILE))
}

fn read_profiles() -> Result<Vec<RemoteProfile>, String> {
    let path = profile_path()?;
    if !path.exists() {
        return Ok(Vec::new());
    }
    let data = fs::read_to_string(&path)
        .map_err(|e| err1("err.profileFileUnreadable", format!("{}: {e}", path.display())))?;
    serde_json::from_str(&data).map_err(|e| err1("err.profileFileInvalid", e))
}

fn write_profiles(profiles: &[RemoteProfile]) -> Result<(), String> {
    let directory = config_dir()?;
    fs::create_dir_all(&directory)
        .map_err(|e| err1("err.profileDirectory", format!("{}: {e}", directory.display())))?;
    let serialized = serde_json::to_string_pretty(profiles).map_err(|e| err1("err.profileWrite", e))?;
    // Jede Schreiboperation erhält eine eigene Datei. Ein fester Name würde
    // parallele Instanzen beim Schreiben oder Umbenennen kollidieren lassen.
    let (temporary, mut file) = (0..100)
        .find_map(|_| {
            let sequence = PROFILE_WRITE_SEQUENCE.fetch_add(1, Ordering::Relaxed);
            let path = directory.join(format!(".profiles.json.{}.{}.tmp", std::process::id(), sequence));
            // Die Datei enthält Hosts und Benutzernamen; nur der Besitzer darf lesen.
            let mut options = fs::OpenOptions::new();
            options.write(true).create_new(true);
            #[cfg(unix)]
            std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
            match options.open(&path) {
                Ok(file) => Some(Ok((path, file))),
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => None,
                Err(error) => Some(Err(err1("err.profileWrite", error))),
            }
        })
        .unwrap_or_else(|| Err("err.profileWriteNoTempFile".to_string()))?;
    if let Err(error) = file.write_all(serialized.as_bytes()).and_then(|_| file.sync_all()) {
        let _ = fs::remove_file(&temporary);
        return Err(err1("err.profileWrite", error));
    }
    drop(file);
    if let Err(error) = fs::rename(&temporary, profile_path()?) {
        let _ = fs::remove_file(&temporary);
        return Err(err1("err.profileWrite", error));
    }
    // Erst das Sichern des Ordners macht die Umbenennung absturzsicher.
    if let Ok(handle) = fs::File::open(&directory) {
        let _ = handle.sync_all();
    }
    Ok(())
}

/// Die Optionen reisen zeilenweise über `/args-from:stdin`; Umbrüche würden
/// daraus zusätzliche FreeRDP-Argumente machen.
fn ensure_single_line(value: &str) -> Result<(), String> {
    if value.contains('\n') || value.contains('\r') {
        Err("err.argumentLineBreak".into())
    } else {
        Ok(())
    }
}

fn validate_shared_folder(folder: &SharedFolder) -> Result<(), String> {
    let name = folder.name.trim();
    let path = folder.path.trim();
    if name.is_empty() || path.is_empty() {
        return Err("err.shareNeedsNameAndPath".into());
    }
    ensure_single_line(name)?;
    ensure_single_line(path)?;
    if name.contains(',') || path.contains(',') {
        return Err(err1("err.shareNoComma", name));
    }
    Ok(())
}

impl RemoteProfile {
    fn is_krdp(&self) -> bool {
        self.protocol == Protocol::Rdp && self.rdp_target == cups::Target::Krdp
    }

    fn use_multimon(&self) -> bool {
        self.multimon && !self.is_krdp()
    }
}

fn validate_profile(profile: &RemoteProfile) -> Result<(), String> {
    vbox::validate(profile)?;
    reverse_share::validate(profile)?;
    if cups::enabled(profile) && profile.mac_printer.is_empty() {
        return Err("cups.missing".into());
    }
    if matches!(profile.protocol, Protocol::Rdp | Protocol::Vnc) {
        pc::validate(profile)?;
    }
    if profile.id.trim().is_empty() || profile.name.trim().is_empty() {
        return Err("err.profileNeedsIdAndName".into());
    }
    if profile.protocol == Protocol::Rustdesk {
        pc::validate(profile)?;
        return rustdesk_id(&profile.host).map(|_| ());
    }
    // Objekt-Speicher lebt nur noch als Altbestand in der Profildatei.
    if matches!(profile.protocol, Protocol::S3 | Protocol::Swift) {
        return Err("err.objectStorageMoved".into());
    }
    if profile.host.trim().is_empty() || profile.host.chars().any(char::is_whitespace) {
        return Err("err.hostRequired".into());
    }
    // Ein führender Bindestrich würde von ssh, sftp, mosh oder FreeRDP als
    // Option gelesen statt als Ziel.
    if profile.host.trim().starts_with('-') || profile.username.trim().starts_with('-') {
        return Err("err.leadingDash".into());
    }
    // `host:port` sähe für FreeRDP wie ein Ziel mit Port aus und würde das
    // Portfeld überstimmen; IPv6-Adressen haben mindestens zwei Doppelpunkte.
    if matches!(profile.protocol, Protocol::Rdp | Protocol::Vrde) && profile.host.matches(':').count() == 1 {
        return Err("err.hostColon".into());
    }
    ensure_single_line(&profile.username)?;
    ensure_single_line(&profile.domain)?;
    if profile.protocol == Protocol::Rdp && profile.folder_mode == FolderMode::Native && !matches!(profile.rdp_target, cups::Target::Gnome | cups::Target::Krdp) {
        for folder in &profile.shared_folders {
            validate_shared_folder(folder)?;
        }
    }
    // u16 stellt sicher, dass ein gesetzter Port im zulässigen Bereich liegt.
    if matches!(profile.protocol, Protocol::Rdp | Protocol::Vrde) && (profile.rdp_tcp_port == 0 || profile.rdp_udp_port == 0) {
        return Err("err.portRange".into());
    }
    if profile.protocol == Protocol::Vnc && profile.vnc_port == 0 {
        return Err("err.portRange".into());
    }
    if matches!(profile.protocol, Protocol::Ssh | Protocol::Sftp | Protocol::Mosh) && profile.ssh_port == 0 {
        return Err("err.portRange".into());
    }
    if matches!(profile.protocol, Protocol::Ssh | Protocol::Sftp | Protocol::Mosh) {
        let terminal = profile.ssh_terminal.trim();
        if terminal.is_empty() || terminal.len() > 64 || !terminal.bytes().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'+' | b'-')) {
            return Err("err.sshTerminalInvalid".into());
        }
    }
    ensure_single_line(&profile.ssh_command)?;
    if profile.ssh_command.len() > 1024 {
        return Err("err.sshCommandInvalid".into());
    }
    ensure_single_line(&profile.x11_command)?;
    if profile.x11_command.len() > 1024 {
        return Err("err.x11CommandInvalid".into());
    }
    // Bei mehreren Monitoren bestimmt die Bildschirmanordnung die Größe; die
    // Felder des Fenstermodus werden dann nicht gelesen.
    if matches!(profile.protocol, Protocol::Rdp | Protocol::Vrde) && profile.display_mode == DisplayMode::Window && !profile.use_multimon() {
        // FreeRDP verlangt Vielfache von 2 und lehnt Winzformate ab.
        if profile.width < 640 || profile.height < 480 {
            return Err("err.windowTooSmall".into());
        }
        if !profile.width.is_multiple_of(2) || !profile.height.is_multiple_of(2) {
            return Err("err.oddDimensions".into());
        }
    }
    if matches!(profile.protocol, Protocol::Rdp | Protocol::Vrde) && profile.gateway_enabled {
        let host = profile.gateway_host.trim();
        if host.is_empty() || host.chars().any(char::is_whitespace) {
            return Err("err.gatewayHostRequired".into());
        }
        if host.contains(':') {
            return Err("err.gatewayHostColon".into());
        }
        if host.starts_with('-') {
            return Err("err.leadingDash".into());
        }
        if profile.gateway_port == 0 {
            return Err("err.gatewayPortRange".into());
        }
        ensure_single_line(&profile.gateway_username)?;
        ensure_single_line(&profile.gateway_domain)?;
    }
    if matches!(profile.protocol, Protocol::Rdp | Protocol::Vrde) {
        validate_rdp_extras(profile)?;
    }
    Ok(())
}

/// Werte, die FreeRDP als Teil einer kommagetrennten Liste liest
/// (`/kbd:`, `/app:`). Ein Komma würde die Liste zerreissen, Anführungszeichen
/// brechen die Zerlegung ab (siehe `gateway_value`). Maskieren wäre möglich,
/// aber in Programmpfaden und Layoutnamen kommen beide Zeichen praktisch nie vor.
fn ensure_list_value(value: &str) -> Result<(), String> {
    ensure_single_line(value)?;
    if value.contains(',') || value.contains('"') || value.contains('\'') {
        return Err("err.listValueInvalid".into());
    }
    Ok(())
}

fn validate_rdp_extras(profile: &RemoteProfile) -> Result<(), String> {
    // `/sec:aad` erwartet ein Konto wie name@firma.de; ohne Benutzer bricht
    // FreeRDP erst beim Anmelden mit einer wenig hilfreichen Meldung ab.
    if profile.entra_id && profile.username.trim().is_empty() {
        return Err("err.entraIdUsername".into());
    }
    if !matches!(profile.scale, 0 | 100 | 140 | 180) {
        return Err("err.scaleInvalid".into());
    }
    if profile.scale_desktop != 0 && !(100..=500).contains(&profile.scale_desktop) {
        return Err("err.scaleDesktopInvalid".into());
    }
    // Mit `/multimon` bestimmt die Monitoranordnung die Größe; `/smart-sizing`
    // würde das Bild zusätzlich verzerren.
    if profile.use_multimon() && profile.resize_behavior == ResizeBehavior::Scale {
        return Err("err.multimonScale".into());
    }
    ensure_list_value(profile.keyboard_layout.trim())?;
    rdp_options::arguments(profile)?;
    let monitors = profile.monitors.trim();
    if !profile.is_krdp() && !monitors.is_empty()
        && (monitors.len() > 64
            || !monitors.split(',').all(|id| !id.is_empty() && id.len() <= 10 && id.bytes().all(|b| b.is_ascii_digit())))
    {
        return Err("err.monitorsInvalid".into());
    }
    // Eine Monitorliste ohne `/multimon` bleibt gespeichert, wird aber beim
    // Start nicht übergeben – ältere Profile sollen weiter verbinden.
    let timezone = profile.timezone.trim();
    ensure_single_line(timezone)?;
    if timezone.len() > 128 || timezone.starts_with('-') {
        return Err("err.timezoneInvalid".into());
    }
    Ok(())
}

fn keychain_account(profile_id: &str) -> Result<&str, String> {
    if profile_id.trim().is_empty()
        || profile_id.len() > 128
        || profile_id.chars().any(|c| c.is_whitespace() || c.is_control())
    {
        return Err("err.badProfileId".into());
    }
    Ok(profile_id)
}

#[tauri::command(async)]
fn save_password(profile_id: String, password: String) -> Result<(), String> {
    let account = keychain_account(&profile_id)?;
    if password.is_empty() || password.contains('\n') || password.contains('\r') {
        return Err("err.emptyPassword".into());
    }
    #[cfg(target_os = "macos")]
    {
        security_framework::passwords::set_generic_password(KEYCHAIN_SERVICE, account, password.as_bytes())
            .map_err(|e| err1("err.keychain", e))
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = (account, password);
        Err("err.keychainOnlyMacos".into())
    }
}

/// Liest ein Geheimnis. Nur ein fehlender Eintrag bedeutet "kein Kennwort";
/// ein gesperrter Schlüsselbund oder verweigerter Zugriff wird gemeldet,
/// statt still ohne Kennwort zu verbinden.
fn read_secret(service: &str, profile_id: &str) -> Result<Option<String>, String> {
    let account = keychain_account(profile_id)?;
    #[cfg(target_os = "macos")]
    {
        match security_framework::passwords::get_generic_password(service, account) {
            Ok(secret) => String::from_utf8(secret).map(Some).map_err(|_| "err.keychainInvalidUtf8".to_string()),
            Err(error) if error.code() == security_framework_sys::base::errSecItemNotFound => Ok(None),
            Err(error) => Err(err1("err.keychain", error)),
        }
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = (service, account);
        Ok(None)
    }
}

fn profile_password(profile_id: &str) -> Result<Option<String>, String> {
    read_secret(KEYCHAIN_SERVICE, profile_id)
}

#[tauri::command(async)]
fn load_password(profile_id: String) -> Result<Option<String>, String> {
    profile_password(&profile_id)
}

/// Entfernt nur das Sitzungskennwort. Ein fehlender Eintrag ist kein Fehler:
/// das Passwortfeld darf ohne Vorbedingung geleert werden.
#[tauri::command(async)]
fn forget_password(profile_id: String) -> Result<(), String> {
    let account = keychain_account(&profile_id)?;
    #[cfg(target_os = "macos")]
    {
        match security_framework::passwords::delete_generic_password(KEYCHAIN_SERVICE, account) {
            Ok(()) => Ok(()),
            Err(error) if error.code() == security_framework_sys::base::errSecItemNotFound => Ok(()),
            Err(error) => Err(err1("err.keychain", error)),
        }
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = account;
        Err("err.keychainOnlyMacos".into())
    }
}

#[tauri::command(async)]
fn save_gateway_password(profile_id: String, password: String) -> Result<(), String> {
    let account = keychain_account(&profile_id)?;
    if password.is_empty() || password.contains('\n') || password.contains('\r') {
        return Err("err.emptyPassword".into());
    }
    #[cfg(target_os = "macos")]
    {
        security_framework::passwords::set_generic_password(GATEWAY_KEYCHAIN_SERVICE, account, password.as_bytes())
            .map_err(|e| err1("err.keychain", e))
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = (account, password);
        Err("err.keychainOnlyMacos".into())
    }
}

fn gateway_password(profile_id: &str) -> Result<Option<String>, String> {
    read_secret(GATEWAY_KEYCHAIN_SERVICE, profile_id)
}

#[tauri::command(async)]
fn load_gateway_password(profile_id: String) -> Result<Option<String>, String> {
    gateway_password(&profile_id)
}

/// Entfernt nur das Gatewaykennwort. Ein fehlender Eintrag ist kein Fehler.
#[tauri::command(async)]
fn forget_gateway_password(profile_id: String) -> Result<(), String> {
    let account = keychain_account(&profile_id)?;
    #[cfg(target_os = "macos")]
    {
        match security_framework::passwords::delete_generic_password(GATEWAY_KEYCHAIN_SERVICE, account) {
            Ok(()) => Ok(()),
            Err(error) if error.code() == security_framework_sys::base::errSecItemNotFound => Ok(()),
            Err(error) => Err(err1("err.keychain", error)),
        }
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = account;
        Err("err.keychainOnlyMacos".into())
    }
}

/// Entfernt beide Kennwörter eines Profils aus dem Schlüsselbund. Ein fehlender
/// Eintrag ist der Normalfall -- etwa wenn nie ein Gatewaykennwort gesetzt
/// wurde -- und deshalb kein Fehler.
fn forget_passwords(profile_id: &str) {
    let Ok(account) = keychain_account(profile_id) else {
        return;
    };
    #[cfg(target_os = "macos")]
    for service in [KEYCHAIN_SERVICE, GATEWAY_KEYCHAIN_SERVICE, OBJECT_STORAGE_KEYCHAIN_SERVICE] {
        let _ = security_framework::passwords::delete_generic_password(service, account);
    }
    #[cfg(not(target_os = "macos"))]
    let _ = account;
}

/// Serialisiert Read-Modify-Write-Zugriffe auf die gemeinsame Profildatei.
#[derive(Default)]
struct ProfileStore(Mutex<()>);

fn lock_profiles(store: &ProfileStore) -> Result<std::sync::MutexGuard<'_, ()>, String> {
    store.0.lock().map_err(|_| "err.profileLock".into())
}

#[tauri::command(async)]
fn list_profiles(store: tauri::State<'_, ProfileStore>) -> Result<Vec<RemoteProfile>, String> {
    let _guard = lock_profiles(&store)?;
    let mut profiles = read_profiles()?;
    // Objekt-Speicher wird seit der Übergabe an DualBeam nicht mehr von
    // RemoteDeskRDP angeboten. Alte Einträge bleiben als reversible Daten im
    // Profilarchiv, erscheinen aber nicht mehr in dieser App.
    profiles.retain(|profile| !matches!(profile.protocol, Protocol::S3 | Protocol::Swift));
    // Zeitstempel als Zeitpunkt vergleichen: Unterschiedliche Nachkommastellen
    // oder Zeitzonen würden einen reinen Textvergleich verfälschen.
    let instant = |value: &str| chrono::DateTime::parse_from_rfc3339(value).ok().map(|time| time.with_timezone(&Utc));
    profiles.sort_by(|a, b| match (instant(&a.updated_at), instant(&b.updated_at)) {
        (Some(left), Some(right)) => right.cmp(&left),
        _ => b.updated_at.cmp(&a.updated_at),
    });
    Ok(profiles)
}

#[tauri::command(async)]
fn save_profile(app: tauri::AppHandle, profile: RemoteProfile, store: tauri::State<'_, ProfileStore>) -> Result<RemoteProfile, String> {
    let saved = save_profile_locked(profile, &store)?;
    menubar::sync_tray(&app);
    Ok(saved)
}

fn save_profile_locked(profile: RemoteProfile, store: &ProfileStore) -> Result<RemoteProfile, String> {
    let _guard = lock_profiles(store)?;
    if matches!(profile.protocol, Protocol::S3 | Protocol::Swift) {
        return Err("err.objectStorageMoved".into());
    }
    validate_profile(&profile)?;
    let mut profiles = read_profiles()?;
    if let Some(index) = profiles.iter().position(|item| item.id == profile.id) {
        profiles[index] = profile.clone();
    } else {
        profiles.push(profile.clone());
    }
    write_profiles(&profiles)?;
    Ok(profile)
}

#[tauri::command(async)]
fn delete_profile(app: tauri::AppHandle, id: String, store: tauri::State<'_, ProfileStore>) -> Result<(), String> {
    keychain_account(&id)?;
    {
        let _guard = lock_profiles(&store)?;
        let mut profiles = read_profiles()?;
        profiles.retain(|profile| profile.id != id);
        write_profiles(&profiles)?;
    }
    // Erst nach dem erfolgreichen Schreiben: schlägt das Schreiben fehl, bleibt
    // das Profil bestehen und soll sein Kennwort behalten.
    forget_passwords(&id);
    menubar::sync_tray(&app);
    Ok(())
}

const SHORTCUT_EXECUTABLE: &str = "open-connection";
const SHORTCUT_BUNDLE_PREFIX: &str = "com.nojan.remotedesk.shortcut.";
const SHORTCUT_NAME_LIMIT: usize = 80;

/// Deep-Link, der genau dieses Profil verbindet. Die ID wird formular-kodiert;
/// danach enthält die URL keine Zeichen mehr, die in einfachen
/// Shell-Anführungszeichen etwas bedeuten.
fn connect_url(profile_id: &str) -> String {
    let mut url = tauri::Url::parse("remotedesk://connect").expect("statische URL");
    url.query_pairs_mut().append_pair("id", profile_id);
    url.into()
}

/// Dateiname der Verknüpfung: ohne Pfadtrenner, nicht versteckt, begrenzt.
fn shortcut_file_name(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| if c == '/' || c == ':' || c.is_control() { '-' } else { c })
        .collect();
    let cleaned: String = cleaned.trim().trim_start_matches('.').trim_start().chars().take(SHORTCUT_NAME_LIMIT).collect();
    let cleaned = cleaned.trim_end();
    if cleaned.is_empty() { "RemoteDesk".into() } else { cleaned.to_string() }
}

fn shortcut_bundle_id(profile_id: &str) -> String {
    let suffix: String = profile_id
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' { c } else { '-' })
        .collect();
    format!("{SHORTCUT_BUNDLE_PREFIX}{suffix}")
}

fn shortcut_info_plist(name: &str, profile_id: &str, with_icon: bool) -> String {
    let name = xml_escape(name);
    let bundle_id = xml_escape(&shortcut_bundle_id(profile_id));
    let icon = if with_icon { "\n  <key>CFBundleIconFile</key>\n  <string>icon</string>" } else { "" };
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleDevelopmentRegion</key>
  <string>de</string>
  <key>CFBundleExecutable</key>
  <string>{SHORTCUT_EXECUTABLE}</string>
  <key>CFBundleIdentifier</key>
  <string>{bundle_id}</string>
  <key>CFBundleName</key>
  <string>{name}</string>
  <key>CFBundleDisplayName</key>
  <string>{name}</string>
  <key>CFBundlePackageType</key>
  <string>APPL</string>
  <key>CFBundleShortVersionString</key>
  <string>1.0</string>
  <key>CFBundleVersion</key>
  <string>1</string>{icon}
  <key>LSUIElement</key>
  <true/>
</dict>
</plist>
"#
    )
}

fn shortcut_script(profile_id: &str) -> String {
    format!("#!/bin/sh\nexec /usr/bin/open '{}'\n", connect_url(profile_id))
}

/// Stammt das Bundle von uns und gehört es zu diesem Profil? Nur dann darf
/// eine neue Verknüpfung es ersetzen.
fn is_shortcut_for(path: &Path, profile_id: &str) -> bool {
    let marker = format!("<string>{}</string>", xml_escape(&shortcut_bundle_id(profile_id)));
    std::fs::read_to_string(path.join("Contents/Info.plist")).is_ok_and(|plist| plist.contains(&marker))
}

/// Legt in `dir` ein Mini-App-Bundle an, das beim Öffnen per Deep-Link die
/// Verbindung startet. Eine ältere Verknüpfung zum selben Profil wird
/// ersetzt, fremde Dateien gleichen Namens bleiben unangetastet.
fn write_shortcut(dir: &Path, name: &str, profile_id: &str, icon: Option<&Path>) -> Result<PathBuf, String> {
    write_shortcut_with_script(dir, name, profile_id, icon, &shortcut_script(profile_id))
}

fn write_shortcut_with_script(dir: &Path, name: &str, profile_id: &str, icon: Option<&Path>, script: &str) -> Result<PathBuf, String> {
    let base = shortcut_file_name(name);
    let target = (1..=99)
        .map(|n| dir.join(if n == 1 { format!("{base}.app") } else { format!("{base} {n}.app") }))
        .find(|candidate| !candidate.exists() || is_shortcut_for(candidate, profile_id))
        .ok_or_else(|| "err.shortcutNameTaken".to_string())?;
    // Erst vollständig daneben bauen, dann umbenennen: Ein halb geschriebenes
    // Bundle soll nie auf dem Schreibtisch liegen.
    let staging = dir.join(format!(".{base}.{}.tmp", std::process::id()));
    let _ = std::fs::remove_dir_all(&staging);
    let build = || -> std::io::Result<()> {
        let contents = staging.join("Contents");
        let macos = contents.join("MacOS");
        std::fs::create_dir_all(&macos)?;
        std::fs::write(contents.join("Info.plist"), shortcut_info_plist(name, profile_id, icon.is_some()))?;
        let executable = macos.join(SHORTCUT_EXECUTABLE);
        std::fs::write(&executable, script)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&executable, std::fs::Permissions::from_mode(0o755))?;
        }
        if let Some(icon) = icon {
            let resources = contents.join("Resources");
            std::fs::create_dir_all(&resources)?;
            std::fs::copy(icon, resources.join("icon.icns"))?;
        }
        if target.exists() {
            std::fs::remove_dir_all(&target)?;
        }
        std::fs::rename(&staging, &target)
    };
    if let Err(error) = build() {
        let _ = std::fs::remove_dir_all(&staging);
        return Err(error.to_string());
    }
    Ok(target)
}

/// Legt für ein Profil eine Verknüpfung auf dem Schreibtisch an und liefert
/// deren Dateinamen.
#[tauri::command(async)]
fn create_desktop_shortcut(id: String, store: tauri::State<'_, ProfileStore>) -> Result<String, String> {
    keychain_account(&id)?;
    #[cfg(target_os = "macos")]
    {
        let profile = {
            let _guard = lock_profiles(&store)?;
            read_profiles()?.into_iter().find(|profile| profile.id == id).ok_or_else(|| "err.shortcutProfileMissing".to_string())?
        };
        let desktop = dirs::desktop_dir().ok_or_else(|| "err.desktopMissing".to_string())?;
        let icon = std::env::current_exe()
            .ok()
            .and_then(|exe| bundle_path(&exe))
            .map(|bundle| bundle.join("Contents/Resources/icon.icns"))
            .filter(|icon| icon.is_file());
        let target = write_shortcut(&desktop, &profile.name, &profile.id, icon.as_deref())?;
        Ok(target.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default())
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = store;
        Err("err.shortcutUnsupported".into())
    }
}

#[tauri::command(async)]
fn create_desklet_shortcut() -> Result<String, String> {
    let desktop = dirs::desktop_dir().ok_or_else(|| "err.desktopMissing".to_string())?;
    let bundle = std::env::current_exe().ok().and_then(|exe| bundle_path(&exe));
    let icon = bundle.as_ref()
        .map(|bundle| bundle.join("Contents/Resources/icon.icns"))
        .filter(|icon| icon.is_file());
    let target = write_shortcut_with_script(
        &desktop, "VM Ping Desklet", "vm-ping-desklet-launcher", icon.as_deref(),
        desklet_shortcut_script(),
    )?;
    Ok(target.to_string_lossy().into_owned())
}

fn desklet_shortcut_script() -> &'static str {
    // Den registrierten Programmeintrag verwenden, keinen beim Erzeugen
    // zufällig laufenden Build-Pfad. Sonst startet ein Icon aus einer
    // Testfassung diese Kopie zusätzlich zur installierten App.
    "#!/bin/sh\nexec /usr/bin/open -b 'com.nojan.remotedesk' 'remotedesk://desklet'\n"
}

fn executable_at(path: impl AsRef<Path>) -> Option<PathBuf> {
    let path = path.as_ref();
    path.is_file().then(|| path.to_path_buf())
}

const BUNDLED_BACKEND_DIRECTORY: &str = "resources/freerdp/MacFreeRDP.app/Contents/MacOS";

/// Die mitgelieferten Clients. Der SDL-Client ist die erste Wahl: Nur er
/// beherrscht den Display-Control-Kanal und kann damit die Serverauflösung
/// beim Vergrößern des Fensters wirklich mitziehen. Sein Metal-Renderer
/// blockiert unter macOS in `[CAMetalLayer nextDrawable]`, deshalb startet
/// RemoteDeskRDP ihn ausschließlich mit dem OpenGL-Renderer. Der native
/// Cocoa-Client dient als Rückfall; er kann nur skalieren.
const BUNDLED_BACKENDS: [&str; 2] = ["sdl-freerdp", "MacFreeRDP"];

#[derive(Clone, Copy, Debug, PartialEq)]
enum Backend {
    /// Nativer Cocoa-Client ohne Display-Control-Kanal.
    Cocoa,
    Sdl,
    X11,
}

fn backend_kind(binary: &Path) -> Backend {
    match binary.file_name().and_then(|name| name.to_str()) {
        Some("MacFreeRDP") => Backend::Cocoa,
        Some("xfreerdp") => Backend::X11,
        _ => Backend::Sdl,
    }
}

fn bundled_backends(app: &tauri::AppHandle) -> Vec<PathBuf> {
    use tauri::Manager;
    let mut roots = Vec::new();
    if let Ok(path) = app
        .path()
        .resolve(BUNDLED_BACKEND_DIRECTORY, tauri::path::BaseDirectory::Resource)
    {
        roots.push(path);
    }
    // Während `tauri dev` liegen die Ressourcen noch im Projektverzeichnis.
    if let Ok(exe) = std::env::current_exe() {
        for ancestor in exe.ancestors() {
            roots.push(ancestor.join(BUNDLED_BACKEND_DIRECTORY));
            roots.push(ancestor.join("src-tauri").join(BUNDLED_BACKEND_DIRECTORY));
        }
    }
    BUNDLED_BACKENDS
        .iter()
        .flat_map(|name| roots.iter().map(move |root| root.join(name)))
        .collect()
}

fn homebrew_freerdp() -> Vec<PathBuf> {
    let mut candidates = vec![
        PathBuf::from("/opt/homebrew/bin/sdl-freerdp"),
        PathBuf::from("/usr/local/bin/sdl-freerdp"),
    ];
    // xfreerdp zeichnet ausschließlich über X11.
    if Path::new("/Applications/Utilities/XQuartz.app").is_dir() {
        candidates.push(PathBuf::from("/opt/homebrew/bin/xfreerdp"));
        candidates.push(PathBuf::from("/usr/local/bin/xfreerdp"));
    }
    candidates
}

fn rdp_executable(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    // Nur in Debug-Builds: Eine Umgebungsvariable soll in der ausgelieferten,
    // signierten App kein fremdes Programm mit den Zugangsdaten starten können.
    if cfg!(debug_assertions) {
        if let Some(value) = std::env::var_os(BACKEND_OVERRIDE) {
            let path = PathBuf::from(value);
            return executable_at(&path)
                .ok_or_else(|| err1("err.backendOverrideMissing", format!("{BACKEND_OVERRIDE}={}", path.display())));
        }
    }
    bundled_backends(app)
        .into_iter()
        .chain(homebrew_freerdp())
        .find_map(executable_at)
        .ok_or_else(|| "err.backendMissing".into())
}

/// Ein Monitor, wie ihn der SDL-Client mit `/list:monitor` meldet.
#[derive(Debug, Serialize, PartialEq)]
struct MonitorInfo {
    id: u32,
    name: String,
    width: i32,
    height: i32,
    x: i32,
    y: i32,
    primary: bool,
}

/// Liest Zeilen der Form `     * [1] [Name] 3440x1440\t+0+0`
/// (sdl_monitor.cpp). Der Stern markiert den Hauptmonitor.
fn parse_monitor_list(output: &str) -> Vec<MonitorInfo> {
    output
        .lines()
        .filter_map(|line| {
            let line = line.trim();
            let (primary, rest) = match line.strip_prefix('*') {
                Some(rest) => (true, rest.trim_start()),
                None => (false, line),
            };
            let rest = rest.strip_prefix('[')?;
            let (id, rest) = rest.split_once(']')?;
            let id = id.trim().parse().ok()?;
            let rest = rest.trim_start().strip_prefix('[')?;
            let (name, rest) = rest.rsplit_once(']')?;
            let (size, position) = rest.trim().split_once(char::is_whitespace)?;
            let (width, height) = size.split_once('x')?;
            let position = position.trim().strip_prefix('+')?;
            let split = position.char_indices().skip(1).find(|(_, c)| *c == '+' || *c == '-')?.0;
            let (x, y) = position.split_at(split);
            Some(MonitorInfo {
                id,
                name: name.to_string(),
                width: width.parse().ok()?,
                height: height.parse().ok()?,
                x: x.parse().ok()?,
                y: y.trim_start_matches('+').parse().ok()?,
                primary,
            })
        })
        .collect()
}

/// Ermittelt die Monitorkennungen für `/monitors:`. Der SDL-Client zählt
/// nicht ab 0, sondern verwendet die Kennungen von SDL.
#[tauri::command]
async fn list_monitors(app: tauri::AppHandle) -> Result<Vec<MonitorInfo>, String> {
    let binary = rdp_executable(&app)?;
    if backend_kind(&binary) == Backend::Cocoa {
        return Err("err.multimonBackend".into());
    }
    tauri::async_runtime::spawn_blocking(move || {
        let mut child = Command::new(&binary)
            .arg("/list:monitor")
            .env("SDL_RENDER_DRIVER", "opengl")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| err1("err.freerdpStart", e))?;
        let mut stdout = child.stdout.take().ok_or("err.monitorList")?;
        let reader = std::thread::spawn(move || {
            let mut output = String::new();
            let _ = stdout.read_to_string(&mut output);
            output
        });
        let deadline = std::time::Instant::now() + Duration::from_secs(10);
        loop {
            match child.try_wait() {
                Ok(Some(_)) => break,
                Ok(None) if std::time::Instant::now() < deadline => std::thread::sleep(Duration::from_millis(50)),
                _ => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err("err.monitorList".to_string());
                }
            }
        }
        let monitors = parse_monitor_list(&reader.join().unwrap_or_default());
        if monitors.is_empty() {
            Err("err.monitorList".into())
        } else {
            Ok(monitors)
        }
    })
    .await
    .map_err(|_| "err.monitorList".to_string())?
}

fn rdp_target(host: &str, port: u16) -> String {
    // FreeRDP erwartet IPv6-Adressen in eckigen Klammern. Ein einzelner
    // Doppelpunkt (`host:port`) wird in `validate_profile` abgewiesen.
    let host = host.trim();
    if host.matches(':').count() >= 2 && !host.starts_with('[') {
        format!("[{host}]:{port}")
    } else {
        format!("{host}:{port}")
    }
}

/// Anzeigeoptionen für FreeRDP. `/smart-sizing` und `+dynamic-resolution`
/// schließen sich gegenseitig aus, FreeRDP bricht sonst beim Parsen ab.
fn display_arguments(profile: &RemoteProfile, backend: Backend) -> Vec<String> {
    let mut arguments = Vec::new();
    // FreeRDP skips automatic GFX setup with /bpp. GNOME requires GFX and 32 bits.
    let gnome = profile.protocol == Protocol::Rdp && profile.rdp_target == cups::Target::Gnome;
    let append_depth = |args: &mut Vec<String>| {
        if profile.is_krdp() {
            // KRDP requires GFX and supports AVC420. Bare /gfx does not enable H.264.
            if profile.color_depth == ColorDepth::Bits32 {
                args.push("/bpp:32".into());
            }
            args.push("/gfx:AVC420".into());
        } else if gnome {
            if profile.color_depth == ColorDepth::Bits32 {
                args.extend(["/bpp:32".into(), "/gfx".into()]);
            }
        } else if let Some(bits) = profile.color_depth.bits() {
            args.push(format!("/bpp:{bits}"));
        }
    };
    // Mit `/multimon` legt der SDL-Client je Monitor ein randloses Fenster in
    // Monitorgröße an. Fenstergröße, Vollbild und `/smart-sizing` wertet er
    // dann nicht aus (sdl_context.cpp), deshalb entfallen sie hier.
    if profile.use_multimon() {
        arguments.push("/multimon".into());
        let monitors = profile.monitors.trim();
        if !monitors.is_empty() {
            arguments.push(format!("/monitors:{monitors}"));
        }
        append_depth(&mut arguments);
        if profile.resize_behavior == ResizeBehavior::Dynamic {
            arguments.push("+dynamic-resolution".into());
        }
        return arguments;
    }
    match profile.display_mode {
        DisplayMode::Fullscreen => arguments.push("+f".into()),
        DisplayMode::WorkArea => arguments.push("+workarea".into()),
        DisplayMode::Window => arguments.push(format!("/size:{}x{}", profile.width, profile.height)),
    }
    append_depth(&mut arguments);
    match profile.resize_behavior {
        // Der Cocoa-Client kennt den Display-Control-Kanal nicht. Ohne diesen
        // Rückfall bliebe das Fenster dort in fester Auflösung stehen.
        ResizeBehavior::Dynamic if backend == Backend::Cocoa => arguments.push("/smart-sizing".into()),
        ResizeBehavior::Dynamic => arguments.push("+dynamic-resolution".into()),
        ResizeBehavior::Scale => arguments.push("/smart-sizing".into()),
        ResizeBehavior::Fixed => {}
    }
    arguments
}

/// Der Titel des Sitzungsfensters.
///
/// Ohne `/t:` setzt der SDL-Client "FreeRDP: <Host>" (sdl_context.cpp, Z. 499).
/// Der Profilname sagt dem Nutzer mehr, und im Fensterwechsler stehen mehrere
/// Sitzungen dann unterscheidbar nebeneinander.
///
/// Die Argumente reisen zeilenweise über `/args-from:stdin`. Ein Zeilenumbruch
/// im Namen würde die Liste zerreissen, deshalb werden Steuerzeichen ersetzt.
fn window_title(profile: &RemoteProfile) -> String {
    let cleaned: String = profile
        .name
        .trim()
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    let cleaned = cleaned.trim().to_string();
    if cleaned.is_empty() { profile.host.trim().to_string() } else { cleaned }
}

fn rdp_arguments(profile: &RemoteProfile, backend: Backend) -> Result<Vec<String>, String> {
    validate_profile(profile)?;
    if !matches!(profile.protocol, Protocol::Rdp | Protocol::Vrde) {
        return Err("err.rdpProfileRequired".into());
    }
    // Der Cocoa-Client kennt weder eine Entra-Anmeldung (kein
    // `GetAccessToken`) noch mehrere Monitore.
    if backend == Backend::Cocoa && profile.entra_id {
        return Err("err.entraIdBackend".into());
    }
    if backend == Backend::Cocoa && profile.use_multimon() {
        return Err("err.multimonBackend".into());
    }
    let mut arguments = vec![format!("/v:{}", rdp_target(&profile.host, profile.rdp_tcp_port))];
    // Legt den Protokollumfang ausdrücklich fest, statt sich auf FreeRDPs
    // Vorgabe zu verlassen. Gemessen ist die Vorgabe bereits INFO -- dieselbe
    // Ausgabe mit und ohne Schalter. Der Schalter ändert also heute nichts;
    // er hält den Umfang nur fest, falls eine spätere FreeRDP-Fassung die
    // Vorgabe absenkt. Gebraucht werden genau zwei INFO-Zeilen:
    // "Network disconnect!" und "Attempting reconnect (n of 20)"
    // (client/common/client.c) -- ohne sie ist nach einem Abbruch nicht
    // erkennbar, ob überhaupt wiederverbunden wurde.
    arguments.push("/log-level:INFO".into());
    arguments.push(format!("/t:{}", window_title(profile)));
    // Seit FreeRDP 3.33 öffnet der SDL-Client während des Verbindungsaufbaus
    // ein eigenes Dialogfenster. RemoteDesk zeigt den Fortschritt selbst an;
    // ein zweites Fenster würde nur kurz aufblitzen und den Fokus stehlen.
    if backend == Backend::Sdl {
        arguments.push("-sdl-connection-dialog".into());
    }
    if !profile.username.trim().is_empty() {
        arguments.push(format!("/u:{}", profile.username.trim()));
    }
    // Bei Entra ID ist der Benutzer ein UPN (name@firma.de); eine Domäne
    // würde FreeRDP davorsetzen und die Anmeldung scheitern lassen.
    if !profile.domain.trim().is_empty() && !profile.entra_id {
        arguments.push(format!("/d:{}", profile.domain.trim()));
    }
    match profile.certificate_mode {
        // `Prompt` ist der gespeicherte Name der Vorgabe; da das Backend
        // ohne Terminal läuft, kann es nicht nachfragen und lehnt unbekannte
        // oder geänderte Zertifikate ab. Die Variante bleibt wegen
        // bestehender Profildateien so benannt.
        CertificateMode::Prompt => arguments.push("/cert:deny".into()),
        CertificateMode::Tofu => arguments.push("/cert:tofu".into()),
        CertificateMode::Ignore => arguments.push("/cert:ignore".into()),
    };
    arguments.extend(display_arguments(profile, backend));
    if profile.scale != 0 {
        arguments.push(format!("/scale:{}", profile.scale));
    }
    if profile.scale_desktop != 0 {
        arguments.push(format!("/scale-desktop:{}", profile.scale_desktop));
    }
    if profile.admin_session && !profile.rdp_target.linux() {
        arguments.push("+admin".into());
    }
    if profile.entra_id {
        arguments.push("/sec:aad".into());
    }
    arguments.extend(rdp_options::arguments(profile)?);
    if !profile.timezone.trim().is_empty() {
        arguments.push(format!("/timezone:{}", profile.timezone.trim()));
    }
    if profile.clipboard {
        arguments.push("+clipboard".into());
    }
    if profile.is_krdp() {
        arguments.push("/audio-mode:none".into());
    } else if profile.audio {
        arguments.push("/sound".into());
    }
    if profile.microphone && profile.rdp_target != cups::Target::Krdp {
        arguments.push("/microphone".into());
    }
    // Ohne Argument reicht FreeRDP alle über CUPS eingerichteten Drucker
    // weiter. Das Backend ist mit WITH_CUPS gebaut und gegen libcups
    // gelinkt; die Treiberzuordnung übernimmt die Gegenstelle.
    if profile.printer && !profile.rdp_target.linux() {
        arguments.push("/printer".into());
    }
    // winpr lädt PCSC zur Laufzeit aus /System/Library/Frameworks; ein
    // eigener Dienst wie pcscd unter Linux ist auf macOS nicht nötig.
    if profile.smartcard && !profile.rdp_target.linux() {
        arguments.push("/smartcard".into());
    }
    // Beschleunigt die Videowiedergabe *innerhalb* der Sitzung (MS-RDPEVOR).
    // Das ist keine Webcam-Weiterleitung -- die kann FreeRDP auf macOS nicht.
    if profile.video && !profile.rdp_target.linux() {
        arguments.push("/video".into());
    }
    if profile.protocol == Protocol::Rdp && profile.folder_mode == FolderMode::Native && !matches!(profile.rdp_target, cups::Target::Gnome | cups::Target::Krdp) { arguments.extend(drive_arguments(profile)?); }
    arguments.extend(gateway_arguments(profile)?);
    // Ohne diesen Schalter gibt FreeRDP bei einem kurzen Aussetzer sofort auf.
    // Wirksam wird er nur, wenn der Server beim Anmelden ein
    // Auto-Reconnect-Cookie geliefert hat (MS-RDPBCGR 2.2.4); andernfalls
    // bleibt er folgenlos. `AutoReconnectMaxRetries` steht bereits auf 20,
    // ein eigenes Feld dafür wäre nur zusätzliche Bedienlast.
    if profile.auto_reconnect {
        arguments.push("+auto-reconnect".into());
    }
    if profile.udp_preferred {
        arguments.extend(["+multitransport".into(), "/network:auto".into()]);
    } else {
        arguments.push("-multitransport".into());
    }
    // Mit Entra ID läuft die Anmeldung über den Browser; ein gespeichertes
    // Kennwort darf nicht zusätzlich an FreeRDP gehen.
    if profile.entra_id {
        return Ok(arguments);
    }
    if let Some(password) = profile_password(&profile.id)? {
        ensure_single_line(&password)?;
        arguments.push(format!("/p:{password}"));
    }
    Ok(arguments)
}

/// FreeRDP zerlegt den Wert von `/gateway:` an Kommas und entfernt danach
/// Maskierungen (`unescape`, client/common/cmdline.c). Gemessen am gebauten
/// Binary:
///   * rohes Komma      -> "Command line parsing failed"
///   * `\,` maskiert    -> angenommen
///   * Anführungszeichen brechen die Zerlegung ab; `parse_gateway_options`
///     verwirft das Gateway dann **stillschweigend** (`if (count == 0)
///     return TRUE;`) und die Verbindung geht direkt zum Ziel.
///   * `\"` bzw. `\'` maskiert -> angenommen
///
/// Ein still umgangenes Gateway wäre der schlimmste Ausgang, deshalb wird jedes
/// Sonderzeichen maskiert statt nur abgewiesen.
fn escape_gateway_value(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len());
    for character in value.chars() {
        if matches!(character, '\\' | ',' | '"' | '\'') {
            escaped.push('\\');
        }
        escaped.push(character);
    }
    escaped
}

/// Baut `/gateway:`. Bleiben Benutzer, Domäne und Kennwort leer, setzt FreeRDP
/// `GatewayUseSameCredentials = TRUE` (siehe `parse_gateway_host_option`) und
/// meldet das Gateway mit den Anmeldedaten der Sitzung an. Sobald eines der
/// Felder gefüllt ist, schaltet `parse_gateway_cred_option` auf FALSE.
fn gateway_arguments(profile: &RemoteProfile) -> Result<Vec<String>, String> {
    if !profile.gateway_enabled {
        return Ok(Vec::new());
    }
    let host = profile.gateway_host.trim();
    if host.is_empty() {
        return Err("err.gatewayHostRequired".into());
    }
    if host.chars().any(char::is_whitespace) {
        return Err("err.gatewayHostSpace".into());
    }
    // Der Port steht in einem eigenen Feld; ein Doppelpunkt im Namen ergäbe
    // sonst zwei Portangaben. IPv6-Adressen sind damit ausgeschlossen -- lieber
    // deutlich abweisen als still die falsche Gegenstelle ansprechen.
    if host.contains(':') {
        return Err("err.gatewayHostColon".into());
    }
    if profile.gateway_port == 0 {
        return Err("err.gatewayPortRange".into());
    }
    let mut options = vec![format!("g:{}:{}", escape_gateway_value(host), profile.gateway_port)];
    let username = profile.gateway_username.trim();
    if !username.is_empty() {
        ensure_single_line(username)?;
        options.push(format!("u:{}", escape_gateway_value(username)));
    }
    let domain = profile.gateway_domain.trim();
    if !domain.is_empty() {
        ensure_single_line(domain)?;
        options.push(format!("d:{}", escape_gateway_value(domain)));
    }
    if let Some(password) = gateway_password(&profile.id)? {
        ensure_single_line(&password)?;
        options.push(format!("p:{}", escape_gateway_value(&password)));
    }
    Ok(vec![format!("/gateway:{}", options.join(","))])
}

/// FreeRDP trennt Freigabename und Pfad mit einem Komma und kennt keine
/// Maskierung. Ein Komma im Namen verschöbe daher den Pfad, ein Komma im Pfad
/// schnitte ihn ab -- beides muss vorher auffallen statt still eine falsche
/// oder gar keine Freigabe zu erzeugen.
fn drive_arguments(profile: &RemoteProfile) -> Result<Vec<String>, String> {
    let mut arguments = Vec::new();
    for folder in &profile.shared_folders {
        validate_shared_folder(folder)?;
        let name = folder.name.trim();
        let path = folder.path.trim();
        arguments.push(format!("/drive:{name},{path}"));
    }
    Ok(arguments)
}

/// Liest FreeRDPs Fehlerausgabe fortlaufend mit – in den Speicher **und**, wenn
/// ein Pfad angegeben ist, in eine Datei.
///
/// Das Mitlesen ist Pflicht, nicht Kür: Wer stderr auf `piped()` setzt und
/// stderr wegwirft, meldet dem Anwender fälschlich eine laufende Sitzung.
/// Das Protokoll muss dabei fortlaufend gelesen werden: läuft der Pipe-Puffer
/// voll, blockiert FreeRDP beim Schreiben und das Sitzungsfenster friert ein.
///
/// Die Datei kam hinzu, weil ein Abbruch **nach** dem Start bis dahin
/// unerklärbar war: `early_failure` prüft nur 600 ms, danach landeten alle
/// Meldungen in einem Ringpuffer, den nichts mehr auswertete. Zwei gemeldete
/// Abbrüche (nach 141 s und 44 s) liessen sich deshalb nicht aufklären.
fn drain_stderr(child: &mut std::process::Child, log_file: Option<PathBuf>) -> Arc<Mutex<Vec<String>>> {
    let log = Arc::new(Mutex::new(Vec::new()));
    let Some(stderr) = child.stderr.take() else {
        return log;
    };
    let sink = Arc::clone(&log);
    std::thread::spawn(move || {
        let mut file = log_file.and_then(|path| {
            path.parent().map(fs::create_dir_all);
            rotate_logs(&path);
            // Protokolle können Hostnamen, Benutzer und Fehlermeldungen
            // enthalten; andere Nutzer des Rechners gehen sie nichts an.
            let mut handle = {
                use std::os::unix::fs::OpenOptionsExt;
                fs::OpenOptions::new().write(true).create(true).truncate(true).mode(0o600).open(path).ok()?
            };
            // Ohne Startzeitpunkt lässt sich eine Zeile im Sitzungsprotokoll
            // nicht mit dem Systemprotokoll zusammenführen -- FreeRDPs WLog
            // stempelt keine Uhrzeit. Genau daran scheiterte die Auswertung
            // der ersten Abbruchmeldungen.
            let _ = writeln!(handle, "=== Sitzung gestartet: {} ===", local_timestamp());
            Some(handle)
        });
        for line in BufReader::new(stderr).lines().map_while(Result::ok) {
            if let Some(handle) = file.as_mut() {
                let _ = writeln!(handle, "{line}");
            }
            // Ein vergifteter Mutex darf das Leeren von stderr nicht beenden,
            // sonst blockiert FreeRDP an einem vollen Puffer.
            let mut entries = sink.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
            // Nur die jüngsten Meldungen behalten, damit der Speicher bei
            // langen Sitzungen nicht unbegrenzt wächst.
            if entries.len() == 200 {
                entries.remove(0);
            }
            entries.push(line);
        }
    });
    log
}

/// Wie viele abgeschlossene Sitzungen je Profil aufgehoben werden.
const LOG_GENERATIONS: usize = 5;

/// Schiebt `x.log` nach `x.log.1`, `x.log.1` nach `x.log.2` und so fort.
///
/// Vorher wurde beim Start schlicht überschrieben. Das kostete den Beleg für
/// fünf gemeldete Abbrüche: Der Anwender verbindet nach einem Abbruch sofort
/// neu -- und löschte damit genau das Protokoll, das den Grund enthielt.
/// Fehlschläge sind bewusst folgenlos; ein Protokoll ist kein Grund, eine
/// Verbindung zu verweigern.
fn rotate_logs(path: &std::path::Path) {
    if !path.exists() {
        return;
    }
    // Nicht `with_extension`: enthielte der Dateiname einen Punkt, ersetzte
    // das den falschen Teil. Angehängt wird stattdessen am ganzen Namen.
    let generation = |n: usize| {
        let mut name = path.as_os_str().to_os_string();
        name.push(format!(".{n}"));
        PathBuf::from(name)
    };
    let _ = fs::remove_file(generation(LOG_GENERATIONS));
    for n in (1..LOG_GENERATIONS).rev() {
        let _ = fs::rename(generation(n), generation(n + 1));
    }
    let _ = fs::rename(path, generation(1));
}

/// Ortszeit als lesbarer Zeitstempel.
///
/// Über `localtime_r`/`strftime` aus der libc statt über einen `/bin/date`-
/// Prozess oder eine Datumsbibliothek: Die Zeitzone stammt so vom System,
/// und es wird kein Kindprozess gestartet. Schlägt die Umwandlung fehl,
/// bleibt die Unix-Sekunde -- unschön, aber immer noch vergleichbar.
fn local_timestamp() -> String {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    let formatted = now.as_ref().ok().and_then(|d| {
        let seconds = libc::time_t::try_from(d.as_secs()).ok()?;
        // SAFETY: `tm` wird von `localtime_r` vollständig befüllt, der
        // Puffer ist mit Nullen vorbelegt und `strftime` schreibt höchstens
        // `buffer.len()` Bytes inklusive Abschluss.
        unsafe {
            let mut tm: libc::tm = std::mem::zeroed();
            if libc::localtime_r(&seconds, &mut tm).is_null() {
                return None;
            }
            let mut buffer = [0u8; 64];
            let format = c"%Y-%m-%d %H:%M:%S %z";
            let written = libc::strftime(buffer.as_mut_ptr().cast(), buffer.len(), format.as_ptr(), &tm);
            if written == 0 {
                return None;
            }
            Some(String::from_utf8_lossy(&buffer[..written]).into_owned())
        }
    });
    formatted.unwrap_or_else(|| {
        now.map(|d| format!("{} (Unix-Sekunde)", d.as_secs()))
            .unwrap_or_else(|_| "unbekannt".into())
    })
}

/// Die jüngste aussagekräftige Fehlermeldung aus FreeRDPs stderr.
///
/// Beim Schliessen des Fensters meldet der SDL-Client zuletzt eine leere
/// `[handleShow]:`-Zeile; die eigentliche Ursache steht davor. Deshalb wird die
/// letzte **nicht leere** Meldung gesucht.
fn last_error(log: &Arc<Mutex<Vec<String>>>) -> Option<String> {
    let entries = log.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    entries
        .iter()
        .rev()
        .filter(|line| line.contains("[ERROR]"))
        .map(|line| line.rsplit("] - ").next().unwrap_or(line).trim().to_string())
        // `[handleShow]:` ohne Text dahinter ist keine Ursache.
        .find(|line| !line.rsplit("]:").next().unwrap_or("").trim().is_empty())
}

fn failure_reason(log: &Arc<Mutex<Vec<String>>>, status: std::process::ExitStatus) -> String {
    match last_error(log) {
        Some(message) => err1("err.freerdpExited", message),
        None => err1("err.freerdpExitedUnexpectedly", status),
    }
}

/// Grund für ein fehlgeschlagenes Sitzungsende, das die Oberfläche erfahren
/// soll – oder `None`, wenn der Anwender die Sitzung selbst beendet hat.
///
/// Hintergrund: Ein Verbindungsaufbau scheitert oft erst nach ein bis zwei
/// Sekunden (TCP-Zeitüberschreitung, verweigerter Zugriff aufs lokale Netz),
/// also nach der Frühprüfung in `early_failure`. Ohne diese Nachricht blieb
/// die Oberfläche bei „Verbunden“ stehen, obwohl FreeRDP längst weg war –
/// gemessen, der Fehler stand nur im Sitzungsprotokoll.
fn late_failure(log: &Arc<Mutex<Vec<String>>>, status: &std::io::Result<std::process::ExitStatus>) -> Option<String> {
    match status {
        Ok(state) if state.success() => None,
        Ok(_) => {
            let detail = last_error(log)?;
            // `CONNECT_CANCELLED` meldet FreeRDP, wenn das Fenster geschlossen
            // wird – das ist kein Fehler.
            if detail.contains("CANCELLED") {
                return None;
            }
            Some(err1("err.freerdpExited", detail))
        }
        Err(e) => Some(err1("err.freerdpExitedUnexpectedly", e)),
    }
}

#[derive(Clone, Serialize)]
struct SessionFailed {
    id: String,
    message: String,
}

fn early_failure(child: &mut std::process::Child, log: &Arc<Mutex<Vec<String>>>) -> Option<String> {
    std::thread::sleep(Duration::from_millis(600));
    match child.try_wait() {
        Ok(Some(status)) if !status.success() => Some(failure_reason(log, status)),
        _ => None,
    }
}

/// Erzeugt ein schlankes Startbundle, dessen Ordnername der Profilname ist.
///
/// Grund: Das Dock beschriftet ein Symbol mit dem **Ordnernamen** des Bundles –
/// gemessen, nicht vermutet. `CFBundleName`, `CFBundleDisplayName` und
/// `CFBundleExecutable` blieben in drei Versuchen wirkungslos. Zusätzlich muss
/// die Bundle-Kennung je Profil verschieden sein: LaunchServices merkt sich den
/// Namen **je Kennung**, sonst gewinnt ein alter Eintrag den Ordnernamen.
///
/// Kopiert wird nichts: `MacOS`, `Resources` und `Frameworks` sind Verweise auf
/// das echte Bundle. Ein Startbundle kostet dadurch rund 4 KB statt 44 MB, und
/// die ausführbare Datei bleibt die signierte im Programmordner.
///
/// Schlägt irgendetwas fehl, gibt es `None` – dann startet die Sitzung wie
/// bisher direkt. Ein hübscher Name ist kein Grund, eine Verbindung zu verlieren.
#[cfg(target_os = "macos")]
fn session_launcher(profile: &RemoteProfile, binary: &Path) -> Option<PathBuf> {
    let contents = binary.parent()?.parent()?;
    // Nur für die mitgelieferten Bundles; ein Homebrew-Binary hat kein Contents.
    if contents.file_name()? != "Contents" {
        return None;
    }
    let name = window_title(profile);
    // Je Profil ein eigener Ordner, damit gleichnamige Profile sich nicht
    // überschreiben.
    let root = config_dir().ok()?.join("sessions").join(safe_component(&profile.id));
    let folder = format!("{}.app", safe_component(&name));
    fs::create_dir_all(&root).ok()?;
    // Nach einer Umbenennung bliebe sonst das Bundle mit dem alten Namen
    // liegen. Das gesuchte darf dabei nicht mitgelöscht werden: Eine zweite
    // Sitzung würde sonst der ersten das Bundle unter den Füssen wegziehen –
    // gemessen, der laufende Prozess verschwand.
    if let Ok(entries) = fs::read_dir(&root) {
        for entry in entries.flatten() {
            if entry.file_name() != folder.as_str() {
                let _ = fs::remove_dir_all(entry.path());
            }
        }
    }
    let app_contents = root.join(&folder).join("Contents");
    fs::create_dir_all(&app_contents).ok()?;
    for part in ["MacOS", "Resources", "Frameworks"] {
        let source = contents.join(part);
        let link = app_contents.join(part);
        if source.exists() && !link.exists() {
            std::os::unix::fs::symlink(&source, link).ok()?;
        }
    }
    let executable = binary.file_name()?.to_str()?;
    let plist = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleExecutable</key><string>{executable}</string>
  <key>CFBundleIdentifier</key><string>com.remotedesk.session.{id}</string>
  <key>CFBundleName</key><string>{name}</string>
  <key>CFBundleDisplayName</key><string>{name}</string>
  <key>CFBundleIconFile</key><string>RemoteDeskRDP</string>
  <key>CFBundleInfoDictionaryVersion</key><string>6.0</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>LSMinimumSystemVersion</key><string>26.0</string>
  <key>NSMainNibFile</key><string>MainMenu</string>
  <key>NSMicrophoneUsageDescription</key><string>RemoteDeskRDP leitet das Mikrofon in die RDP-Sitzung um, wenn das im Profil eingeschaltet ist.</string>
  <key>NSPrincipalClass</key><string>NSApplication</string>
</dict>
</plist>
"#,
        id = safe_identifier(&profile.id),
        name = xml_escape(&name),
        executable = xml_escape(executable),
    );
    fs::write(app_contents.join("Info.plist"), plist).ok()?;
    let started = app_contents.join("MacOS").join(binary.file_name()?);
    started.exists().then_some(started)
}

/// Macht aus beliebigem Text einen unbedenklichen Ordner- oder Dateinamen.
///
/// `/` trennt Pfade, ein führender Punkt versteckt den Ordner, `:` zeigt der
/// Finder als `/` an. Der Name kommt aus einem Profil und damit vom Nutzer.
/// Wird sowohl für die Startbundles als auch für die Sitzungsprotokolle
/// gebraucht, deshalb plattformunabhängig.
fn safe_component(raw: &str) -> String {
    let cleaned: String = raw
        .chars()
        .map(|c| if c == '/' || c == ':' || c.is_control() { '_' } else { c })
        .collect();
    let cleaned = cleaned.trim().trim_start_matches('.').trim().to_string();
    if cleaned.is_empty() { "Sitzung".into() } else { cleaned }
}

/// Bundle-Kennungen dürfen nur Buchstaben, Ziffern, Punkt und Bindestrich
/// enthalten. Die Profil-ID ist eine UUID, aber verlassen wollen wir uns nicht
/// darauf – sie stammt aus einer Datei, die auch von Hand entstehen kann.
#[cfg(target_os = "macos")]
fn safe_identifier(raw: &str) -> String {
    let cleaned: String = raw
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' { c } else { '-' })
        .collect();
    if cleaned.is_empty() { "unbenannt".into() } else { cleaned }
}

/// Der Profilname landet in einer XML-Datei; die XML-Sonderzeichen müssen
/// maskiert werden, sonst entsteht kaputtes Plist und das Startbundle taugt nichts.
fn xml_escape(raw: &str) -> String {
    raw.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

/// Baut die Verbindung auf. Vorgeschaltet ist die Prüfung auf eine bereits
/// laufende Sitzung desselben Profils – siehe `Sessions`.
fn connect_rdp(app: &tauri::AppHandle, profile: &RemoteProfile) -> Result<(), String> {
    use tauri::Manager;
    match app.state::<Sessions>().claim(&profile.id) {
        Ok(()) => {}
        // Die Sitzung startet gerade erst (Doppelklick); ein `open -b` fände
        // noch kein Bundle und würde eine zweite Instanz anlegen.
        Err(Some(0)) => return Ok(()),
        Err(_) => {
            // Kein Fehler, sondern der Normalfall bei einem zweiten Klick: Der
            // Anwender will zu *dieser* Sitzung. Also holen wir sie nach vorne,
            // statt eine zweite aufzubauen, die der Server sofort quittiert,
            // indem er die erste trennt.
            focus_running_session(&profile.id);
            return Ok(());
        }
    }
    let started = std::time::Instant::now();
    let outcome = spawn_session(app, profile, true, None);
    if let Err(message) = &outcome {
        // Anmeldung zurücknehmen, sonst bliebe das Profil dauerhaft gesperrt.
        app.state::<Sessions>().release(&profile.id);
        if is_transient_network_failure(message, started.elapsed()) {
            return retry_rdp(app, profile);
        }
    }
    outcome
}

/// Ob ein Verbindungsfehler einen stillen zweiten Versuch verdient.
///
/// Nach jedem Update hält macOS (nehelper) für die Freigabe „Lokales
/// Netzwerk“ noch die Kennung der alten Programmversion. Der erste Zugriff
/// auf eine lokale Adresse wird deshalb einmal mit EHOSTUNREACH abgewiesen;
/// FreeRDP meldet daraufhin nach ein bis zwei Sekunden CONNECT_FAILED.
/// Gleich danach hat macOS den Zwischenspeicher erneuert und der nächste
/// Versuch gelingt – gemessen im Protokoll von nehelper. Ein später
/// Abbruch (etwa eine echte Zeitüberschreitung) wird nicht wiederholt.
fn is_transient_network_failure(message: &str, elapsed: Duration) -> bool {
    elapsed < Duration::from_secs(5) && message.contains("ERRCONNECT_CONNECT_FAILED")
}

/// Zweiter und letzter Versuch nach `is_transient_network_failure`. Die
/// Probe wartet, bis macOS die Freigabe wieder erteilt.
fn retry_rdp(app: &tauri::AppHandle, profile: &RemoteProfile) -> Result<(), String> {
    use tauri::Manager;
    let _ = check_local_network(Some(profile.host.clone()));
    match app.state::<Sessions>().claim(&profile.id) {
        Ok(()) => {}
        // Der Anwender hat inzwischen selbst neu verbunden.
        Err(_) => return Ok(()),
    }
    let outcome = spawn_session(app, profile, false, None);
    if outcome.is_err() {
        app.state::<Sessions>().release(&profile.id);
    }
    outcome
}

/// Verbindungsziel für den lokalen RFB-Proxy. IPv6 braucht Klammern, damit
/// Adresse und Port nicht verwechselt werden. Der Host wird später direkt an
/// `TcpStream::connect` übergeben und wird nie als Prozessargument verwendet.
fn vnc_target(profile: &RemoteProfile) -> String {
    let host = profile.host.trim();
    let host = if host.contains(':') && !host.starts_with('[') {
        format!("[{host}]")
    } else {
        host.to_string()
    };
    format!("{host}:{}", profile.vnc_port)
}

/// Ein lokaler TCP-Port allein schützt nicht vor anderen Prozessen desselben
/// Benutzerkontos. Der Viewer erhält daher pro Sitzung einen nicht erratbaren
/// Einmal-Token; ungültige WebSocket-Anfragen werden abgewiesen, bis der
/// rechtmäßige Viewer innerhalb des kurzen Zeitfensters verbunden ist.
fn vnc_session_token() -> Result<String, String> {
    let mut bytes = [0u8; 32];
    fs::File::open("/dev/urandom")
        .and_then(|mut source| source.read_exact(&mut bytes))
        .map_err(|error| err1("err.vncProxyStart", error))?;
    Ok(bytes.iter().map(|byte| format!("{byte:02x}")).collect())
}

/// Vergleicht zwei Zeichenketten in einer Laufzeit, die nicht von der Position
/// des ersten Unterschieds abhängt -- der Token soll nicht stückweise erratbar sein.
fn constant_time_eq(left: &[u8], right: &[u8]) -> bool {
    left.len() == right.len() && left.iter().zip(right).fold(0u8, |acc, (a, b)| acc | (a ^ b)) == 0
}

/// Startet den eingebetteten, universellen noVNC-Viewer über einen nur lokal
/// erreichbaren RFB-zu-WebSocket-Proxy. Die RFB-Kodierung wird zwischen noVNC
/// und Server ausgehandelt; deshalb gibt es keinen TightVNC-Sonderweg und
/// keine fest erzwungene Kompression.
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct VncEndpoint { websocket_url: String }

#[tauri::command]
async fn start_vnc_session(app: tauri::AppHandle, profile: RemoteProfile) -> Result<VncEndpoint, String> {
    use tauri::Manager;
    if profile.protocol != Protocol::Vnc { return Err("err.vncProfileRequired".into()); }
    validate_profile(&profile)?;
    let profile = tauri::async_runtime::spawn_blocking(move || vbox::prepare(profile)).await.map_err(|_| "err.vm")??;
    let token = vnc_session_token()?;
    if app.state::<Sessions>().claim(&profile.id).is_err() { return Err("err.vncAlreadyRunning".into()); }
    let listener = match tokio::net::TcpListener::bind("127.0.0.1:0").await {
        Ok(listener) => listener,
        Err(error) => { app.state::<Sessions>().release(&profile.id); return Err(err1("err.vncProxyStart", error)); }
    };
    let port = match listener.local_addr() {
        Ok(address) => address.port(),
        Err(error) => {
            app.state::<Sessions>().release(&profile.id);
            return Err(err1("err.vncProxyStart", error));
        }
    };
    let target = vnc_target(&profile);
    let expected_path = format!("/?token={token}");
    let id = profile.id.clone(); let handle = app.clone();
    tauri::async_runtime::spawn(async move {
        let deadline = tokio::time::Instant::now() + Duration::from_secs(20);
        while tokio::time::Instant::now() < deadline {
            let remaining = deadline.saturating_duration_since(tokio::time::Instant::now());
            let Ok(Ok((socket, _))) = tokio::time::timeout(remaining, listener.accept()).await else { break; };
            let path = expected_path.clone();
            // Ein Client, der verbindet und nichts sendet, darf den Proxy nicht
            // über das Zeitfenster hinaus blockieren.
            // Der Fehlertyp ist von tungstenites Callback-Trait vorgegeben.
            #[allow(clippy::result_large_err)]
            let handshake = tokio_tungstenite::accept_hdr_async(socket, move |
                request: &tokio_tungstenite::tungstenite::handshake::server::Request,
                response: tokio_tungstenite::tungstenite::handshake::server::Response,
            | {
                let presented = request.uri().path_and_query().map(|value| value.as_str()).unwrap_or("");
                if constant_time_eq(presented.as_bytes(), path.as_bytes()) {
                    Ok(response)
                } else {
                    Err(tokio_tungstenite::tungstenite::http::Response::builder()
                        .status(403)
                        .body(Some("Invalid VNC session token".to_string()))
                        .expect("valid static HTTP response"))
                }
            });
            let Ok(Ok(websocket)) = tokio::time::timeout(remaining.min(Duration::from_secs(5)), handshake).await else { continue; };
            if let Ok(remote) = tokio::net::TcpStream::connect(&target).await {
                let shares = reverse_share::launch(&handle, &profile);
                let (mut sink, mut stream) = websocket.split();
                let (mut remote_read, mut remote_write) = remote.into_split();
                let web_to_rfb = async { while let Some(message) = stream.next().await { match message { Ok(tokio_tungstenite::tungstenite::Message::Binary(data)) => { if tokio::io::AsyncWriteExt::write_all(&mut remote_write, &data).await.is_err() { break; } }, Ok(tokio_tungstenite::tungstenite::Message::Close(_)) | Err(_) => break, _ => {} } } };
                let rfb_to_web = async { let mut buffer = [0u8; 64 * 1024]; loop { let read = match tokio::io::AsyncReadExt::read(&mut remote_read, &mut buffer).await { Ok(0) | Err(_) => break, Ok(read) => read }; if sink.send(tokio_tungstenite::tungstenite::Message::Binary(buffer[..read].to_vec().into())).await.is_err() { break; } } };
                tokio::select! { _ = web_to_rfb => {}, _ = rfb_to_web => {} }
                if let Some(guard) = shares {
                    // Stopping SSH workers joins threads and may block.
                    let _ = tauri::async_runtime::spawn_blocking(move || drop(guard)).await;
                }
                vbox::finish(&handle, profile.started.clone());
            }
            // Bewusst genau eine Verbindung je Token: Ein erneutes Verbinden
            // läuft im Viewer über `start_vnc_session` mit frischem Token und
            // Port, statt einen einmal benutzten Token weiter gelten zu lassen.
            break;
        }
        handle.state::<Sessions>().release(&id);
    });
    Ok(VncEndpoint { websocket_url: format!("ws://127.0.0.1:{port}/?token={token}") })
}

/// `retry`: Darf ein schnelles CONNECT_FAILED noch einen zweiten Versuch
/// auslösen (siehe `is_transient_network_failure`)?
fn spawn_session(app: &tauri::AppHandle, profile: &RemoteProfile, retry: bool, console: Option<Option<&RemoteProfile>>) -> Result<(), String> {
    use tauri::Manager;
    let started = std::time::Instant::now();
    let binary = rdp_executable(app)?;
    let backend = backend_kind(&binary);
    if backend == Backend::X11 {
        Command::new("/usr/bin/open")
            .args(["-a", "XQuartz"])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| err1("err.xquartz", e))?;
        std::thread::sleep(Duration::from_millis(500));
    }
    let arguments = rdp_arguments(profile, backend)?;
    // Startbundle mit dem Profilnamen, damit das Dock die Sitzung benennt.
    // Nur eine Verschönerung; misslingt sie, bleibt es beim echten Pfad.
    #[cfg(target_os = "macos")]
    let binary = session_launcher(profile, &binary).unwrap_or(binary);
    // FreeRDP liest die einzelnen Optionen aus stdin. Dadurch taucht ein
    // gegebenenfalls gespeichertes Kennwort nicht in der Prozessliste auf.
    //
    // Mit Entra ID braucht FreeRDP stdin aber später noch für die
    // Weiterleitungsadresse der Anmeldung. Die Argumente reisen dann über eine
    // eigene Pipe als Deskriptor 3, und stdout hängt an einem Pseudoterminal:
    // Nur so gibt `printf` die Zeile "Browse to:" sofort aus, statt sie im
    // Puffer einer Pipe festzuhalten.
    // Zwischen dem Anlegen der Entra-Deskriptoren (ohne CLOEXEC, macOS kennt
    // kein `pipe2`) und dem `fork` darf kein anderer Kindprozess entstehen,
    // der sie unbeabsichtigt erbt.
    let spawn_guard = SPAWN_LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    #[cfg(unix)]
    let entra = if profile.entra_id { Some(entra::Channels::open()?) } else { None };
    #[cfg(not(unix))]
    let entra: Option<()> = if profile.entra_id { return Err("err.entraIdBackend".into()) } else { None };
    let mut command = Command::new(binary);
    command
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
    #[cfg(unix)]
    match &entra {
        Some(channels) => {
            command.arg("/args-from:fd:3");
            channels.prepare(&mut command)?;
        }
        None => {
            command.arg("/args-from:stdin");
        }
    }
    #[cfg(not(unix))]
    command.arg("/args-from:stdin");
    match backend {
        // Finder vererbt DISPLAY nicht; XQuartz liefert den Wert über launchd
        // und wird bei Bedarf gestartet -- wie bei `ssh -X`.
        Backend::X11 => {
            let display = match std::env::var("DISPLAY") {
                Ok(value) if !value.trim().is_empty() => value,
                _ => xquartz_display()?,
            };
            command.env("DISPLAY", display);
        }
        // Der Metal-Renderer von SDL bleibt unter macOS in
        // `[CAMetalLayer nextDrawable]` hängen; das Fenster friert dann ein.
        Backend::Sdl => {
            command.env("SDL_RENDER_DRIVER", "opengl");
        }
        Backend::Cocoa => {}
    }
    let mut child = command.spawn().map_err(|e| err1("err.freerdpStart", e))?;
    drop(spawn_guard);
    // Sofort eintragen: Ein zweiter Klick in dieser Phase soll die laufende
    // Sitzung finden und nicht ins Leere greifen.
    app.state::<Sessions>().attach(&profile.id, child.id());
    // Hält sonst eine Kopie des Pseudoterminals offen; der Leser sähe dann
    // nach dem Ende von FreeRDP nie das Dateiende.
    drop(command);
    #[cfg(unix)]
    let mut entra = entra.map(|channels| channels.after_spawn());
    let written = {
        #[cfg(unix)]
        let target: Option<&mut dyn Write> = match entra.as_mut() {
            Some(started) => Some(&mut started.arguments),
            None => child.stdin.as_mut().map(|stdin| stdin as &mut dyn Write),
        };
        #[cfg(not(unix))]
        let target: Option<&mut dyn Write> = child.stdin.as_mut().map(|stdin| stdin as &mut dyn Write);
        match target {
            Some(sink) => arguments
                .iter()
                .try_for_each(|argument| writeln!(sink, "{argument}"))
                .map_err(|e| err1("err.freerdpInput", e)),
            None => Err("err.freerdpStdin".into()),
        }
    };
    if let Err(error) = written {
        // Ohne vollständige Argumente darf FreeRDP nicht als verwaister
        // Prozess weiterlaufen.
        let _ = child.kill();
        let _ = child.wait();
        return Err(error);
    }
    // FreeRDP wertet die Argumente erst nach dem Dateiende aus.
    #[cfg(unix)]
    let entra_label = match entra {
        Some(started) => Some(started.run(app, window_title(profile), child.stdin.take())),
        None => {
            drop(child.stdin.take());
            None
        }
    };
    #[cfg(not(unix))]
    {
        let _ = entra;
        drop(child.stdin.take());
    }
    // Muss vor der ersten Wartezeit laufen, sonst blockiert FreeRDP an einem
    // vollen stderr-Puffer und das Sitzungsfenster reagiert nicht mehr.
    let log = drain_stderr(&mut child, session_log_path(&profile.id));
    if let Some(message) = early_failure(&mut child, &log) {
        #[cfg(unix)]
        entra::close_window(app, entra_label.as_deref());
        return Err(message);
    }
    let id = profile.id.clone();
    if let Some(guest) = console {
        let result = vbox::wait_console(&mut child, guest);
        #[cfg(unix)]
        entra::close_window(app, entra_label.as_deref());
        return result;
    }
    #[cfg(target_os = "macos")]
    let resize = cosmic_resize::launch(profile, child.id());
    let shares = reverse_share::launch(app, profile);
    linux_audio::launch(app, profile);
    let playback = krdp_audio::launch(app, profile);
    let printing = reverse_share::launch_printer(app, profile);
    let vm = profile.started.clone();
    let retry_profile = retry.then(|| profile.clone());
    // Verhindert einen Zombie-Prozess, sobald die Sitzung beendet wird, und
    // gibt das Profil für einen neuen Verbindungsversuch wieder frei.
    let handle = app.clone();
    std::thread::spawn(move || {
        let status = child.wait();
        #[cfg(target_os = "macos")]
        drop(resize);
        drop(shares);
        drop(printing);
        drop(playback);
        // Warum die Sitzung endete, gehört ans Ende des Protokolls – sonst
        // steht dort nur abgeschnittener Verkehr und niemand weiss, ob
        // FreeRDP abstürzte, sich beendete oder getrennt wurde.
        //
        // Bewusst **vor** der Freigabe: sonst könnte ein sofortiger Neustart
        // die Datei bereits weggeschoben haben und der Grund landete am Ende
        // der frisch begonnenen Sitzung.
        if let Some(path) = session_log_path(&id) {
            if let Ok(mut file) = fs::OpenOptions::new().append(true).open(path) {
                let now = local_timestamp();
                let _ = match &status {
                    Ok(state) => writeln!(file, "--- Sitzung beendet {now}: {state} ---"),
                    Err(e) => writeln!(file, "--- Sitzung beendet {now}, Status unbekannt: {e} ---"),
                };
            }
        }
        #[cfg(unix)]
        entra::close_window(&handle, entra_label.as_deref());
        handle.state::<Sessions>().release(&id);
        // Erst nach der Freigabe, damit ein Klick auf „Verbinden“ aus der
        // Fehlermeldung heraus sofort wieder möglich ist.
        if let Some(message) = late_failure(&log, &status) {
            let message = match retry_profile {
                Some(profile) if is_transient_network_failure(&message, started.elapsed()) => {
                    match retry_rdp(&handle, &profile) {
                        Ok(()) => return,
                        Err(again) => again,
                    }
                }
                _ => message,
            };
            let _ = handle.emit("session-failed", SessionFailed { id, message });
        } else if status.is_ok_and(|s| s.success()) {
            vbox::finish(&handle, vm);
        }
    });
    Ok(())
}

/// Anmeldung über Microsoft Entra ID (`/sec:aad`).
///
/// Der SDL-Client ist ohne eigene WebView gebaut und nimmt deshalb den
/// Kommandozeilenweg (`client_cli_get_access_token`, client/common/client.c):
/// Er schreibt `Browse to: <Adresse>` nach stdout und liest danach eine Zeile
/// mit der Weiterleitungsadresse von stdin. RemoteDeskRDP öffnet die Adresse in
/// einem eigenen Fenster, fängt die Weiterleitung ab und reicht sie weiter.
#[cfg(unix)]
mod entra {
    use std::fs::File;
    use std::io::{self, BufRead, BufReader, Write};
    use std::os::fd::{AsRawFd, FromRawFd, OwnedFd, RawFd};
    use std::os::unix::process::CommandExt;
    use std::process::{ChildStdin, Command, Stdio};
    use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
    use std::sync::{Arc, Mutex};
    use tauri::Manager;

    static NEXT_SESSION: AtomicU64 = AtomicU64::new(1);

    fn close_on_exec(fd: RawFd) -> io::Result<()> {
        // SAFETY: fcntl auf einem gültigen, eigenen Deskriptor.
        if unsafe { libc::fcntl(fd, libc::F_SETFD, libc::FD_CLOEXEC) } < 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }

    fn failed(error: io::Error) -> String {
        super::err1("err.entraIdChannel", error)
    }

    pub(super) struct Channels {
        arguments_read: OwnedFd,
        arguments_write: OwnedFd,
        terminal: OwnedFd,
        terminal_child: OwnedFd,
    }

    pub(super) struct Started {
        pub(super) arguments: File,
        terminal: File,
    }

    impl Channels {
        pub(super) fn open() -> Result<Self, String> {
            let mut pipe = [0; 2];
            // SAFETY: `pipe` erhält ein Feld mit zwei Plätzen.
            if unsafe { libc::pipe(pipe.as_mut_ptr()) } != 0 {
                return Err(failed(io::Error::last_os_error()));
            }
            // SAFETY: Beide Deskriptoren wurden eben erzeugt und gehören uns.
            let (arguments_read, arguments_write) = unsafe { (OwnedFd::from_raw_fd(pipe[0]), OwnedFd::from_raw_fd(pipe[1])) };
            let (mut master, mut slave) = (0, 0);
            // SAFETY: Name, termios und Fenstergröße dürfen null sein.
            if unsafe { libc::openpty(&mut master, &mut slave, std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut()) } != 0 {
                return Err(failed(io::Error::last_os_error()));
            }
            // SAFETY: Von openpty erzeugt und nur hier übernommen.
            let (terminal, terminal_child) = unsafe { (OwnedFd::from_raw_fd(master), OwnedFd::from_raw_fd(slave)) };
            // Nichts davon darf in andere Kindprozesse durchsickern, etwa in
            // eine gleichzeitig startende SSH-Sitzung.
            for fd in [&arguments_read, &arguments_write, &terminal, &terminal_child] {
                close_on_exec(fd.as_raw_fd()).map_err(failed)?;
            }
            Ok(Self { arguments_read, arguments_write, terminal, terminal_child })
        }

        pub(super) fn prepare(&self, command: &mut Command) -> Result<(), String> {
            command.stdout(Stdio::from(self.terminal_child.try_clone().map_err(failed)?));
            let source = self.arguments_read.as_raw_fd();
            // Die Standardbibliothek richtet stdin/stdout/stderr (0-2) im Kind
            // per dup2 ein, **bevor** sie pre_exec aufruft. Deskriptor 3 ist
            // deshalb frei -- es sei denn, er ist bereits unser Leseende.
            // SAFETY: Im Kind laufen nur async-signal-sichere Aufrufe.
            unsafe {
                command.pre_exec(move || {
                    if source == 3 {
                        // dup2 auf sich selbst lässt FD_CLOEXEC stehen.
                        if libc::fcntl(3, libc::F_SETFD, 0) < 0 {
                            return Err(io::Error::last_os_error());
                        }
                    } else if libc::dup2(source, 3) < 0 {
                        return Err(io::Error::last_os_error());
                    }
                    Ok(())
                });
            }
            Ok(())
        }

        pub(super) fn after_spawn(self) -> Started {
            // Das Leseende gehört jetzt allein FreeRDP; ohne Schließen sähe es
            // nie ein Dateiende.
            drop(self.arguments_read);
            drop(self.terminal_child);
            Started { arguments: File::from(self.arguments_write), terminal: File::from(self.terminal) }
        }
    }

    impl Started {
        /// Schließt die Argumentliste und beobachtet stdout. Liefert das
        /// Präfix der Fensterkennungen dieser Sitzung.
        pub(super) fn run(self, app: &tauri::AppHandle, title: String, stdin: Option<ChildStdin>) -> String {
            drop(self.arguments);
            let tag = format!("entra-{}", NEXT_SESSION.fetch_add(1, Ordering::Relaxed));
            let stdin = Arc::new(Mutex::new(stdin));
            let seen = Arc::new(AtomicBool::new(false));
            let app = app.clone();
            let prefix = tag.clone();
            let terminal = self.terminal;
            {
                // Erscheint binnen fünf Minuten keine Anmeldeadresse, wartet
                // FreeRDP offenbar auf etwas anderes von stdin. Das Ende der
                // Eingabe lässt es dann sauber abbrechen statt ewig zu hängen.
                let (stdin, seen) = (Arc::clone(&stdin), Arc::clone(&seen));
                std::thread::spawn(move || {
                    std::thread::sleep(PROMPT_TIMEOUT);
                    if !seen.load(Ordering::SeqCst) {
                        close(&stdin);
                    }
                });
            }
            std::thread::spawn(move || {
                let mut count = 0;
                // Nach dem Ende von FreeRDP meldet das Pseudoterminal EIO; das
                // beendet die Schleife wie ein Dateiende.
                for line in BufReader::new(terminal).split(b'\n') {
                    let Ok(bytes) = line else { break };
                    let text = String::from_utf8_lossy(&bytes);
                    if let Some(url) = text.trim().strip_prefix("Browse to:") {
                        seen.store(true, Ordering::SeqCst);
                        count += 1;
                        open_window(&app, format!("{prefix}-{count}"), &title, url.trim(), Arc::clone(&stdin));
                    }
                }
                // FreeRDP ist fort oder spricht nicht mehr über stdout; die
                // Eingabe wird nicht mehr gebraucht.
                close(&stdin);
            });
            tag
        }
    }

    /// Längste Wartezeit auf die erste Anmeldeadresse.
    const PROMPT_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(300);

    fn close(stdin: &Mutex<Option<ChildStdin>>) {
        *stdin.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = None;
    }

    fn answer(stdin: &Mutex<Option<ChildStdin>>, line: &str) {
        let mut guard = stdin.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some(pipe) = guard.as_mut() {
            if writeln!(pipe, "{line}").and_then(|_| pipe.flush()).is_err() {
                *guard = None;
            }
        }
    }

    /// Das Ziel der Weiterleitung: `…/oauth2/nativeclient` bei der direkten
    /// Anmeldung am Host, `ms-appx-web://…` bei Azure Virtual Desktop.
    pub(super) fn is_redirect(url: &tauri::Url) -> bool {
        url.scheme() == "ms-appx-web" || (url.scheme() == "https" && url.path().ends_with("/oauth2/nativeclient"))
    }

    /// Nur Microsofts Anmeldedienste dürfen im eingebetteten Fenster erscheinen.
    pub(super) fn is_login_host(url: &tauri::Url) -> bool {
        const HOSTS: [&str; 3] = ["login.microsoftonline.com", "login.microsoft.com", "login.live.com"];
        let Some(host) = url.host_str() else { return false };
        let host = host.to_ascii_lowercase();
        HOSTS.iter().any(|allowed| host == *allowed || host.ends_with(&format!(".{allowed}")))
    }

    fn open_window(app: &tauri::AppHandle, label: String, title: &str, url: &str, stdin: Arc<Mutex<Option<ChildStdin>>>) {
        let target = match url.parse::<tauri::Url>() {
            Ok(target) if target.scheme() == "https" && is_login_host(&target) => target,
            // Eine unerwartete Adresse wird nicht geöffnet; die leere Antwort
            // lässt FreeRDP die Anmeldung sauber abbrechen.
            _ => return answer(&stdin, ""),
        };
        let done = Arc::new(AtomicBool::new(false));
        let navigation = {
            let (app, label, stdin, done) = (app.clone(), label.clone(), Arc::clone(&stdin), Arc::clone(&done));
            move |next: &tauri::Url| {
                if !is_redirect(next) {
                    return true;
                }
                if !done.swap(true, Ordering::SeqCst) {
                    answer(&stdin, next.as_str());
                }
                let (app, label) = (app.clone(), label.clone());
                std::thread::spawn(move || {
                    if let Some(window) = app.get_webview_window(&label) {
                        let _ = window.close();
                    }
                });
                false
            }
        };
        let built = tauri::WebviewWindowBuilder::new(app, &label, tauri::WebviewUrl::External(target))
            .title(format!("Microsoft Entra ID – {title}"))
            .inner_size(520.0, 700.0)
            .focused(true)
            .on_navigation(navigation)
            .build();
        match built {
            Ok(window) => window.on_window_event(move |event| {
                // Schließt der Nutzer das Fenster, bricht FreeRDP die
                // Anmeldung ab, statt endlos auf eine Antwort zu warten.
                if matches!(event, tauri::WindowEvent::Destroyed) && !done.swap(true, Ordering::SeqCst) {
                    answer(&stdin, "");
                }
            }),
            Err(_) => answer(&stdin, ""),
        }
    }

    /// Schließt offene Anmeldefenster einer beendeten Sitzung.
    pub(super) fn close_window(app: &tauri::AppHandle, tag: Option<&str>) {
        let Some(tag) = tag else { return };
        let prefix = format!("{tag}-");
        for (label, window) in app.webview_windows() {
            if label.starts_with(&prefix) {
                let _ = window.close();
            }
        }
    }
}

/// Ablageort des Sitzungsprotokolls. `None`, wenn kein Ordner ermittelbar ist –
/// dann läuft die Sitzung ohne Protokoll weiter, statt gar nicht zu starten.
fn session_log_path(profile_id: &str) -> Option<PathBuf> {
    Some(
        config_dir()
            .ok()?
            .join("logs")
            .join(format!("{}.log", safe_component(profile_id))),
    )
}

/// Asynchron mit eigenem Blockier-Thread: Der Start wartet bewusst einige
/// hundert Millisekunden auf frühe FreeRDP-Fehler. Synchron liefe das auf dem
/// Hauptthread und liesse die Oberfläche währenddessen einfrieren.
#[tauri::command]
async fn connect_profile(app: tauri::AppHandle, profile: RemoteProfile) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || connect_profile_blocking(&app, profile))
        .await
        .map_err(|error| err1("err.freerdpStart", error))?
}

#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
enum RustDeskMode {
    #[default]
    Desktop,
    Files,
    Terminal,
    Camera,
    Tunnel,
}

fn rustdesk_arguments(profile: &RemoteProfile) -> Result<Vec<String>, String> {
    let mode = match profile.rustdesk_mode {
        RustDeskMode::Desktop => "--connect",
        RustDeskMode::Files => "--file-transfer",
        RustDeskMode::Terminal => "--terminal",
        RustDeskMode::Camera => "--view-camera",
        RustDeskMode::Tunnel => "--port-forward",
    };
    let mut args = vec![mode.to_owned(), rustdesk_id(&profile.host)?];
    if profile.rustdesk_relay {
        args.push("--relay".into());
    }
    if profile.rustdesk_approval {
        args.push("--request-approval".into());
    }
    Ok(args)
}

fn rustdesk_id(input: &str) -> Result<String, String> {
    let id = input.replace(' ', "");
    if id.is_empty() || id.len() > 20 || !id.bytes().all(|b| b.is_ascii_digit()) {
        return Err("err.rustdeskId".into());
    }
    Ok(id)
}

fn connect_profile_blocking(app: &tauri::AppHandle, profile: RemoteProfile) -> Result<(), String> {
    validate_profile(&profile)?;
    match profile.protocol {
        Protocol::Vrde => {
            let mut profile = profile;
            profile.udp_preferred = false;
            profile.entra_id = false;
            profile.gateway_enabled = false;
            profile.admin_session = false;
            profile.smartcard = false;
            profile.printer = false;
            profile.microphone = false;
            profile.video = false;
            connect_rdp(app, &vbox::prepare(profile)?)
        }
        Protocol::Rdp => connect_rdp(app, &vbox::prepare(profile)?),
        Protocol::Rustdesk => {
            let profile = vbox::unlock(app, profile)?;
            #[cfg(target_os = "macos")]
            if wayland::enabled(&profile) {
                let guest = wayland::target(&profile)?;
                // open -W returns the launcher's PID, not the RustDesk window owner.
                let mut child = wayland::client()?.args(rustdesk_arguments(&profile)?)
                    .spawn().map_err(|_| "err.rustdeskStart")?;
                let handle = app.clone();
                let events = handle.clone();
                let watch = wayland::launch(guest, profile.resize_output.clone(), child.id(), move || {
                    let _ = events.emit("resize-unavailable", ());
                });
                let shares = reverse_share::launch(app, &profile);
                std::thread::spawn(move || {
                    let result = child.wait();
                    drop(shares);
                    watch.stop();
                    if result.is_ok_and(|s| s.success()) { vbox::finish(&handle, profile.started); }
                    else { let _ = handle.emit("session-failed", SessionFailed { id: profile.id, message: "err.rustdeskStart".into() }); }
                });
                return Ok(());
            }
            let mut open = Command::new("/usr/bin/open");
            if profile.started.is_some() || (!profile.share_guest.is_empty() && !profile.ssh_folders.is_empty()) {
                let mut child = open.args(["-W", "-n", "-a", "RustDesk", "--args"])
                    .args(rustdesk_arguments(&profile)?).spawn().map_err(|_| "err.rustdeskStart")?;
                let handle = app.clone();
                let shares = reverse_share::launch(app, &profile);
                std::thread::spawn(move || {
                    let result = child.wait();
                    drop(shares);
                    if result.is_ok_and(|s| s.success()) { vbox::finish(&handle, profile.started); }
                    else { let _ = handle.emit("session-failed", SessionFailed { id: profile.id, message: "err.rustdeskStart".into() }); }
                });
                return Ok(());
            }
            let status = open.args(["-n", "-a", "RustDesk", "--args"])
                .args(rustdesk_arguments(&profile)?)
                .status()
                .map_err(|_| "err.rustdeskStart".to_string())?;
            if !status.success() {
                return Err("err.rustdeskStart".into());
            }
            Ok(())
        }
        Protocol::Vnc => Err("err.vncEmbeddedOnly".into()),
        Protocol::Ssh => Err("err.sshEmbeddedOnly".into()),
        Protocol::Sftp => Err("err.sftpEmbeddedOnly".into()),
        Protocol::Mosh => Err("err.moshEmbeddedOnly".into()),
        Protocol::S3 | Protocol::Swift => Err("err.objectEmbeddedOnly".into()),
    }
}

/// Liest die Profil-ID aus `remotedesk://connect?id=<uuid>`.
///
/// Bewusst eng gefasst: falsches Schema, falsche Aktion oder fehlende ID
/// ergeben `None`. Ein unbekannter Aufruf soll nichts tun statt zu raten.
fn profile_id_from_url(url: &tauri::Url) -> Option<String> {
    if url.scheme() != "remotedesk" {
        return None;
    }
    // Bei `remotedesk://connect?...` ist "connect" der Host, nicht der Pfad.
    let action = url.host_str().unwrap_or("");
    if action != "connect" {
        return None;
    }
    let id = url.query_pairs().find(|(key, _)| key == "id")?.1.into_owned();
    let id = id.trim().to_string();
    if id.is_empty() { None } else { Some(id) }
}

/// Laufende Sitzungen, je Profil-ID die Prozesskennung von FreeRDP.
///
/// Zweck: Eine **zweite** Sitzung zum selben Profil ist immer schädlich. Ein
/// RDP-Server lässt je Benutzer nur eine Sitzung zu und trennt die ältere –
/// ohne jede Meldung, das Fenster verschwindet einfach. Genau dieses
/// Fehlerbild wurde gemeldet ("Sitzungen brechen nach etwa einer Minute ab").
///
/// Im Systemprotokoll nachgewiesen: Sitzung 94739 endete 2 Sekunden nach dem
/// Start von 94748; 95072 nach 280 s, als 95744 dazukam; 95888 starb, nachdem
/// eine Messung eine zweite Sitzung öffnete. Um 23:42 lagen vier Starts in
/// 16 Sekunden – drei der Prozesse lebten nur eine Sekunde.
///
/// Ursache war fehlende Rückmeldung: Nach dem Klick in DualBeam passiert
/// sekundenlang sichtbar nichts, also klickt man erneut.
#[derive(Default)]
struct Sessions(Mutex<HashMap<String, u32>>);

struct SshSession {
    id: u64,
    /// Eigener Lock je Sitzung: Ein hängender Schreibvorgang (volle PTY)
    /// blockiert so nicht alle anderen Terminalfenster.
    writer: Arc<Mutex<Box<dyn Write + Send>>>,
    master: Box<dyn MasterPty + Send>,
    killer: Box<dyn ChildKiller + Send + Sync>,
    uses_x11: bool,
}

/// `None` markiert eine Sitzung, die gerade startet. So reservieren Prüfen und
/// Eintragen den Platz unter **einem** Lock; zwei schnelle Starts desselben
/// Profils können nicht beide durchrutschen.
struct SshSessions(Mutex<HashMap<String, Option<SshSession>>>);

impl SshSessions {
    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<String, Option<SshSession>>> {
        self.0.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn take(&self, profile_id: &str) -> Option<SshSession> {
        let mut sessions = self.lock();
        // Ein Platzhalter (Start läuft) bleibt stehen; der Start räumt selbst auf.
        if matches!(sessions.get(profile_id), Some(Some(_))) {
            sessions.remove(profile_id).flatten()
        } else {
            None
        }
    }
}

/// Gibt einen reservierten Platz wieder frei, falls der Start scheitert.
struct SshReservation<'a> { sessions: &'a SshSessions, profile_id: String, armed: bool }

impl Drop for SshReservation<'_> {
    fn drop(&mut self) {
        if self.armed {
            let mut sessions = self.sessions.lock();
            if matches!(sessions.get(&self.profile_id), Some(None)) {
                sessions.remove(&self.profile_id);
            }
        }
    }
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct SshData { profile_id: String, data: Vec<u8> }

/// Wird nach dem Ende eines Terminal-Prozesses gesendet. Bei einer X11-App
/// kann das Terminalfenster damit geschlossen werden, sobald der per SSH
/// gestartete Prozess beendet ist; ein verbliebenes Dock-Fenster blockiert
/// dann keinen erneuten Verbindungsstart mehr.
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct SshEnded { profile_id: String, success: bool }

fn ssh_target(profile: &RemoteProfile) -> String {
    if profile.username.trim().is_empty() { profile.host.trim().to_string() }
    else { format!("{}@{}", profile.username.trim(), profile.host.trim()) }
}

/// Mosh wird nicht mitgeliefert: Die optionale lokale Installation bleibt
/// Eigentum des Nutzers und ihre GPL-Lizenz wird nicht in das App-Bundle
/// eingebunden. Homebrew installiert je nach Architektur an einem dieser Orte.
fn mosh_programs() -> Result<(PathBuf, PathBuf), String> {
    for executable in ["/opt/homebrew/bin/mosh", "/usr/local/bin/mosh", "/usr/bin/mosh"] {
        let mosh = PathBuf::from(executable);
        let client = mosh.with_file_name("mosh-client");
        if mosh.is_file() && client.is_file() {
            return Ok((mosh, client));
        }
    }
    Err("err.moshNotInstalled".into())
}

/// Startet den lokalen X-Server bei Bedarf und übernimmt dessen Display in
/// die Finder-gestartete App. Finder vererbt DISPLAY nicht, obwohl XQuartz es
/// in der Benutzer-Launchd-Umgebung bereitstellt; ohne diesen Schritt kann
/// `ssh -X` zwar verbinden, aber keine Linux-Fenster zurück zum Mac leiten.
#[cfg(target_os = "macos")]
fn xquartz_display() -> Result<String, String> {
    let application = ["/Applications/Utilities/XQuartz.app", "/Applications/XQuartz.app"]
        .into_iter()
        .map(PathBuf::from)
        .find(|path| path.is_dir())
        .ok_or_else(|| "err.xquartzNotInstalled".to_string())?;
    Command::new("/usr/bin/open")
        .arg("-g")
        .arg("-j")
        .arg(application)
        .spawn()
        .map_err(|error| err1("err.xquartzStart", error))?;

    // XQuartz startet nach einer frischen Installation nicht synchron. Wir
    // warten höchstens fünf Sekunden auf sein Launchd-Display statt SSH mit
    // einer leeren DISPLAY-Variable loszuschicken.
    for _ in 0..20 {
        if let Ok(output) = Command::new("/bin/launchctl").args(["getenv", "DISPLAY"]).output() {
            if output.status.success() {
                let display = String::from_utf8_lossy(&output.stdout).trim().to_string();
                if !display.is_empty() {
                    return Ok(display);
                }
            }
        }
        std::thread::sleep(Duration::from_millis(250));
    }
    Err("err.xquartzNotReady".into())
}

/// Beendet XQuartz über seine Bundle-ID. Der Aufruf läuft nur nach einer
/// ausdrücklich aktivierten Profiloption und wenn keine weitere lokale
/// X11-Sitzung dieser App mehr aktiv ist.
#[cfg(target_os = "macos")]
fn stop_xquartz() {
    let _ = Command::new("/usr/bin/osascript")
        .args(["-e", "tell application id \"org.xquartz.X11\" to quit"])
        .spawn();
}

#[cfg(not(target_os = "macos"))]
fn stop_xquartz() {}

#[cfg(not(target_os = "macos"))]
fn xquartz_display() -> Result<String, String> {
    Err("err.xquartzNotInstalled".into())
}

fn detached_ssh_command(profile: &RemoteProfile) -> bool {
    profile.protocol == Protocol::Ssh && !profile.x11_forwarding
        && profile.ssh_command_detached && !profile.ssh_command.trim().is_empty()
}

fn quote_posix_shell(value: &str) -> String {
    format!("'{}'", value.replace('\'', "'\"'\"'"))
}

/// Läuft ausschließlich auf dem Server. Ohne Remote-PTY, mit ignoriertem HUP
/// und eigenen Streams bleibt der gestartete Prozess vom SSH-Kanal unabhängig.
fn detached_remote_command(remote_command: &str) -> String {
    let script = format!(r#"umask 077
command -v nohup >/dev/null || exit 127
log="$HOME/.remotedeskrdp-command.log"
: >> "$log" || exit 1
nohup sh -c {} < /dev/null >> "$log" 2>&1 &
pid=$!
printf 'PID: %s\nLog: %s\n' "$pid" "$log"
"#, quote_posix_shell(remote_command));
    // Auch bei einer anderen Login-Shell wird das Startskript als POSIX-sh
    // ausgeführt; doppelte Anführungszeichen und Shell-Syntax bleiben erhalten.
    format!("sh -c {}", quote_posix_shell(&script))
}

/// Der Befehl wird als ein Argument nach dem Ziel an SSH übergeben.
/// Die entfernte Shell wertet ihn aus; lokal wird keine Shell gestartet.
fn ssh_command(profile: &RemoteProfile) -> CommandBuilder {
    let mut command = CommandBuilder::new("/usr/bin/ssh");
    let detached = detached_ssh_command(profile);
    command.arg(if detached { "-T" } else { "-tt" });
    command.arg(if profile.x11_forwarding { "-X" } else { "-x" });
    command.arg("-p");
    command.arg(profile.ssh_port.to_string());
    command.arg(ssh_target(profile));
    let remote_command = if profile.x11_forwarding { &profile.x11_command } else { &profile.ssh_command };
    if !remote_command.trim().is_empty() {
        command.arg(if detached {
            detached_remote_command(remote_command.trim())
        } else {
            remote_command.trim().to_string()
        });
    }
    command
}

/// Asynchron mit Blockier-Thread, weil das Warten auf XQuartz bis zu fünf
/// Sekunden dauern kann und sonst den Hauptthread anhielte.
#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum KeySetup { Unix, Windows }

#[tauri::command]
async fn start_ssh_session(app: tauri::AppHandle, window: tauri::WebviewWindow, profile: RemoteProfile, columns: u16, rows: u16, key_setup: Option<KeySetup>) -> Result<(), String> {
    let label = window.label().to_string();
    tauri::async_runtime::spawn_blocking(move || start_ssh_session_blocking(&app, label, profile, columns, rows, key_setup))
        .await
        .map_err(|error| err1("err.sshStart", error))?
}

fn start_ssh_session_blocking(app: &tauri::AppHandle, label: String, profile: RemoteProfile, columns: u16, rows: u16, key_setup: Option<KeySetup>) -> Result<(), String> {
    if !matches!(profile.protocol, Protocol::Ssh | Protocol::Sftp | Protocol::Mosh) { return Err("err.terminalProfileRequired".into()); }
    validate_profile(&profile)?;
    if key_setup.is_some() && (profile.protocol != Protocol::Ssh || label != "main") {
        return Err("err.terminalProfileRequired".into());
    }
    let ssh_sessions = app.state::<SshSessions>();
    {
        let mut sessions = ssh_sessions.lock();
        if sessions.contains_key(&profile.id) {
            return Err("err.sshAlreadyRunning".into());
        }
        sessions.insert(profile.id.clone(), None);
    }
    let mut reservation = SshReservation { sessions: &ssh_sessions, profile_id: profile.id.clone(), armed: true };
    let pty = native_pty_system();
    let pair = pty.openpty(PtySize { rows: rows.max(1), cols: columns.max(1), pixel_width: 0, pixel_height: 0 }).map_err(|e| err1("err.sshStart", e))?;
    let x11_display = if key_setup.is_none() && profile.protocol == Protocol::Ssh && profile.x11_forwarding {
        Some(xquartz_display()?)
    } else {
        None
    };
    let mut command = match profile.protocol {
        Protocol::Ssh if key_setup.is_some() => {
            let mut cmd = CommandBuilder::new("/bin/sh");
            cmd.arg("-c");
            cmd.arg(include_str!("setup-key.sh"));
            cmd.arg("setup-key");
            cmd.arg(ssh_target(&profile));
            cmd.arg(profile.ssh_port.to_string());
            cmd.arg(if matches!(key_setup, Some(KeySetup::Windows)) { "windows" } else { "unix" });
            cmd
        }
        Protocol::Ssh => ssh_command(&profile),
        Protocol::Sftp => {
            let mut command = CommandBuilder::new("/usr/bin/sftp");
            command.arg("-P"); command.arg(profile.ssh_port.to_string()); command.arg(ssh_target(&profile));
            command
        }
        Protocol::Mosh => {
            let (mosh, client) = mosh_programs()?;
            let mut command = CommandBuilder::new(mosh);
            // Der Port wird sicher als u16 gespeichert; damit entstehen keine
            // von Nutzereingaben kontrollierten Shell-Argumente. Der
            // mosh-Starthelfer ist ein Perl-Skript; aus einer Finder-App fehlt
            // /opt/homebrew/bin im PATH. Deshalb bekommt er mosh-client immer
            // absolut übergeben, statt auf dessen PATH-Suche zu vertrauen.
            command.arg(format!("--client={}", client.display()));
            command.arg(format!("--ssh=/usr/bin/ssh -p {}", profile.ssh_port)); command.arg(ssh_target(&profile));
            command
        }
        _ => unreachable!("Nicht-Terminal-Profil wurde vorher abgewiesen"),
    };
    command.env("TERM", profile.ssh_terminal.trim());
    // Aus Finder gestartete macOS-Apps erben häufig nur die POSIX-Standard-
    // Locale (C/US-ASCII). mosh-client lehnt diese explizit ab, weil sein
    // Protokoll UTF-8 voraussetzt. LC_ALL übersteuert zugleich eventuell
    // geerbte LC_CTYPE=C-Werte und macht den Start reproduzierbar.
    command.env("LANG", "en_US.UTF-8");
    command.env("LC_CTYPE", "en_US.UTF-8");
    command.env("LC_ALL", "en_US.UTF-8");
    if let Some(display) = x11_display {
        command.env("DISPLAY", display);
    }
    let mut child = pair.slave.spawn_command(command).map_err(|e| err1("err.sshStart", e))?;
    drop(pair.slave);
    let writer = pair.master.take_writer().map_err(|e| err1("err.sshStart", e))?;
    let mut reader = pair.master.try_clone_reader().map_err(|e| err1("err.sshStart", e))?;
    let session_id = SSH_SESSION_SEQUENCE.fetch_add(1, Ordering::Relaxed);
    let killer = child.clone_killer();
    let uses_x11 = key_setup.is_none() && profile.protocol == Protocol::Ssh && profile.x11_forwarding;
    let close_xquartz_on_exit = uses_x11 && profile.x11_close_xquartz;
    ssh_sessions.lock().insert(profile.id.clone(), Some(SshSession { id: session_id, writer: Arc::new(Mutex::new(writer)), master: pair.master, killer, uses_x11 }));
    reservation.armed = false;
    let id = profile.id.clone(); let output = app.clone(); let state = app.clone();
    std::thread::spawn(move || {
        let mut buffer = [0u8; 8192];
        while let Ok(count) = reader.read(&mut buffer) {
            if count == 0 { break; }
            // Nur an das eigene Terminalfenster; andere Fenster sollen die
            // Ausgabe (womöglich mit Kennwortabfragen) gar nicht erst sehen.
            let _ = output.emit_to(label.as_str(), "ssh-data", SshData { profile_id: id.clone(), data: buffer[..count].to_vec() });
        }
        let success = child.wait().is_ok_and(|status| status.success());
        let ssh_sessions = state.state::<SshSessions>();
        let mut sessions = ssh_sessions.lock();
        let session_ended = if sessions.get(&id).is_some_and(|session| session.as_ref().is_some_and(|session| session.id == session_id)) {
            sessions.remove(&id);
            true
        } else { false };
        let last_x11_session = session_ended && !sessions.values().flatten().any(|session| session.uses_x11);
        drop(sessions);
        // Eine alte Leseschleife darf eine inzwischen gestartete neue Sitzung
        // mit derselben Profil-ID niemals beenden.
        if !session_ended { return; }
        if close_xquartz_on_exit && last_x11_session { stop_xquartz(); }
        let _ = output.emit_to(label.as_str(), "ssh-ended", SshEnded { profile_id: id, success });
    });
    Ok(())
}

#[tauri::command]
fn write_ssh_session(app: tauri::AppHandle, profile_id: String, data: Vec<u8>) -> Result<(), String> {
    let writer = app
        .state::<SshSessions>()
        .lock()
        .get(&profile_id)
        .and_then(|session| session.as_ref())
        .map(|session| Arc::clone(&session.writer))
        .ok_or("err.sshNotRunning")?;
    // Geschrieben wird ausserhalb des globalen Locks.
    let mut writer = writer.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    writer.write_all(&data).map_err(|e| err1("err.sshWrite", e))?;
    writer.flush().map_err(|e| err1("err.sshWrite", e))
}

#[tauri::command]
fn resize_ssh_session(app: tauri::AppHandle, profile_id: String, columns: u16, rows: u16) -> Result<(), String> {
    let sessions = app.state::<SshSessions>();
    let sessions = sessions.lock();
    let session = sessions.get(&profile_id).and_then(|session| session.as_ref()).ok_or("err.sshNotRunning")?;
    session.master.resize(PtySize { rows: rows.max(1), cols: columns.max(1), pixel_width: 0, pixel_height: 0 }).map_err(|e| err1("err.sshResize", e))
}

#[tauri::command]
fn stop_ssh_session(app: tauri::AppHandle, profile_id: String) -> Result<(), String> {
    let mut session = app.state::<SshSessions>().take(&profile_id).ok_or("err.sshNotRunning")?;
    session.killer.kill().map_err(|e| err1("err.sshStop", e))
}

/// Schließt das aktuelle Terminalfenster nativ. So ist die Aktion nicht von
/// Webview-ACLs abhängig und beendet die zugehörige PTY auch dann, wenn die
/// Oberfläche gerade keine Solid-Cleanup-Routine mehr ausführen kann.
#[tauri::command]
fn close_terminal_session(app: tauri::AppHandle, window: tauri::WebviewWindow, profile_id: String) -> Result<(), String> {
    let session = app.state::<SshSessions>().take(&profile_id);
    if let Some(mut session) = session {
        let _ = session.killer.kill();
    }
    window.close().map_err(|error| err1("err.terminalClose", error))
}

/// Minimiert ausschließlich das aktuelle Terminalfenster. Anders als beim
/// Hauptfenster gibt es bewusst keinen Ausblend-Rückfall: Die X11-App soll
/// sichtbar bleiben und die Konsole lediglich als Dock-Symbol weiterlaufen.
#[tauri::command]
fn minimize_terminal_window(window: tauri::WebviewWindow) {
    #[cfg(target_os = "macos")]
    {
        let target = window.clone();
        let _ = window.run_on_main_thread(move || {
            use objc2::rc::Retained;
            use objc2_app_kit::NSWindow;
            let Ok(handle) = target.ns_window() else {
                return;
            };
            let Some(ns) = (unsafe { Retained::retain(handle.cast::<NSWindow>()) }) else {
                return;
            };
            ns.miniaturize(None);
        });
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = window.minimize();
    }
}

impl Sessions {
    /// Meldet eine Sitzung an. `None`, wenn für dieses Profil bereits eine
    /// läuft – dann enthält der Rückgabewert deren Prozesskennung.
    ///
    /// Prüfen und Eintragen geschehen unter **einem** Lock. Zwei gleichzeitig
    /// eintreffende Deep-Links würden sonst beide "frei" sehen.
    fn claim(&self, id: &str) -> Result<(), Option<u32>> {
        let mut running = self.0.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some(&pid) = running.get(id) {
            return Err(Some(pid));
        }
        // 0 heisst "startet gerade"; die echte Kennung folgt mit `attach`.
        running.insert(id.to_string(), 0);
        Ok(())
    }

    // Ein vergifteter Mutex (Panic in einem anderen Thread) darf die Liste
    // nicht unbrauchbar machen -- sonst bliebe ein Profil dauerhaft gesperrt.
    fn attach(&self, id: &str, pid: u32) {
        self.0.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).insert(id.to_string(), pid);
    }

    fn release(&self, id: &str) {
        self.0.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).remove(id);
    }
}

/// Holt das Fenster einer bereits laufenden Sitzung nach vorne.
///
/// Kein Fehlerfall: Der Anwender wollte zu dieser Sitzung, und genau dorthin
/// bringen wir ihn. Eine Meldung wäre hier nur im Weg.
#[cfg(target_os = "macos")]
fn focus_running_session(profile_id: &str) {
    // Das Startbundle je Profil trägt diese Kennung (siehe `session_launcher`).
    let bundle = format!("com.remotedesk.session.{}", safe_identifier(profile_id));
    let _ = Command::new("/usr/bin/open")
        .args(["-b", &bundle])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
}

#[cfg(not(target_os = "macos"))]
fn focus_running_session(_profile_id: &str) {}

/// Eine per Deep-Link angeforderte Verbindung, die das Fenster noch nicht
/// abgeholt hat. Nötig für den Kaltstart: die URL trifft ein, bevor die
/// Oberfläche steht, sonst ginge sie verloren.
#[derive(Default)]
struct PendingLink(Mutex<Option<String>>);

/// Holt eine wartende Verbindung ab und leert den Speicher, damit dieselbe
/// Anforderung nicht zweimal ausgeführt wird.
#[tauri::command]
fn take_pending_link(state: tauri::State<'_, PendingLink>) -> Option<String> {
    state.0.lock().ok().and_then(|mut slot| slot.take())
}

/// Nimmt das eigene Fenster vom Schirm.
///
/// Wird nur nach einer aus DualBeam angeforderten Sitzung gerufen. Dort ist das
/// Fenster reines Mittel zum Zweck: es holt die Kennung ab und startet FreeRDP,
/// danach steht es nur noch im Weg. Geschlossen wird es bewusst *nicht* - dann
/// endete das Programm, und mit ihm der Mitschnitt von FreeRDPs Fehlerausgabe.
///
/// Ein Fehlschlag bleibt folgenlos: das ist Bequemlichkeit, keine Voraussetzung
/// fuer die Sitzung. Eine Meldung dafuer waere nur laestig.
#[tauri::command]
fn minimize_window(window: tauri::Window) {
    // Im Menüleisten-Betrieb ist der Platz des Fensters das Symbol oben.
    if menubar::menu_bar_enabled(window.app_handle()) {
        menubar::hide_main_window(window.app_handle());
        return;
    }
    // Für einen Link verborgen geblieben: Minimieren würde es erst zeigen.
    if menubar::withheld() {
        return;
    }
    // Tauris `minimize()` meldet auf macOS Ok, klappt das Fenster aber nicht
    // zuverlaessig ein - gemessen blieb `is_minimized()` false, das Fenster
    // stand weiter auf dem Schirm. Auch AppKits `miniaturize` greift nur
    // manchmal (zwei Laeufe, zwei Ergebnisse), vermutlich weil das Fenster
    // gerade erst ueber LaunchServices aktiviert wurde. Deshalb der Rueckfall
    // aufs Ausblenden des ganzen Programms - das entspricht Cmd-H, wirkt immer
    // und braucht keine Bedienungshilfen-Rechte, weil sich das Programm selbst
    // ausblendet. Das Dock-Symbol bleibt, ein Klick holt das Fenster zurueck.
    #[cfg(target_os = "macos")]
    {
        let target = window.clone();
        let _ = window.run_on_main_thread(move || {
            use objc2::rc::Retained;
            use objc2_app_kit::{NSApplication, NSWindow};
            let Ok(handle) = target.ns_window() else { return };
            if handle.is_null() {
                return;
            }
            // Sicherheit: `ns_window()` liefert genau das NSWindow dieses
            // Fensters; wir leihen es uns nur fuer den einen Aufruf.
            let Some(ns) = (unsafe { Retained::retain(handle.cast::<NSWindow>()) }) else {
                return;
            };
            ns.miniaturize(None);
            if !ns.isMiniaturized() {
                if let Some(mtm) = objc2::MainThreadMarker::new() {
                    NSApplication::sharedApplication(mtm).hide(None);
                }
            }
        });
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = window.minimize();
    }
}

/// Holt die Profilverwaltung nach einem Dock-Klick zuverlässig zurück.
///
/// `minimize_window` fällt auf macOS bei einem zu frühen Miniaturisieren auf
/// `NSApplication::hide` zurück. Das blendet nicht nur das Hauptfenster,
/// sondern die gesamte App aus. Ein Dock-Klick löst in diesem Fall das
/// `Reopen`-Ereignis aus; wir müssen die App explizit einblenden und das
/// Fenster wiederherstellen, statt uns auf die Webview-Standardbehandlung zu
/// verlassen.
#[cfg(target_os = "macos")]
fn restore_main_window(app: &tauri::AppHandle) {
    use tauri::Manager;
    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    let target = window.clone();
    let _ = app.run_on_main_thread(move || {
        use objc2_app_kit::NSApplication;
        if let Some(mtm) = objc2::MainThreadMarker::new() {
            NSApplication::sharedApplication(mtm).unhideWithoutActivation();
        }
        let _ = target.unminimize();
        let _ = target.show();
        let _ = target.set_focus();
    });
}

/// Legt die angeforderte Verbindung ab und weckt das Fenster.
///
/// Die ID reist bewusst **nicht** im Ereignis mit. Sonst gäbe es zwei Quellen
/// für dieselbe Anforderung, und je nachdem, ob das Fenster gerade lauscht,
/// liefe sie doppelt oder gar nicht. So ist das Ereignis nur ein Weckruf; die
/// Oberfläche holt die ID stets über `take_pending_link` ab, das den Speicher
/// atomar leert.
fn remember_link(handle: &tauri::AppHandle, url: &tauri::Url) {
    use tauri::{Emitter, Manager};
    if desklet::is_desklet_url(url) {
        menubar::withhold_for_link(handle);
        desklet::request_open(handle.clone());
        return;
    }
    let Some(id) = profile_id_from_url(url) else { return };
    menubar::withhold_for_link(handle);
    // LaunchServices hat die Menüleisten-App für den Link eben zur Dock-App
    // gemacht; ohne sichtbares Fenster gehört sie zurück in die Menüleiste.
    menubar::refresh_dock(handle);
    if let Ok(mut slot) = handle.state::<PendingLink>().0.lock() {
        *slot = Some(id);
    }
    let _ = handle.emit("deep-link-connect", ());
    // Ein im Menüleisten-Betrieb verborgenes Fenster bleibt verborgen; die
    // Oberfläche holt es nur hervor, wenn sie nachfragen muss.
    if let Some(window) = handle.get_webview_window("main").filter(|window| window.is_visible().unwrap_or(false)) {
        let _ = window.set_focus();
    }
}

/// Menüeintrag "Nach Updates suchen …". Gemerkt, damit die Oberfläche ihn in
/// der gewählten Sprache beschriften kann – das Backend kennt die Sprache nicht.
#[derive(Default)]
struct UpdateMenuItem(Mutex<Option<tauri::menu::MenuItem<tauri::Wry>>>);

const CHECK_UPDATES_MENU_ID: &str = "check-updates";

#[tauri::command]
fn app_version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[tauri::command]
fn set_update_menu_label(app: tauri::AppHandle, label: String) {
    use tauri::Manager;
    let label = label.trim();
    // Eine unbrauchbare Beschriftung lässt die bisherige einfach stehen.
    if label.is_empty() || label.chars().count() > 80 {
        return;
    }
    let state = app.state::<UpdateMenuItem>();
    let item = state.0.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).clone();
    if let Some(item) = item {
        let _ = item.set_text(label);
    }
}

/// Laufende Sitzungen, die ein Neustart beenden würde: RDP-, VNC- und
/// Terminal-Sitzungen.
#[tauri::command]
fn active_session_count(app: tauri::AppHandle) -> usize {
    use tauri::Manager;
    let remote = app
        .state::<Sessions>()
        .0
        .lock()
        .map(|running| running.len())
        .unwrap_or(0);
    remote + app.state::<SshSessions>().lock().len()
}

/// Beendet alle Sitzungen: SSH-Terminals im Prozess und FreeRDP-Kinder.
/// FreeRDP läuft als eigener Prozess und überlebte sonst das Ende der App.
fn terminate_sessions(app: &tauri::AppHandle) {
    reverse_share::shutdown();
    use tauri::Manager;
    let ssh: Vec<SshSession> = app
        .state::<SshSessions>()
        .lock()
        .drain()
        .filter_map(|(_, session)| session)
        .collect();
    for mut session in ssh {
        let _ = session.killer.kill();
    }
    let pids: Vec<u32> = app
        .state::<Sessions>()
        .0
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .drain()
        .map(|(_, pid)| pid)
        .filter(|&pid| pid > 0)
        .collect();
    for pid in pids {
        #[cfg(unix)]
        // SAFETY: kill(2) hat keine Speichereffekte; die PID stammt aus
        // unserem eigenen Kindprozess.
        unsafe {
            libc::kill(pid as libc::pid_t, libc::SIGTERM);
        }
        #[cfg(not(unix))]
        let _ = pid;
    }
}

/// Beendet alle Sitzungen und startet die App neu, damit ein installiertes
/// Update greift. Aufgeräumt wird hier, weil der Fallback `restart()` kein
/// `RunEvent::Exit` auslöst.
#[tauri::command]
fn restart_application(app: tauri::AppHandle) {
    // Der FreeRDP-Prozess stammt aus dem gerade ersetzten Bundle; deshalb
    // wird auch er beendet.
    terminate_sessions(&app);
    // Das neue Bundle muss registriert sein, bevor der neue Prozess startet;
    // sonst stuft nehelper ihn noch mit der alten UUID ein.
    #[cfg(target_os = "macos")]
    register_installed_bundle();
    relaunch(&app);
}

/// Startet die App neu.
///
/// Auf macOS geschieht das über LaunchServices (`open -n`), nicht per
/// direktem Spawn wie bei `AppHandle::restart`: Ein direkt gestarteter
/// Kindprozess erbt den alten Prozess als „responsible process“, und
/// nehelper prüft die Freigabe „Lokales Netzwerk“ dann weiter gegen dessen
/// Mach-O-UUID – der frisch registrierte Build greift erst beim nächsten
/// Start aus dem Finder. Ein von launchd gestarteter Prozess ist dagegen
/// selbst verantwortlich.
fn relaunch(app: &tauri::AppHandle) {
    #[cfg(target_os = "macos")]
    {
        let bundle = std::env::current_exe().ok().and_then(|exe| bundle_path(&exe));
        if let Some(bundle) = bundle {
            let launched = Command::new("/usr/bin/open")
                .arg("-n")
                .arg(&bundle)
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()
                .is_ok_and(|status| status.success());
            if launched {
                app.exit(0);
                return;
            }
        }
    }
    app.restart();
}

/// Kleinste gültige mDNS-Anfrage (PTR auf `_services._dns-sd._udp.local`).
/// Sie geht an die Multicast-Gruppe 224.0.0.251 und zählt für macOS als
/// Zugriff auf das lokale Netzwerk.
fn mdns_probe_query() -> Vec<u8> {
    let mut query = vec![0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0];
    for label in ["_services", "_dns-sd", "_udp", "local"] {
        query.push(label.len() as u8);
        query.extend_from_slice(label.as_bytes());
    }
    query.extend_from_slice(&[0, 0, 12, 0, 1]);
    query
}

/// Liest das Standard-Gateway aus der Routing-Tabelle.
#[cfg(target_os = "macos")]
fn default_gateway() -> Option<std::net::IpAddr> {
    let output = Command::new("/sbin/route").args(["-n", "get", "default"]).output().ok()?;
    parse_default_gateway(&String::from_utf8_lossy(&output.stdout))
}

fn parse_default_gateway(route_output: &str) -> Option<std::net::IpAddr> {
    route_output
        .lines()
        .find_map(|line| line.trim().strip_prefix("gateway:"))
        .and_then(|gateway| gateway.trim().parse().ok())
}

/// Adresse, gegen die die Freigabe geprüft wird: der Zielrechner einer
/// gescheiterten Verbindung, sonst das Gateway. Ein Rechner im Internet
/// braucht keine Freigabe; die Probe fällt dort folgerichtig positiv aus.
#[cfg(target_os = "macos")]
fn probe_target(host: Option<&str>) -> Option<std::net::IpAddr> {
    use std::net::ToSocketAddrs;
    let host = host.map(str::trim).filter(|host| !host.is_empty());
    host.and_then(|host| (host, 9u16).to_socket_addrs().ok())
        .and_then(|mut addrs| addrs.next().map(|addr| addr.ip()))
        .or_else(default_gateway)
}

/// Ein einzelnes Datagramm an den Discard-Port genügt: Verweigert macOS den
/// Zugriff, scheitert schon `sendto` mit EHOSTUNREACH. Multicast an die
/// mDNS-Gruppe wird dagegen bei fehlender Freigabe stillschweigend verworfen
/// und dient nur noch als Rückfall ohne Gateway.
#[cfg(target_os = "macos")]
fn probe_local_network(target: Option<std::net::IpAddr>) -> std::io::Result<()> {
    use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddrV4, UdpSocket};
    match target {
        Some(ip @ IpAddr::V4(_)) => UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0))?.send_to(&[0], (ip, 9))?,
        Some(ip @ IpAddr::V6(_)) => UdpSocket::bind((Ipv6Addr::UNSPECIFIED, 0))?.send_to(&[0], (ip, 9))?,
        None => {
            let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0))?;
            socket.set_multicast_ttl_v4(1)?;
            socket.send_to(&mdns_probe_query(), SocketAddrV4::new(Ipv4Addr::new(224, 0, 0, 251), 5353))?
        }
    };
    Ok(())
}

/// Prüft die macOS-Freigabe „Lokales Netzwerk“. Ohne sie scheitert jeder
/// Zugriff auf lokale Adressen mit EHOSTUNREACH – FreeRDP meldet dann nur
/// ein nichtssagendes CONNECT_FAILED. Der Versuch stößt zugleich die
/// Freigabeabfrage an und lässt macOS nach einem Update seinen Zwischenspeicher
/// erneuern; deshalb wird einige Sekunden lang wiederholt. Andere Fehler
/// (etwa gar kein Netz) gelten nicht als fehlende Freigabe.
#[tauri::command(async)]
fn check_local_network(host: Option<String>) -> bool {
    #[cfg(target_os = "macos")]
    {
        let target = probe_target(host.as_deref());
        for attempt in 0..8 {
            match probe_local_network(target) {
                Ok(()) => return true,
                Err(e) if e.raw_os_error() == Some(libc::EHOSTUNREACH) => {
                    if attempt < 7 {
                        std::thread::sleep(Duration::from_millis(500));
                    }
                }
                Err(_) => return true,
            }
        }
        false
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = host;
        true
    }
}

/// Öffnet Systemeinstellungen ▸ Datenschutz & Sicherheit ▸ Lokales Netzwerk.
#[tauri::command(async)]
fn open_local_network_settings() -> Result<(), String> {
    #[cfg(target_os = "macos")]
    {
        let status = Command::new("open")
            .arg("x-apple.systempreferences:com.apple.preference.security?Privacy_LocalNetwork")
            .status()
            .map_err(|e| e.to_string())?;
        if !status.success() {
            return Err(format!("open: {status}"));
        }
    }
    Ok(())
}

#[cfg(target_os = "macos")]
const LSREGISTER: &str = "/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister";
#[cfg(target_os = "macos")]
const REGISTERED_VERSION_FILE: &str = "registered-version";

/// Liefert den Pfad des App-Bundles, in dem die laufende Binary liegt.
#[cfg(target_os = "macos")]
fn bundle_path(exe: &Path) -> Option<PathBuf> {
    exe.ancestors()
        .find(|p| p.extension().is_some_and(|ext| ext == "app"))
        .map(Path::to_path_buf)
}

/// Registriert das Bundle nach einem Update einmalig neu bei LaunchServices.
///
/// macOS bindet die Freigabe „Lokales Netzwerk“ an die Mach-O-UUID der
/// Binary. Nach einem In-Place-Update kennt nehelper noch die UUID des alten
/// Builds und lehnt den neuen still ab, bis LaunchServices eine
/// „App installiert“-Meldung schickt. `lsregister -f -R` löst genau diese aus.
///
/// Liefert `true`, wenn jetzt registriert wurde. Der laufende Prozess ist
/// dann bei nehelper bereits mit der alten Zuordnung bekannt; erst ein
/// Neustart übernimmt die neue.
#[cfg(target_os = "macos")]
fn refresh_launch_services_registration(version: &str) -> bool {
    let Ok(exe) = std::env::current_exe() else { return false };
    let Some(bundle) = bundle_path(&exe) else { return false };
    let Ok(dir) = config_dir() else { return false };
    let marker = dir.join(REGISTERED_VERSION_FILE);
    let fingerprint = registration_fingerprint(version, &bundle);
    if fs::read_to_string(&marker).is_ok_and(|previous| previous == fingerprint) {
        return false;
    }
    register_bundle(&bundle, &fingerprint)
}

#[cfg(target_os = "macos")]
fn registration_fingerprint(version: &str, bundle: &Path) -> String {
    format!("{version}\n{}\n", bundle.display())
}

/// Führt `lsregister -f -R` aus und merkt sich bei Erfolg den Fingerabdruck.
#[cfg(target_os = "macos")]
fn register_bundle(bundle: &Path, fingerprint: &str) -> bool {
    let ok = Command::new(LSREGISTER)
        .args(["-f", "-R"])
        .arg(bundle)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success());
    if ok {
        if let Ok(dir) = config_dir() {
            let _ = fs::create_dir_all(&dir);
            let _ = fs::write(dir.join(REGISTERED_VERSION_FILE), fingerprint);
        }
    }
    ok
}

/// Registriert das gerade per Update ersetzte Bundle, bevor es neu startet.
/// Die Version stammt aus der neuen Info.plist, nicht aus dem laufenden
/// (alten) Prozess.
#[cfg(target_os = "macos")]
fn register_installed_bundle() {
    let Ok(exe) = std::env::current_exe() else { return };
    let Some(bundle) = bundle_path(&exe) else { return };
    let version = Command::new("defaults")
        .arg("read")
        .arg(bundle.join("Contents/Info.plist"))
        .arg("CFBundleShortVersionString")
        .output()
        .ok()
        .filter(|out| out.status.success())
        .map(|out| String::from_utf8_lossy(&out.stdout).trim().to_string())
        .unwrap_or_default();
    register_bundle(&bundle, &registration_fingerprint(&version, &bundle));
}

/// Ergänzt das Standardmenü um "Nach Updates suchen …" direkt unter "Über".
#[cfg(target_os = "macos")]
fn install_update_menu(app: &tauri::App) -> tauri::Result<()> {
    use tauri::menu::{Menu, MenuItem};
    use tauri::{Emitter, Manager};
    let menu = Menu::default(app.handle())?;
    let item = MenuItem::with_id(app, CHECK_UPDATES_MENU_ID, "Check for Updates…", true, None::<&str>)?;
    if let Some(app_menu) = menu.items()?.first().and_then(|entry| entry.as_submenu().cloned()) {
        app_menu.insert(&item, 1)?;
    }
    app.set_menu(menu)?;
    *app.state::<UpdateMenuItem>().0.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(item);
    app.on_menu_event(|app, event| {
        if event.id() == CHECK_UPDATES_MENU_ID {
            menubar::show_main_window(app);
            let _ = app.emit_to("main", "remotedesk://check-updates", ());
        }
    });
    Ok(())
}

pub fn run() {
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_deep_link::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(PendingLink::default())
        .manage(Sessions::default())
        .manage(SshSessions(Mutex::new(HashMap::new())))
        .manage(ProfileStore::default())
        .manage(UpdateMenuItem::default())
        .manage(menubar::MenuBarState::default())
        .manage(menubar::TrayLabelState::default())
        .on_window_event(menubar::on_window_event)
        .setup(|app| {
            // Das Hauptfenster startet unsichtbar (tauri.conf.json). Gezeigt wird
            // es nicht beim Anmeldestart im Menüleisten-Betrieb und nicht, wenn
            // ein Verbindungslink die App gestartet hat.
            menubar::load(app.handle());
            menubar::login_item::refresh(app.handle());
            if menubar::start_hidden(app.handle()) {
                menubar::refresh_dock(app.handle());
            } else {
                menubar::show_at_launch(app.handle());
            }
            menubar::sync_tray(app.handle());
            if menubar::desklet_at_startup_enabled() {
                desklet::request_open(app.handle().clone());
            }
            app.on_menu_event(|app, event| menubar::on_menu_event(app, event.id().as_ref()));
            #[cfg(target_os = "macos")]
            {
                install_update_menu(app)?;
                let version = app.package_info().version.to_string();
                let handle = app.handle().clone();
                std::thread::spawn(move || {
                    // Erst der neu gestartete Prozess wird von nehelper mit
                    // der frisch registrierten UUID eingestuft.
                    if refresh_launch_services_registration(&version) {
                        relaunch(&handle);
                    }
                });
            }
            use tauri_plugin_deep_link::DeepLinkExt;
            let handle = app.handle().clone();
            app.deep_link().on_open_url(move |event| {
                for url in event.urls() {
                    remember_link(&handle, &url);
                }
            });
            // Anderer Weg zum selben Ziel, falls das Betriebssystem den Link
            // nicht als Ereignis nachreicht, sondern nur beim Start bereithält.
            // Auf macOS gemessen: liefert hier stets None, `on_open_url` feuert
            // auch beim Kaltstart zuverlässig. Für Windows und Linux, wo die URL
            // als Startargument ankommt, bleibt die Abfrage nötig.
            if let Ok(Some(urls)) = app.deep_link().get_current() {
                let handle = app.handle().clone();
                for url in urls {
                    remember_link(&handle, &url);
                }
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![cups::mac_printers,linux_audio::linux_audio_step,pc::pc_step,reverse_share::stop_rustdesk_shares,rustdesk_update::rustdesk_status, rustdesk_update::open_rustdesk_installer, create_desklet_shortcut, desklet::validate_vm_address, desklet::ping_vm, desklet::open_vm_desklet, list_profiles, save_profile, delete_profile, create_desktop_shortcut, save_password, load_password, forget_password, save_gateway_password, load_gateway_password, forget_gateway_password, connect_profile, start_vnc_session, start_ssh_session, write_ssh_session, resize_ssh_session, stop_ssh_session, close_terminal_session, minimize_terminal_window, take_pending_link, minimize_window, app_version, set_update_menu_label, menubar::get_app_settings, menubar::set_app_settings, menubar::set_tray_labels, menubar::reveal_main_window, active_session_count, restart_application, list_monitors, check_local_network, open_local_network_settings])
        .build(tauri::generate_context!())
        .expect("Fehler beim Start von RemoteDeskRDP");
    app.run(|app, event| {
            #[cfg(target_os = "macos")]
            if matches!(event, tauri::RunEvent::Reopen { .. }) {
                menubar::show_main_window(app);
            }
            // Beim Beenden der App sollen keine verwaisten FreeRDP-Fenster
            // und SSH-Prozesse zurückbleiben.
            if matches!(event, tauri::RunEvent::Exit) {
                terminate_sessions(app);
            }
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Die Netz-Probe muss eine formal gueltige mDNS-Anfrage sein, sonst
    /// verwerfen Router sie womoeglich, bevor macOS den Zugriff bewertet.
    #[test]
    fn mdns_probe_is_a_well_formed_ptr_query() {
        let q = mdns_probe_query();
        assert_eq!(&q[..12], &[0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0], "Header: eine Frage, keine Antworten");
        let mut i = 12;
        let mut labels = Vec::new();
        while q[i] != 0 {
            let len = q[i] as usize;
            labels.push(std::str::from_utf8(&q[i + 1..=i + len]).unwrap());
            i += 1 + len;
        }
        assert_eq!(labels, ["_services", "_dns-sd", "_udp", "local"]);
        assert_eq!(&q[i..], &[0, 0, 12, 0, 1], "Typ PTR, Klasse IN");
    }

    /// Die Freigabe-Probe zielt auf das Gateway; die Ausgabe von `route` ist
    /// zeilenweise mit eingerueckten Schluesseln aufgebaut.
    #[test]
    fn default_gateway_is_read_from_route_output() {
        let out = "   route to: default\ndestination: default\n       mask: default\n    gateway: 192.168.8.1\n  interface: en0\n";
        assert_eq!(parse_default_gateway(out), Some("192.168.8.1".parse().unwrap()));
        assert_eq!(parse_default_gateway("route: writing to routing socket: not in table\n"), None);
        assert_eq!(parse_default_gateway("    gateway: fe80::1%en0\n"), None, "Scope-IDs sind keine Adresse");
    }

    /// Registriert werden darf nur das App-Bundle der laufenden Binary;
    /// eine nackte Entwicklungs-Binary hat keines und bleibt unangetastet.
    #[cfg(target_os = "macos")]
    #[test]
    fn bundle_path_is_the_enclosing_app() {
        assert_eq!(
            bundle_path(Path::new("/Applications/RemoteDeskRDP.app/Contents/MacOS/remotedeskrdp")),
            Some(PathBuf::from("/Applications/RemoteDeskRDP.app"))
        );
        assert_eq!(bundle_path(Path::new("/tmp/target/debug/remotedeskrdp")), None, "nackte Binary ohne Bundle");
    }

    /// Deep-Links sind eine Aussenschnittstelle: Was hier durchrutscht, loest
    /// ungewollt eine Verbindung aus. Deshalb eng gepruefte Faelle.
    #[test]
    fn deep_link_urls_are_parsed_strictly() {
        let parse = |raw: &str| {
            tauri::Url::parse(raw).ok().as_ref().and_then(profile_id_from_url)
        };
        // Gueltig
        assert_eq!(parse("remotedesk://connect?id=abc-123"), Some("abc-123".into()));
        // Weitere Parameter stoeren nicht
        assert_eq!(parse("remotedesk://connect?x=1&id=abc"), Some("abc".into()));
        // Prozentkodierung wird aufgeloest
        assert_eq!(parse("remotedesk://connect?id=a%20b"), Some("a b".into()));
        // Fremdes Schema
        assert_eq!(parse("dualbeam://connect?id=abc"), None);
        // Unbekannte Aktion
        assert_eq!(parse("remotedesk://start?id=abc"), None);
        // Ohne Aktion
        assert_eq!(parse("remotedesk://?id=abc"), None);
        // Ohne oder mit leerer ID
        assert_eq!(parse("remotedesk://connect"), None);
        assert_eq!(parse("remotedesk://connect?id="), None);
        assert_eq!(parse("remotedesk://connect?id=%20%20"), None);
    }

    /// Die Verknüpfung muss genau den Link erzeugen, den der Parser wieder
    /// zur selben ID auflöst – auch bei Zeichen, die Shell oder URL stören.
    #[test]
    fn shortcut_link_round_trips_and_is_shell_safe() {
        for id in ["5f1c7a2e-0b7d-4c1e-9a3f-2d6b8e4f1a90", "a'b", "a&id=b", "ä ö"] {
            let url = connect_url(id);
            assert!(!url.contains('\''), "{url}");
            let parsed = tauri::Url::parse(&url).ok().as_ref().and_then(profile_id_from_url);
            assert_eq!(parsed.as_deref(), Some(id));
        }
        assert_eq!(
            shortcut_script("abc"),
            "#!/bin/sh\nexec /usr/bin/open 'remotedesk://connect?id=abc'\n"
        );
    }

    #[test]
    fn shortcut_file_names_are_safe() {
        assert_eq!(shortcut_file_name("Server/Prod: 1"), "Server-Prod- 1");
        assert_eq!(shortcut_file_name("  ..versteckt "), "versteckt");
        assert_eq!(shortcut_file_name("   "), "RemoteDesk");
        assert_eq!(shortcut_file_name("a\nb"), "a-b");
        assert_eq!(shortcut_file_name(&"x".repeat(200)).chars().count(), SHORTCUT_NAME_LIMIT);
    }

    #[test]
    fn desklet_shortcut_opens_the_desklet_link() {
        let dir = std::env::temp_dir().join(format!("remotedesk-desklet-shortcut-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let script = desklet_shortcut_script();
        assert_eq!(script, "#!/bin/sh\nexec /usr/bin/open -b 'com.nojan.remotedesk' 'remotedesk://desklet'\n");
        assert!(!script.contains("open -a"));
        assert!(!script.contains("target/debug"));
        let target = write_shortcut_with_script(&dir, "VM Ping Desklet", "vm-ping-desklet-launcher", None, script).unwrap();
        let executable = target.join("Contents/MacOS").join(SHORTCUT_EXECUTABLE);
        assert_eq!(std::fs::read_to_string(&executable).unwrap(), script);
        assert!(is_shortcut_for(&target, "vm-ping-desklet-launcher"));
        assert!(!is_shortcut_for(&target, "some-profile"));
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_ne!(std::fs::metadata(executable).unwrap().permissions().mode() & 0o111, 0);
        }
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn shortcut_plist_escapes_names() {
        let plist = shortcut_info_plist("A & <B>", "id/1", true);
        assert!(plist.contains("<string>A &amp; &lt;B&gt;</string>"));
        assert!(plist.contains("<string>com.nojan.remotedesk.shortcut.id-1</string>"));
        assert!(plist.contains("<key>CFBundleIconFile</key>"));
        assert!(!shortcut_info_plist("A", "id", false).contains("CFBundleIconFile"));
    }

    /// Eine alte Verknüpfung zum selben Profil wird ersetzt, eine fremde Datei
    /// gleichen Namens nie.
    #[test]
    fn shortcut_replaces_own_bundle_but_not_foreign_files() {
        let dir = std::env::temp_dir().join(format!("remotedesk-shortcut-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let first = write_shortcut(&dir, "Büro", "p1", None).unwrap();
        assert_eq!(first, dir.join("Büro.app"));
        let script = dir.join("Büro.app/Contents/MacOS").join(SHORTCUT_EXECUTABLE);
        assert!(std::fs::read_to_string(&script).unwrap().contains("id=p1"));
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(std::fs::metadata(&script).unwrap().permissions().mode() & 0o777, 0o755);
        }
        assert_eq!(write_shortcut(&dir, "Büro", "p1", None).unwrap(), first);
        assert_eq!(write_shortcut(&dir, "Büro", "p2", None).unwrap(), dir.join("Büro 2.app"));
        std::fs::write(dir.join("Notiz.app"), "fremd").unwrap();
        assert_eq!(write_shortcut(&dir, "Notiz", "p1", None).unwrap(), dir.join("Notiz 2.app"));
        assert_eq!(std::fs::read_to_string(dir.join("Notiz.app")).unwrap(), "fremd");
        let leftovers = std::fs::read_dir(&dir).unwrap().filter_map(Result::ok).filter(|e| e.file_name().to_string_lossy().ends_with(".tmp")).count();
        assert_eq!(leftovers, 0);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Fehler muessen als Code herausgehen, damit die Oberflaeche sie in der
    /// gewaehlten Sprache anzeigen kann. Ein deutscher Satz waere still
    /// unuebersetzbar -- diese Pruefung faellt vorher auf.
    #[test]
    fn errors_are_codes_not_prose() {
        let mut kaputt = profile();
        kaputt.name = String::new();
        let faelle: Vec<String> = vec![
            validate_profile(&kaputt).unwrap_err(),
            {
                let mut p = profile();
                p.host = String::new();
                validate_profile(&p).unwrap_err()
            },
            {
                let mut p = profile();
                p.width = 641;
                validate_profile(&p).unwrap_err()
            },
            {
                let mut p = profile();
                p.gateway_enabled = true;
                p.gateway_host = "gw:443".into();
                validate_profile(&p).unwrap_err()
            },
            {
                let mut p = profile();
                p.shared_folders = vec![SharedFolder { name: "a,b".into(), path: "/tmp".into() }];
                drive_arguments(&p).unwrap_err()
            },
            keychain_account("").unwrap_err(),
        ];
        for fall in faelle {
            let code = fall.split('\u{1f}').next().unwrap();
            assert!(
                code.starts_with("err.") && !code.contains(' '),
                "kein Fehlercode, sondern Klartext: {fall:?}"
            );
        }
    }

    /// Der Fenstertitel reist zeilenweise über stdin zu FreeRDP. Ein
    /// Zeilenumbruch im Profilnamen würde die Argumentliste zerreissen.
    #[test]
    fn window_title_falls_back_and_survives_control_characters() {
        let mut p = profile();
        p.name = "Linux".into();
        assert_eq!(window_title(&p), "Linux");
        // Leerer Name -> Host, damit der Titel nie leer bleibt
        p.name = "   ".into();
        assert_eq!(window_title(&p), "192.168.8.103");
        // Zeilenumbruch und Tabulator werden zu Leerzeichen
        p.name = " Büro\nWindows\t11 ".into();
        assert_eq!(window_title(&p), "Büro Windows 11");
        // und landet als genau ein Argument in der Liste
        p.name = "Linux\nboese".into();
        let args = rdp_arguments(&p, Backend::Sdl).unwrap();
        assert!(args.contains(&"/t:Linux boese".to_string()), "{args:?}");
        assert!(args.iter().all(|a| !a.contains('\n')));
    }

    /// Der Profilname wird zum Ordnernamen und landet in XML. Beides sind
    /// Aussenschnittstellen: der Name kommt aus einer Datei, die auch von Hand
    /// entstehen kann.
    #[cfg(target_os = "macos")]
    #[test]
    fn launcher_names_are_sanitised() {
        // Pfadtrenner und Doppelpunkt duerfen keinen Unterordner erzeugen
        assert_eq!(safe_component("Buero/Linux"), "Buero_Linux");
        assert_eq!(safe_component("A:B"), "A_B");
        // Ein fuehrender Punkt versteckt den Ordner
        assert_eq!(safe_component(".versteckt"), "versteckt");
        // Leerer Name faellt auf einen Ersatz zurueck
        assert_eq!(safe_component("   "), "Sitzung");
        // Kennungen duerfen nur Buchstaben, Ziffern, Punkt und Bindestrich
        assert_eq!(safe_identifier("2ae2238f-01e2-4918"), "2ae2238f-01e2-4918");
        assert_eq!(safe_identifier("a b/c"), "a-b-c");
        // XML: drei Zeichen wuerden das Plist zerreissen
        assert_eq!(xml_escape("Fritz & <Co>"), "Fritz &amp; &lt;Co&gt;");
        assert_eq!(xml_escape("\"O'Neil\""), "&quot;O&apos;Neil&quot;");
    }

    #[test]
    fn rustdesk_old_profiles_and_independent_launch_options() {
        let mut p = profile();
        p.protocol = Protocol::Rustdesk;
        p.host = "123 456 789".into();
        let mut old = serde_json::to_value(&p).unwrap();
        old.as_object_mut().unwrap().retain(|k, _| !k.starts_with("rustdesk"));
        let original: RemoteProfile = serde_json::from_value(old.clone()).unwrap();
        old["rustdeskMode"] = "--password".into();
        assert!(serde_json::from_value::<RemoteProfile>(old).is_err());
        for (mode, flag) in [
            (RustDeskMode::Desktop, "--connect"),
            (RustDeskMode::Files, "--file-transfer"),
            (RustDeskMode::Terminal, "--terminal"),
            (RustDeskMode::Camera, "--view-camera"),
            (RustDeskMode::Tunnel, "--port-forward"),
        ] {
            for bits in 0..16 {
                p.rustdesk_mode = mode;
                p.rustdesk_relay = bits & 1 != 0;
                p.rustdesk_approval = bits & 2 != 0;
                p.rustdesk_confirm = bits & 4 != 0;
                p.rustdesk_minimize = bits & 8 != 0;
                let data = serde_json::to_vec(&p).unwrap();
                let saved: RemoteProfile = serde_json::from_slice(&data).unwrap();
                assert_eq!(saved.rustdesk_confirm, p.rustdesk_confirm);
                assert_eq!(saved.rustdesk_minimize, p.rustdesk_minimize);
                let mut expected = vec![flag, "123456789"];
                if p.rustdesk_relay { expected.push("--relay"); }
                if p.rustdesk_approval { expected.push("--request-approval"); }
                assert_eq!(rustdesk_arguments(&saved).unwrap(), expected);
            }
        }
        assert_eq!(rustdesk_arguments(&original).unwrap(), ["--connect", "123456789"]);
    }

    #[test]
    fn rustdesk_profiles_accept_formatted_ids_but_no_launch_options() {
        let mut p = profile();
        p.protocol = Protocol::Rustdesk;
        p.host = "123 456 789".into();
        let saved: RemoteProfile = serde_json::from_str(&serde_json::to_string(&p).unwrap()).unwrap();
        assert_eq!(saved.protocol, Protocol::Rustdesk);
        validate_profile(&saved).unwrap();
        assert_eq!(rustdesk_id(&saved.host).unwrap(), "123456789");
        for bad in [" ", "--password", "12\n34", "123?key=x", "192.168.8.123"] {
            p.host = bad.into();
            assert!(validate_profile(&p).is_err());
        }
    }

    #[test]
    fn console_handoff() {
        let mut guest = profile();
        guest.host = "127.0.0.1".into();
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        guest.ssh_port = listener.local_addr().unwrap().port();
        let mut console = Command::new("sleep").arg("15").spawn().unwrap();
        assert!(vbox::wait_console(&mut console, Some(&guest)).is_ok());
        assert!(console.try_wait().unwrap().is_some());
        for (code, auto, expected) in [(0,false,true),(1,false,false),(0,true,false)] {
            let mut child = Command::new("sh").args(["-c",&format!("exit {code}")]).spawn().unwrap();
            child.wait().unwrap();
            assert_eq!(vbox::wait_console(&mut child, auto.then_some(&guest)).is_ok(), expected);
        }
    }

    pub(super) fn profile() -> RemoteProfile {
        RemoteProfile {
            id: "id".into(),
            name: "Test".into(),
            pc: pc::Settings::default(),
            protocol: Protocol::Rdp,
            vm_console: String::new(), vm_guest: String::new(), vm_ssh: String::new(), vm_name: String::new(), vm_wait: 30, vm_stop: false, started: None,
            rustdesk_mode: RustDeskMode::Desktop,
            rustdesk_relay: false,
            rustdesk_approval: false,
            rustdesk_confirm: false,
            rustdesk_minimize: false,
            host: "192.168.8.103".into(),
            username: String::new(),
            domain: String::new(),
            rdp_tcp_port: 3389,
            rdp_udp_port: 3389,
            vnc_port: DEFAULT_VNC_PORT,
            ssh_port: DEFAULT_SSH_PORT,
            ssh_terminal: DEFAULT_SSH_TERMINAL.into(),
            ssh_command: String::new(),
            ssh_command_detached: false,
            ssh_close_after_launch: false,
            x11_forwarding: false,
            x11_command: String::new(),
            x11_close_xquartz: false,
            object_endpoint: String::new(),
            object_region: String::new(),
            object_access_key: String::new(),
            object_container: String::new(),
            object_path_style: true,
            swift_project: String::new(),
            swift_user_domain: String::new(),
            swift_project_domain: String::new(),
            swift_identity_path: DEFAULT_SWIFT_IDENTITY_PATH.into(),
            swift_auth_version: SwiftAuthVersion::V3,
            udp_preferred: true,
            clipboard: true,
            audio: false,
            audio_ssh: String::new(),
            krdp_audio_ssh: String::new(),
            rdp_target: cups::Target::Other,
            cups_ssh: String::new(),
            mac_printer: String::new(),
            display_mode: DisplayMode::Window,
            width: DEFAULT_WIDTH,
            height: DEFAULT_HEIGHT,
            resize_behavior: ResizeBehavior::Dynamic,
            color_depth: ColorDepth::Auto,
            folder_mode: FolderMode::Native, shared_folders: Vec::new(), resize_guest: String::new(), resize_output: String::new(), share_guest: String::new(), share_write: false, ssh_folders: Vec::new(),
            printer: false,
            smartcard: false,
            video: false,
            auto_reconnect: true,
            gateway_enabled: false,
            gateway_host: String::new(),
            gateway_port: DEFAULT_GATEWAY_PORT,
            gateway_username: String::new(),
            gateway_domain: String::new(),
            microphone: false,
            scale: 0,
            scale_desktop: 0,
            admin_session: false,
            entra_id: false,
            multimon: false,
            monitors: String::new(),
            keyboard_layout: String::new(),
            keyboard_remap: String::new(),
            extra_rdp_args: String::new(),
            timezone: String::new(),
            remote_app_program: String::new(),
            remote_app_cmd: String::new(),
            remote_app_name: String::new(),
            certificate_mode: CertificateMode::Tofu,
            updated_at: "2026-07-30T00:00:00Z".into(),
        }
    }

    #[test]
    fn extra_rdp_options_become_arguments() {
        let mut profile = profile();
        profile.microphone = true;
        profile.scale = 140;
        profile.scale_desktop = 200;
        profile.admin_session = true;
        profile.keyboard_layout = "0x00000407".into();
        profile.timezone = "W. Europe Standard Time".into();
        let arguments = rdp_arguments(&profile, Backend::Sdl).expect("Argumente");
        for expected in ["/microphone", "/scale:140", "/scale-desktop:200", "+admin", "/kbd:layout:0x00000407", "/timezone:W. Europe Standard Time"] {
            assert!(arguments.contains(&expected.to_string()), "{expected} fehlt");
        }
    }

    #[test]
    fn extra_rdp_options_are_absent_by_default() {
        let arguments = rdp_arguments(&profile(), Backend::Sdl).expect("Argumente");
        assert!(!arguments.iter().any(|a| a == "/microphone" || a == "+admin" || a.starts_with("/scale") || a.starts_with("/kbd") || a.starts_with("/timezone") || a.starts_with("/app")));
    }

    #[test]
    fn entra_id_adds_aad_security_and_is_refused_by_cocoa() {
        let mut profile = profile();
        profile.entra_id = true;
        profile.username = "user@contoso.com".into();
        profile.domain = "CONTOSO".into();
        let arguments = rdp_arguments(&profile, Backend::Sdl).expect("Argumente");
        assert!(arguments.contains(&"/sec:aad".to_string()));
        // Das Kennwort kommt vom Browser-Login; `/d:` würde den UPN verfälschen.
        assert!(!arguments.iter().any(|a| a.starts_with("/p:") || a.starts_with("/d:")));
        assert_eq!(rdp_arguments(&profile, Backend::Cocoa).unwrap_err(), "err.entraIdBackend");
    }

    #[test]
    fn only_the_sdl_client_gets_its_connection_dialog_disabled() {
        let flag = "-sdl-connection-dialog".to_string();
        assert!(rdp_arguments(&profile(), Backend::Sdl).expect("Argumente").contains(&flag));
        // MacFreeRDP kennt den Schalter nicht und bräche mit einem Parserfehler ab.
        assert!(!rdp_arguments(&profile(), Backend::Cocoa).expect("Argumente").contains(&flag));
    }

    #[test]
    fn entra_id_requires_a_username() {
        let mut profile = profile();
        profile.entra_id = true;
        assert_eq!(validate_profile(&profile).unwrap_err(), "err.entraIdUsername");
        profile.username = "user@contoso.com".into();
        assert!(validate_profile(&profile).is_ok());
    }

    #[test]
    fn entra_login_hosts_are_restricted() {
        for url in ["https://login.microsoftonline.com/common/oauth2/v2.0/authorize", "https://login.live.com/x", "https://eu.login.microsoft.com/a"] {
            assert!(entra::is_login_host(&url.parse().unwrap()), "{url}");
        }
        for url in ["https://login.microsoftonline.com.evil.example/", "https://example.com/", "https://notlogin.live.com/"] {
            assert!(!entra::is_login_host(&url.parse().unwrap()), "{url}");
        }
    }

    #[test]
    fn only_quick_connect_failures_are_retried() {
        let connect = "err.freerdpExited\u{1f}[get_next_addrinfo]: ERRCONNECT_CONNECT_FAILED [0x00020006]";
        assert!(is_transient_network_failure(connect, Duration::from_millis(1500)));
        assert!(!is_transient_network_failure(connect, Duration::from_secs(20)));
        let auth = "err.freerdpExited\u{1f}ERRCONNECT_LOGON_FAILURE [0x00020014]";
        assert!(!is_transient_network_failure(auth, Duration::from_millis(1500)));
        let cancelled = "ERRCONNECT_CONNECT_CANCELLED [0x0002000B]";
        assert!(!is_transient_network_failure(cancelled, Duration::from_millis(500)));
    }

    #[test]
    fn late_failure_reports_errors_but_not_user_cancel() {
        use std::os::unix::process::ExitStatusExt;
        let log = |lines: &[&str]| Arc::new(Mutex::new(lines.iter().map(|l| l.to_string()).collect()));
        let failed = Ok(std::process::ExitStatus::from_raw(141 << 8));
        let connect = log(&[
            "[ERROR][com.freerdp.core] - [get_next_addrinfo]: ERRCONNECT_CONNECT_FAILED [0x00020006]",
            "[ERROR][com.freerdp.client.SDL] - [handleShow]: ",
        ]);
        assert_eq!(
            late_failure(&connect, &failed).as_deref(),
            Some("err.freerdpExited\u{1f}[get_next_addrinfo]: ERRCONNECT_CONNECT_FAILED [0x00020006]")
        );
        let cancelled = log(&[
            "[ERROR][com.freerdp.core] - [freerdp_abort_connect_context]: ERRCONNECT_CONNECT_CANCELLED [0x0002000B]",
            "[ERROR][com.freerdp.client.SDL] - [handleShow]: ",
        ]);
        assert_eq!(late_failure(&cancelled, &Ok(std::process::ExitStatus::from_raw(131 << 8))), None);
        assert_eq!(late_failure(&connect, &Ok(std::process::ExitStatus::from_raw(0))), None);
        assert_eq!(late_failure(&log(&[]), &failed), None);
    }

    #[test]
    fn multimon_rejects_scaling_and_ignores_monitors_without_multimon() {
        let mut profile = profile();
        profile.multimon = true;
        profile.resize_behavior = ResizeBehavior::Scale;
        assert_eq!(validate_profile(&profile).unwrap_err(), "err.multimonScale");
        profile.multimon = false;
        profile.resize_behavior = ResizeBehavior::Dynamic;
        profile.monitors = "1".into();
        assert!(validate_profile(&profile).is_ok());
        assert!(!display_arguments(&profile, Backend::Sdl).iter().any(|a| a.starts_with("/monitors")));
        // Mit Multimon darf die Fenstergröße beliebig sein.
        profile.multimon = true;
        profile.width = 1;
        assert!(validate_profile(&profile).is_ok());
    }

    #[test]
    fn a_port_inside_the_host_field_is_rejected() {
        let mut profile = profile();
        profile.host = "server:3390".into();
        assert_eq!(validate_profile(&profile).unwrap_err(), "err.hostColon");
        profile.host = "2001:db8::1".into();
        assert!(validate_profile(&profile).is_ok());
    }

    #[test]
    fn desktop_folder_modes_are_exclusive_and_legacy_profiles_keep_drives() {
        let mut json = serde_json::to_value(profile()).unwrap();
        json.as_object_mut().unwrap().remove("folderMode");
        let mut p: RemoteProfile = serde_json::from_value(json).unwrap();
        p.shared_folders.push(SharedFolder { name: "RDP".into(), path: "/tmp".into() });
        p.share_guest = "debian".into();
        p.ssh_folders.push(SharedFolder { name: "Mac".into(), path: "/tmp/data".into() });
        let drives = |p: &RemoteProfile| rdp_arguments(p, Backend::Sdl).unwrap().iter().any(|a| a.starts_with("/drive:"));
        assert!(drives(&p));
        assert!(!reverse_share::enabled(&p));
        for protocol in [Protocol::Rdp, Protocol::Vnc] {
            p.protocol = protocol;
            p.folder_mode = FolderMode::Off;
            assert!(!reverse_share::enabled(&p));
            if p.protocol == Protocol::Rdp { assert!(!drives(&p)); }
            p.folder_mode = FolderMode::Sshfs;
            assert!(reverse_share::enabled(&p));
            if p.protocol == Protocol::Rdp { assert!(!drives(&p)); }
            assert!(validate_profile(&p).is_ok());
            p.ssh_folders[0].name = "..".into();
            assert!(validate_profile(&p).is_err());
            p.ssh_folders[0].name = "Mac".into();
        }
    }

    #[test]
    fn sshfs_uses_separate_folders_and_validates_mount_names() {
        let mut p = profile();
        p.shared_folders.push(SharedFolder {name:"RDP".into(),path:"/tmp".into()});
        p.protocol = Protocol::Vrde;
        p.rdp_tcp_port = 5001;
        p.share_guest = "guest".into();
        let p_json = serde_json::to_value(&p).unwrap();
        assert_eq!(p_json["protocol"], "vrde");
        let mut p: RemoteProfile = serde_json::from_value(p_json).unwrap();
        p.ssh_folders.push(SharedFolder {name:"Mac".into(),path:"/tmp/share".into()});
        assert!(validate_profile(&p).is_ok());
        assert!(!rdp_arguments(&p,Backend::Sdl).unwrap().iter().any(|a|a.starts_with("/drive:")));
        for bad in ["..", ".", "a/b", " "] {
            p.ssh_folders[0].name=bad.into();
            assert!(validate_profile(&p).is_err());
        }
    }

    #[test]
    fn saved_custom_tcp_port_reaches_freerdp() {
        let mut p = profile();
        p.host = "192.0.2.1".into();
        p.rdp_tcp_port = 5001;
        p.rdp_udp_port = 3389;
        let saved: RemoteProfile = serde_json::from_slice(&serde_json::to_vec(&p).unwrap()).unwrap();
        assert_eq!(rdp_arguments(&saved, Backend::Sdl).unwrap()[0], "/v:192.0.2.1:5001");
    }

    #[test]
    fn rdp_targets_bracket_only_ipv6() {
        assert_eq!(rdp_target("server", 3389), "server:3389");
        assert_eq!(rdp_target("2001:db8::1", 3389), "[2001:db8::1]:3389");
        assert_eq!(rdp_target("[2001:db8::1]", 3389), "[2001:db8::1]:3389");
    }

    #[test]
    fn multimon_replaces_window_size_and_scaling() {
        let mut profile = profile();
        profile.multimon = true;
        profile.monitors = " 2,1 ".into();
        let arguments = rdp_arguments(&profile, Backend::Sdl).expect("Argumente");
        assert!(arguments.contains(&"/multimon".to_string()));
        assert!(arguments.contains(&"/monitors:2,1".to_string()));
        assert!(!arguments.iter().any(|a| a.starts_with("/size:") || a == "+f" || a == "/smart-sizing"));
        profile.monitors.clear();
        let arguments = rdp_arguments(&profile, Backend::Sdl).expect("Argumente");
        assert!(!arguments.iter().any(|a| a.starts_with("/monitors:")));
        assert_eq!(rdp_arguments(&profile, Backend::Cocoa).unwrap_err(), "err.multimonBackend");
    }

    #[test]
    fn entra_and_multimon_are_off_by_default() {
        let arguments = rdp_arguments(&profile(), Backend::Sdl).expect("Argumente");
        assert!(!arguments.iter().any(|a| a == "/sec:aad" || a == "/multimon"));
    }

    #[test]
    fn the_monitor_list_is_parsed() {
        let output = "listing 2 monitors:\n     * [1] [PMO G342-CWQK] 3440x1440\t+0+0\n       [3] [Built-in [Retina]] 1512x982\t+-1512+-200\n";
        let monitors = parse_monitor_list(output);
        assert_eq!(monitors.len(), 2);
        assert_eq!(monitors[0], MonitorInfo { id: 1, name: "PMO G342-CWQK".into(), width: 3440, height: 1440, x: 0, y: 0, primary: true });
        assert_eq!((monitors[1].id, monitors[1].name.as_str(), monitors[1].x, monitors[1].y, monitors[1].primary), (3, "Built-in [Retina]", -1512, -200, false));
        // Leere Ausgabe, Fremdzeilen und unvollständige Zeilen werden ignoriert
        assert!(parse_monitor_list("").is_empty());
        assert!(parse_monitor_list("listing 1 monitors:\n   [x] [Kaputt] 1x1\t+0+0\n   [2] [Ohne Geometrie]\n").is_empty());
    }

    #[test]
    fn entra_redirects_are_recognized() {
        let yes = ["https://login.microsoftonline.com/common/oauth2/nativeclient?code=abc", "ms-appx-web://Microsoft.AAD.BrokerPlugin/a17d?code=x"];
        let no = ["https://login.microsoftonline.com/common/oauth2/v2.0/authorize?redirect_uri=x", "http://evil/oauth2/nativeclient"];
        for url in yes {
            assert!(entra::is_redirect(&url.parse().unwrap()), "{url}");
        }
        for url in no {
            assert!(!entra::is_redirect(&url.parse().unwrap()), "{url}");
        }
    }

    type ProfileChange = fn(&mut RemoteProfile);

    #[test]
    fn invalid_extra_rdp_options_are_rejected() {
        let cases: [(ProfileChange, &str); 9] = [
            (|p| p.monitors = "1,".into(), "err.monitorsInvalid"),
            (|p| p.monitors = "0;1".into(), "err.monitorsInvalid"),
            (|p| p.monitors = "a".into(), "err.monitorsInvalid"),
            (|p| p.monitors = "1 2".into(), "err.monitorsInvalid"),
            (|p| p.scale = 120, "err.scaleInvalid"),
            (|p| p.scale_desktop = 50, "err.scaleDesktopInvalid"),
            (|p| p.keyboard_layout = "a,b".into(), "err.listValueInvalid"),
            (|p| p.timezone = "-x".into(), "err.timezoneInvalid"),
            (|p| p.timezone = "a\nb".into(), "err.argumentLineBreak"),
        ];
        for (change, error) in cases {
            let mut profile = profile();
            change(&mut profile);
            assert_eq!(validate_profile(&profile).unwrap_err(), error);
        }
    }

    #[test]
    fn a_shared_folder_becomes_a_drive_redirect() {
        let mut profile = profile();
        profile.shared_folders = vec![SharedFolder {
            name: "Austausch".into(),
            path: "/Users/nojan/Austausch".into(),
        }];
        let arguments = rdp_arguments(&profile, Backend::Sdl).expect("Argumente");
        assert!(arguments.contains(&"/drive:Austausch,/Users/nojan/Austausch".to_string()));
    }

    /// Ohne Schalter darf kein Druckerargument entstehen, mit Schalter genau
    /// eines -- FreeRDP reicht dann alle über CUPS bekannten Drucker weiter.
    #[test]
    fn the_printer_switch_controls_the_redirect() {
        let mut profile = profile();
        assert!(!rdp_arguments(&profile, Backend::Sdl)
            .expect("Argumente")
            .contains(&"/printer".to_string()));
        profile.printer = true;
        assert!(rdp_arguments(&profile, Backend::Sdl)
            .expect("Argumente")
            .contains(&"/printer".to_string()));
    }

    /// Jeder Geräteschalter darf nur sein eigenes Argument erzeugen; ein
    /// versehentlich immer gesetzter Kanal fiele sonst erst am Ziel auf.
    #[test]
    fn device_switches_stay_independent() {
        let mut profile = profile();
        let off = rdp_arguments(&profile, Backend::Sdl).expect("Argumente");
        for flag in ["/printer", "/smartcard", "/video"] {
            assert!(!off.contains(&flag.to_string()), "{flag} ohne Schalter gesetzt");
        }
        profile.smartcard = true;
        let only_smartcard = rdp_arguments(&profile, Backend::Sdl).expect("Argumente");
        assert!(only_smartcard.contains(&"/smartcard".to_string()));
        assert!(!only_smartcard.contains(&"/video".to_string()));
        assert!(!only_smartcard.contains(&"/printer".to_string()));
        profile.video = true;
        assert!(rdp_arguments(&profile, Backend::Sdl)
            .expect("Argumente")
            .contains(&"/video".to_string()));
    }

    /// Bildet FreeRDPs `unescape()` (client/common/cmdline.c) nach: ein
    /// Backslash maskiert das folgende Zeichen und fällt selbst weg.
    fn freerdp_unescape(value: &str) -> String {
        let mut out = String::new();
        let mut escaped = false;
        for character in value.chars() {
            if character == '\\' && !escaped {
                escaped = true;
                continue;
            }
            out.push(character);
            escaped = false;
        }
        out
    }

    /// Der entscheidende Nachweis: Was maskiert wird, muss FreeRDPs
    /// Gegenstück wieder unverändert herstellen -- sonst ginge ein falsches
    /// Kennwort über die Leitung, ohne dass jemand etwas merkt.
    #[test]
    fn escaping_survives_freerdps_own_unescape() {
        for original in [
            "geheim",
            "ge,heim",
            r"ge\heim",
            "ge\"heim",
            "ge'heim",
            r#"a,b\c"d'e"#,
            r"\\",
            ",,,",
        ] {
            let escaped = escape_gateway_value(original);
            assert_eq!(
                freerdp_unescape(&escaped),
                original,
                "Rundlauf verändert {original:?} (maskiert: {escaped:?})"
            );
        }
    }




    #[test]
    fn a_gateway_is_only_added_when_switched_on() {
        let mut profile = profile();
        profile.gateway_host = "gw.example.com".into();
        assert!(
            rdp_arguments(&profile, Backend::Sdl)
                .expect("Argumente")
                .iter()
                .all(|argument| !argument.starts_with("/gateway:")),
            "Gateway ohne Schalter gesetzt"
        );
        profile.gateway_enabled = true;
        let arguments = rdp_arguments(&profile, Backend::Sdl).expect("Argumente");
        assert!(arguments.contains(&"/gateway:g:gw.example.com:443".to_string()));
    }

    /// Ohne eigene Anmeldedaten meldet FreeRDP das Gateway mit denen der
    /// Sitzung an (`GatewayUseSameCredentials`). Es darf deshalb kein leeres
    /// `u:`/`d:` mitgehen -- das würde genau diesen Rückfall abschalten.
    #[test]
    fn empty_gateway_credentials_are_left_out() {
        let mut profile = profile();
        profile.gateway_enabled = true;
        profile.gateway_host = "gw.example.com".into();
        profile.gateway_username = "   ".into();
        profile.gateway_domain = String::new();
        let arguments = rdp_arguments(&profile, Backend::Sdl).expect("Argumente");
        let gateway = arguments
            .iter()
            .find(|argument| argument.starts_with("/gateway:"))
            .expect("Gateway-Argument");
        assert_eq!(gateway, "/gateway:g:gw.example.com:443");
    }

    #[test]
    fn gateway_credentials_and_port_are_passed_on() {
        let mut profile = profile();
        profile.gateway_enabled = true;
        profile.gateway_host = "gw.example.com".into();
        profile.gateway_port = 8443;
        profile.gateway_username = "max".into();
        profile.gateway_domain = "CONTOSO".into();
        let arguments = rdp_arguments(&profile, Backend::Sdl).expect("Argumente");
        assert!(arguments.contains(&"/gateway:g:gw.example.com:8443,u:max,d:CONTOSO".to_string()));
    }

    /// Ein Doppelpunkt im Hostfeld ergäbe zwei Portangaben, Leerzeichen
    /// zerrissen das Argument. Beides muss auffallen, nicht durchrutschen.
    #[test]
    fn a_malformed_gateway_host_is_refused() {
        let mut profile = profile();
        profile.gateway_enabled = true;
        for host in ["gw.example.com:443", "gw example.com", "   "] {
            profile.gateway_host = host.into();
            assert!(
                gateway_arguments(&profile).is_err() || validate_profile(&profile).is_err(),
                "Hostname {host:?} wurde angenommen"
            );
        }
    }

    #[test]
    fn profiles_without_gateway_fields_get_defaults() {
        let stored = r#"{
            "id": "alt", "name": "Alt", "host": "10.0.0.1", "username": "", "domain": "",
            "rdpTcpPort": 3389, "rdpUdpPort": 3389, "udpPreferred": true,
            "clipboard": true, "audio": false,
            "certificateMode": "tofu", "updatedAt": "2026-01-01T00:00:00Z"
        }"#;
        let profile: RemoteProfile = serde_json::from_str(stored).expect("Altprofil lesbar");
        assert!(!profile.gateway_enabled);
        assert_eq!(profile.gateway_port, DEFAULT_GATEWAY_PORT);
        assert!(gateway_arguments(&profile).expect("Argumente").is_empty());
    }

    #[test]
    fn several_folders_each_get_their_own_redirect() {
        let mut profile = profile();
        profile.shared_folders = vec![
            SharedFolder { name: "A".into(), path: "/tmp/a".into() },
            SharedFolder { name: "B".into(), path: "/tmp/b".into() },
        ];
        let arguments = drive_arguments(&profile).expect("Argumente");
        assert_eq!(arguments, vec!["/drive:A,/tmp/a", "/drive:B,/tmp/b"]);
    }

    /// Ein Komma verschöbe die Trennung zwischen Name und Pfad.
    #[test]
    fn a_comma_in_a_share_is_refused() {
        let mut profile = profile();
        profile.shared_folders = vec![SharedFolder {
            name: "Bilder, privat".into(),
            path: "/tmp/bilder".into(),
        }];
        assert!(drive_arguments(&profile).is_err());
    }

    #[test]
    fn an_incomplete_share_is_refused() {
        let mut profile = profile();
        profile.shared_folders = vec![SharedFolder { name: "  ".into(), path: "/tmp/a".into() }];
        assert!(drive_arguments(&profile).is_err());
    }

    #[test]
    fn line_breaks_cannot_create_extra_freerdp_arguments() {
        let mut profile = profile();
        profile.username = "alice\n/cert:ignore".into();
        assert_eq!(validate_profile(&profile), Err("err.argumentLineBreak".into()));

        profile.username.clear();
        profile.shared_folders = vec![SharedFolder {
            name: "Austausch\n/drive:unwanted,/tmp".into(),
            path: "/tmp/a".into(),
        }];
        assert_eq!(drive_arguments(&profile), Err("err.argumentLineBreak".into()));
    }

    #[test]
    fn profiles_without_shares_stay_without_drive_options() {
        let arguments = rdp_arguments(&profile(), Backend::Sdl).expect("Argumente");
        assert!(!arguments.iter().any(|a| a.starts_with("/drive")));
    }

    #[test]
    fn the_default_leaves_the_colour_depth_to_the_server() {
        let arguments = display_arguments(&profile(), Backend::Sdl);
        assert!(!arguments.iter().any(|a| a.starts_with("/bpp")));
    }

    #[test]
    fn gnome_enables_gfx_for_32_bits_and_negotiates_legacy_depths() {
        let mut p = profile();
        p.rdp_target = cups::Target::Gnome;
        for multimon in [false, true] {
            p.multimon = multimon;
            p.color_depth = ColorDepth::Auto;
            let automatic = display_arguments(&p, Backend::Sdl);
            assert!(!automatic.iter().any(|a| a.starts_with("/bpp") || a == "/gfx"));
            for depth in [ColorDepth::Bits8, ColorDepth::Bits15, ColorDepth::Bits16, ColorDepth::Bits24] {
                p.color_depth = depth;
                assert_eq!(display_arguments(&p, Backend::Sdl), automatic);
            }
            p.color_depth = ColorDepth::Bits32;
            let fixed = display_arguments(&p, Backend::Sdl);
            assert!(fixed.iter().any(|a| a == "/bpp:32"));
            assert!(fixed.iter().any(|a| a == "/gfx"));
        }
        p.protocol = Protocol::Vrde;
        assert!(display_arguments(&p, Backend::Sdl).contains(&"/bpp:32".to_string()));
    }

    #[test]
    fn krdp_offers_avc420_and_one_display_without_changing_saved_options() {
        let mut p = profile();
        p.rdp_target = cups::Target::Krdp;
        p.audio = true;
        p.microphone = true;
        p.clipboard = true;
        p.multimon = true;
        p.monitors = "0,1".into();
        for depth in [ColorDepth::Auto, ColorDepth::Bits32, ColorDepth::Bits24,
                      ColorDepth::Bits16, ColorDepth::Bits15, ColorDepth::Bits8] {
            p.color_depth = depth;
            let args = rdp_arguments(&p, Backend::Sdl).unwrap();
            assert_eq!(args.iter().filter(|v| v.starts_with("/gfx")).count(), 1);
            for opt in ["/gfx:AVC420", "+dynamic-resolution", "+clipboard", "/audio-mode:none"] {
                assert!(args.iter().any(|v| v == opt));
            }
            for opt in ["/multimon", "/monitors:", "/sound", "/microphone", "/drive:"] {
                assert!(!args.iter().any(|v| v.starts_with(opt)));
            }
            assert_eq!(args.iter().any(|v| v.starts_with("/bpp:")), depth == ColorDepth::Bits32);
        }
        p.resize_behavior = ResizeBehavior::Scale;
        assert!(rdp_arguments(&p, Backend::Sdl).unwrap().iter().any(|v| v == "/smart-sizing"));
        p.resize_behavior = ResizeBehavior::Dynamic;
        p.rdp_target = cups::Target::Windows;
        let args = rdp_arguments(&p, Backend::Sdl).unwrap();
        for opt in ["/multimon", "/monitors:0,1", "/sound", "/microphone", "/bpp:8"] {
            assert!(args.iter().any(|v| v == opt));
        }
    }

    #[test]
    fn a_chosen_colour_depth_is_passed_on() {
        let mut profile = profile();
        profile.color_depth = ColorDepth::Bits16;
        let arguments = display_arguments(&profile, Backend::Sdl);
        assert!(arguments.contains(&"/bpp:16".to_string()));
    }

    /// FreeRDP lehnt jeden anderen Wert mit einem Argumentfehler ab.
    #[test]
    fn every_colour_depth_is_one_freerdp_accepts() {
        for depth in [
            ColorDepth::Bits32,
            ColorDepth::Bits24,
            ColorDepth::Bits16,
            ColorDepth::Bits15,
            ColorDepth::Bits8,
        ] {
            assert!(matches!(depth.bits(), Some(32 | 24 | 16 | 15 | 8)));
        }
    }

    #[test]
    fn profiles_without_a_colour_depth_default_to_automatic() {
        let json = r#"{"id":"a","name":"n","protocol":"rdp","host":"h","username":"","domain":"",
            "rdpTcpPort":3389,"rdpUdpPort":3389,"vncPort":5900,"udpPreferred":true,
            "clipboard":true,"audio":false,"certificateMode":"tofu","updatedAt":"x"}"#;
        let profile: RemoteProfile = serde_json::from_str(json).expect("Profil lesbar");
        assert_eq!(profile.color_depth, ColorDepth::Auto);
    }

    #[test]
    fn window_mode_sets_the_requested_resolution() {
        let arguments = display_arguments(&profile(), Backend::Sdl);
        assert_eq!(arguments, vec!["/size:1600x1000", "+dynamic-resolution"]);
    }

    #[test]
    fn scaling_and_dynamic_resolution_are_never_combined() {
        let mut scaled = profile();
        scaled.resize_behavior = ResizeBehavior::Scale;
        let arguments = display_arguments(&scaled, Backend::Sdl);
        assert!(arguments.contains(&"/smart-sizing".to_string()));
        assert!(!arguments.iter().any(|item| item.contains("dynamic-resolution")));
    }

    #[test]
    fn fullscreen_replaces_the_fixed_size() {
        let mut fullscreen = profile();
        fullscreen.display_mode = DisplayMode::Fullscreen;
        let arguments = display_arguments(&fullscreen, Backend::Sdl);
        assert!(arguments.contains(&"+f".to_string()));
        assert!(!arguments.iter().any(|item| item.starts_with("/size:")));
    }

    #[test]
    fn work_area_uses_the_usable_screen() {
        let mut workarea = profile();
        workarea.display_mode = DisplayMode::WorkArea;
        assert!(display_arguments(&workarea, Backend::Sdl).contains(&"+workarea".to_string()));
    }

    #[test]
    fn odd_window_sizes_are_rejected() {
        let mut odd = profile();
        odd.width = 1601;
        assert!(validate_profile(&odd).is_err());
    }

    #[test]
    fn the_cocoa_client_scales_instead_of_resizing_the_session() {
        // Der native Client kennt keinen Display-Control-Kanal, deshalb muss
        // aus der dynamischen Auflösung eine Skalierung werden.
        let arguments = display_arguments(&profile(), Backend::Cocoa);
        assert!(arguments.contains(&"/smart-sizing".to_string()));
        assert!(!arguments.iter().any(|item| item.contains("dynamic-resolution")));
    }

    #[test]
    fn a_fixed_session_never_gets_a_resize_option() {
        let mut fixed = profile();
        fixed.resize_behavior = ResizeBehavior::Fixed;
        for backend in [Backend::Cocoa, Backend::Sdl, Backend::X11] {
            assert_eq!(display_arguments(&fixed, backend), vec!["/size:1600x1000"], "{backend:?}");
        }
    }

    #[test]
    fn ssh_terminal_type_is_profiled_and_validated() {
        let mut ssh = profile();
        ssh.protocol = Protocol::Ssh;
        ssh.ssh_terminal = "screen-256color".into();
        assert!(validate_profile(&ssh).is_ok());

        ssh.ssh_terminal = "xterm 256color".into();
        assert_eq!(validate_profile(&ssh).unwrap_err(), "err.sshTerminalInvalid");

        ssh.ssh_terminal.clear();
        assert_eq!(validate_profile(&ssh).unwrap_err(), "err.sshTerminalInvalid");
    }

    #[test]
    fn ssh_command_runs_remotely_without_x11_and_preserves_shell_syntax() {
        let mut ssh = profile();
        ssh.protocol = Protocol::Ssh;
        ssh.ssh_port = 2222;
        ssh.username = "alice".into();
        ssh.host = "linux.example.test".into();
        ssh.ssh_command = " printf '%s\\n' \"$(uname -s)\" && uptime ".into();
        ssh.x11_command = "gedit".into();
        let command = ssh_command(&ssh);
        let args: Vec<_> = command.get_argv().iter().map(|arg| arg.to_str().unwrap()).collect();
        assert_eq!(args, vec!["/usr/bin/ssh", "-tt", "-x", "-p", "2222", "alice@linux.example.test", ssh.ssh_command.trim()]);

        // Ein gespeicherter X11-Befehl bleibt bei ausgeschaltetem X11 inaktiv.
        ssh.ssh_command.clear();
        assert_eq!(ssh_command(&ssh).get_argv().len(), 6);
        ssh.x11_forwarding = true;
        let command = ssh_command(&ssh);
        assert_eq!(command.get_argv()[2], "-X");
        assert_eq!(command.get_argv().last().unwrap(), "gedit");
    }

    #[test]
    fn detached_commands_disable_remote_pty_and_do_not_affect_shell_or_x11() {
        let mut ssh = profile();
        ssh.protocol = Protocol::Ssh;
        ssh.ssh_command = r#"/usr/lib/virtualbox/VBoxHeadless --comment "Windows 11" --startvm "{1929160d-d96e-448e-ba2c-039b3303a12f}""#.into();
        ssh.ssh_command_detached = true;
        ssh.ssh_close_after_launch = true;
        let command = ssh_command(&ssh);
        assert_eq!(command.get_argv()[1], "-T");
        assert_eq!(command.get_argv()[2], "-x");
        assert_eq!(command.get_argv().last().unwrap().to_str().unwrap(), detached_remote_command(&ssh.ssh_command));

        ssh.ssh_command.clear();
        assert!(!detached_ssh_command(&ssh));
        assert_eq!(ssh_command(&ssh).get_argv()[1], "-tt");
        assert_eq!(ssh_command(&ssh).get_argv().len(), 6);
        ssh.ssh_command = "uptime".into();
        ssh.x11_forwarding = true;
        ssh.x11_command = "gedit".into();
        assert!(!detached_ssh_command(&ssh));
        assert_eq!(ssh_command(&ssh).get_argv()[1], "-tt");
        assert_eq!(ssh_command(&ssh).get_argv().last().unwrap(), "gedit");
    }

    #[cfg(unix)]
    #[test]
    fn detached_process_survives_launch_shell_exit_and_hangup_with_quoted_arguments() {
        let home = std::env::temp_dir().join(format!("remotedeskrdp-detach-{}-{}-user's home", std::process::id(), SSH_SESSION_SEQUENCE.fetch_add(1, Ordering::Relaxed)));
        fs::create_dir_all(&home).unwrap();
        // Die Kindaufgabe wartet auf ein Signal des Tests, das erst NACH dem
        // Ende der Start-Shell geschrieben wird. Geerbte SSH-Streams würden
        // output() blockieren und der Test schlüge am Zeitlimit der Aufgabe fehl.
        let remote_command = r#": > "$HOME/ready"; i=0; while [ ! -f "$HOME/release" ]; do i=$((i + 1)); [ "$i" -lt 300 ] || exit 42; sleep 0.01; done; printf '%s\n' "Windows 11" "{1929160d-d96e-448e-ba2c-039b3303a12f}" 'literal $HOME; $(false)' "user's VM" > "$HOME/result"; printf '%s\n' 'VM output'; printf '%s\n' 'VM error' >&2"#;
        let output = Command::new("/bin/sh").args(["-c", &detached_remote_command(remote_command)])
            .env("HOME", &home).output().unwrap();
        assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
        let stdout = String::from_utf8(output.stdout).unwrap();
        assert!(stdout.contains("Log: "));
        let pid = stdout.lines().find_map(|line| line.strip_prefix("PID: ")).unwrap();
        let wait_for = |name: &str| {
            for _ in 0..200 {
                if home.join(name).exists() { return; }
                std::thread::sleep(Duration::from_millis(10));
            }
            panic!("Detached task did not produce {name}");
        };
        wait_for("ready");
        assert!(!home.join("result").exists());
        assert!(Command::new("/bin/kill").args(["-HUP", pid]).status().unwrap().success());
        fs::write(home.join("release"), "").unwrap();
        wait_for("result");
        // result wird vor den Logzeilen geschrieben, deshalb auf die komplette
        // Ausgabe warten, bevor wir das temporäre Verzeichnis entfernen.
        let mut log = String::new();
        for _ in 0..200 {
            log = fs::read_to_string(home.join(".remotedeskrdp-command.log")).unwrap();
            if log.contains("VM error") { break; }
            std::thread::sleep(Duration::from_millis(10));
        }
        assert_eq!(fs::read_to_string(home.join("result")).unwrap(), "Windows 11\n{1929160d-d96e-448e-ba2c-039b3303a12f}\nliteral $HOME; $(false)\nuser's VM\n");
        assert!(log.contains("VM output"));
        assert!(log.contains("VM error"));
        fs::remove_dir_all(home).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn detached_launch_reports_log_setup_failure_instead_of_starting() {
        let missing_home = std::env::temp_dir().join(format!("remotedeskrdp-missing-{}-{}", std::process::id(), SSH_SESSION_SEQUENCE.fetch_add(1, Ordering::Relaxed)));
        let output = Command::new("/bin/sh").args(["-c", &detached_remote_command("printf should-not-run")])
            .env("HOME", missing_home).output().unwrap();
        assert!(!output.status.success());
        assert!(!String::from_utf8_lossy(&output.stdout).contains("PID:"));
        assert!(!output.stderr.is_empty());
    }

    #[test]
    fn ssh_command_is_validated_and_survives_profile_roundtrip() {
        let mut ssh = profile();
        ssh.protocol = Protocol::Ssh;
        ssh.ssh_command = "htop".into();
        assert!(validate_profile(&ssh).is_ok());
        ssh.ssh_command_detached = true;
        ssh.ssh_close_after_launch = true;
        let mut stored = serde_json::to_value(&ssh).unwrap();
        let loaded: RemoteProfile = serde_json::from_value(stored.clone()).unwrap();
        assert_eq!(loaded.ssh_command, "htop");
        assert!(loaded.ssh_command_detached);
        assert!(loaded.ssh_close_after_launch);
        stored.as_object_mut().unwrap().remove("sshCommand");
        stored.as_object_mut().unwrap().remove("sshCommandDetached");
        stored.as_object_mut().unwrap().remove("sshCloseAfterLaunch");
        let legacy: RemoteProfile = serde_json::from_value(stored).unwrap();
        assert!(legacy.ssh_command.is_empty());
        assert!(!legacy.ssh_command_detached);
        assert!(!legacy.ssh_close_after_launch);

        ssh.ssh_command = "uptime\nwhoami".into();
        assert_eq!(validate_profile(&ssh).unwrap_err(), "err.argumentLineBreak");
        ssh.ssh_command = "x".repeat(1025);
        assert_eq!(validate_profile(&ssh).unwrap_err(), "err.sshCommandInvalid");
    }

    #[test]
    fn x11_command_is_an_optional_single_line_profile_value() {
        let mut ssh = profile();
        ssh.protocol = Protocol::Ssh;
        ssh.x11_forwarding = true;
        ssh.x11_command = "gedit --new-window".into();
        assert!(validate_profile(&ssh).is_ok());

        ssh.x11_command = "gedit\nshutdown -h now".into();
        assert_eq!(validate_profile(&ssh).unwrap_err(), "err.argumentLineBreak");

        ssh.x11_command = "x".repeat(1025);
        assert_eq!(validate_profile(&ssh).unwrap_err(), "err.x11CommandInvalid");
    }

    #[test]
    fn object_storage_profiles_are_no_longer_accepted() {
        let mut s3 = profile();
        s3.protocol = Protocol::S3;
        s3.host.clear();
        assert_eq!(validate_profile(&s3).unwrap_err(), "err.objectStorageMoved");
        s3.protocol = Protocol::Swift;
        assert_eq!(validate_profile(&s3).unwrap_err(), "err.objectStorageMoved");
    }

    #[test]
    fn sftp_and_mosh_reuse_the_safe_ssh_profile_fields() {
        let mut sftp = profile();
        sftp.protocol = Protocol::Sftp;
        sftp.rdp_tcp_port = 0;
        sftp.rdp_udp_port = 0;
        assert!(validate_profile(&sftp).is_ok());

        let mut mosh = profile();
        mosh.protocol = Protocol::Mosh;
        mosh.ssh_port = 0;
        assert_eq!(validate_profile(&mosh).unwrap_err(), "err.portRange");
    }

    #[test]
    fn backends_are_recognised_by_file_name() {
        assert_eq!(backend_kind(Path::new("/a/MacFreeRDP")), Backend::Cocoa);
        assert_eq!(backend_kind(Path::new("/a/xfreerdp")), Backend::X11);
        assert_eq!(backend_kind(Path::new("/a/sdl-freerdp")), Backend::Sdl);
    }

    #[test]
    fn profiles_without_display_fields_get_defaults() {
        // Enthaelt absichtlich die abgelegten Felder "protocol" und "vncPort":
        // Profile aus der Zeit mit VNC-Unterstuetzung liegen so auf der Platte
        // und muessen weiterhin gelesen werden koennen.
        let legacy = r#"{
            "id": "id", "name": "Alt", "protocol": "rdp", "host": "10.0.0.1",
            "username": "", "domain": "", "rdpTcpPort": 3389, "rdpUdpPort": 3389,
            "vncPort": 5900, "udpPreferred": true, "clipboard": true, "audio": true,
            "dynamicResolution": true, "certificateMode": "tofu",
            "updatedAt": "2026-07-30T00:00:00Z"
        }"#;
        let parsed: RemoteProfile = serde_json::from_str(legacy).expect("Altprofil muss lesbar bleiben");
        assert_eq!(parsed.display_mode, DisplayMode::Window);
        assert_eq!(parsed.width, DEFAULT_WIDTH);
        assert_eq!(parsed.resize_behavior, ResizeBehavior::Dynamic);
        // Anders als die uebrigen neuen Schalter ist dieser fuer Bestandsprofile
        // **an**: er wurde eingefuehrt, weil genau diese Profile abbrachen.
        assert!(parsed.auto_reconnect);
    }

    #[test]
    fn the_log_level_is_pinned_not_inherited() {
        // "Network disconnect!" und "Attempting reconnect" sind INFO und damit
        // der einzige Beleg, ob eine Wiederverbindung stattfand. Gemessen ist
        // INFO bereits FreeRDPs Vorgabe; festgeschrieben wird sie trotzdem,
        // damit eine spaetere Fassung sie nicht stillschweigend absenkt.
        let arguments = rdp_arguments(&profile(), Backend::Sdl).expect("Argumente");
        assert!(arguments.iter().any(|a| a == "/log-level:INFO"));
    }

    #[test]
    fn auto_reconnect_is_a_profile_switch() {        let mut profile = profile();
        profile.auto_reconnect = true;
        let on = rdp_arguments(&profile, Backend::Sdl).expect("Argumente");
        assert!(on.iter().any(|a| a == "+auto-reconnect"));
        profile.auto_reconnect = false;
        let off = rdp_arguments(&profile, Backend::Sdl).expect("Argumente");
        assert!(!off.iter().any(|a| a.contains("auto-reconnect")));
    }

    #[test]
    fn log_generations_shift_instead_of_being_overwritten() {
        let dir = std::env::temp_dir().join(format!("rdlogtest-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("Testordner");
        let path = dir.join("profil.log");

        // Drei Sitzungen nacheinander; die aelteste muss nach hinten wandern.
        for run in ["erste", "zweite", "dritte"] {
            rotate_logs(&path);
            fs::write(&path, run).expect("schreiben");
        }
        assert_eq!(fs::read_to_string(&path).unwrap(), "dritte");
        assert_eq!(fs::read_to_string(dir.join("profil.log.1")).unwrap(), "zweite");
        assert_eq!(fs::read_to_string(dir.join("profil.log.2")).unwrap(), "erste");

        // Ueber die Grenze hinaus darf nichts liegen bleiben.
        for _ in 0..LOG_GENERATIONS + 2 {
            rotate_logs(&path);
            fs::write(&path, "x").expect("schreiben");
        }
        let mut name = path.as_os_str().to_os_string();
        name.push(format!(".{}", LOG_GENERATIONS + 1));
        assert!(!PathBuf::from(name).exists(), "Es duerfen hoechstens {LOG_GENERATIONS} Generationen liegen");

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_timestamp_is_readable() {
        let stamp = local_timestamp();
        // Form "2026-08-02 18:01:26 +0200" -- die Jahreszahl genuegt als Probe,
        // der Rest haengt an der Systemzeitzone.
        assert!(stamp.len() >= 19, "unerwartet kurz: {stamp}");
        assert!(stamp.starts_with("20"), "kein Datum: {stamp}");
    }

    #[test]
    fn a_legacy_vnc_profile_is_reactivated() {
        // Die frühere App schrieb bereits VNC-Profile. Version 0.2.0 muss sie
        // nicht migrieren oder verlieren, sondern direkt wieder öffnen können.
        let legacy = r#"{
            "id": "id", "name": "Alter Mac", "protocol": "vnc", "host": "10.0.0.9",
            "username": "", "domain": "", "rdpTcpPort": 3389, "rdpUdpPort": 3389,
            "vncPort": 5900, "udpPreferred": true, "clipboard": true, "audio": false,
            "certificateMode": "tofu", "updatedAt": "2026-07-30T00:00:00Z"
        }"#;
        let parsed: RemoteProfile = serde_json::from_str(legacy).expect("VNC-Profil muss lesbar bleiben");
        assert_eq!(parsed.name, "Alter Mac");
        assert_eq!(parsed.host, "10.0.0.9");
        assert_eq!(parsed.protocol, Protocol::Vnc);
        assert_eq!(parsed.vnc_port, DEFAULT_VNC_PORT);
    }

    #[test]
    fn profiles_without_a_protocol_remain_rdp_profiles() {
        let stored = r#"{
            "id": "alt", "name": "Alt", "host": "10.0.0.1", "username": "", "domain": "",
            "rdpTcpPort": 3389, "rdpUdpPort": 3389, "udpPreferred": true,
            "clipboard": true, "audio": false,
            "certificateMode": "tofu", "updatedAt": "2026-01-01T00:00:00Z"
        }"#;
        let parsed: RemoteProfile = serde_json::from_str(stored).expect("Altprofil lesbar");
        assert_eq!(parsed.protocol, Protocol::Rdp);
        assert_eq!(parsed.vnc_port, DEFAULT_VNC_PORT);
    }

    #[test]
    fn vnc_targets_preserve_host_and_port() {
        let mut vnc = profile();
        vnc.protocol = Protocol::Vnc;
        vnc.host = "vnc.example.net".into();
        vnc.vnc_port = 5901;
        assert_eq!(vnc_target(&vnc), "vnc.example.net:5901");
        vnc.host = "2001:db8::1".into();
        assert_eq!(vnc_target(&vnc), "[2001:db8::1]:5901");
    }

    #[test]
    fn vnc_requires_a_port_but_not_rdp_settings() {
        let mut vnc = profile();
        vnc.protocol = Protocol::Vnc;
        vnc.rdp_tcp_port = 0;
        vnc.rdp_udp_port = 0;
        assert!(validate_profile(&vnc).is_ok());
        vnc.vnc_port = 0;
        assert_eq!(validate_profile(&vnc), Err("err.portRange".into()));
    }

    /// Der Kern der Abbruch-Behebung: Eine zweite Sitzung zum selben Profil
    /// darf es nicht geben. Der RDP-Server traennt sonst die aeltere ohne
    /// Meldung -- genau das gemeldete Fehlerbild "Sitzung bricht ab".
    #[test]
    fn a_profile_can_only_hold_one_session() {
        let sessions = Sessions::default();

        // Erste Sitzung: frei.
        assert!(sessions.claim("linux").is_ok());
        sessions.attach("linux", 4711);

        // Zweite Sitzung zum selben Profil: abgewiesen, mit der laufenden PID.
        assert_eq!(sessions.claim("linux"), Err(Some(4711)));

        // Ein anderes Profil ist davon unberuehrt -- Linux und Windows sind
        // verschiedene Server und stoeren sich nicht.
        assert!(sessions.claim("windows").is_ok());

        // Nach dem Ende der Sitzung ist das Profil wieder frei.
        sessions.release("linux");
        assert!(sessions.claim("linux").is_ok());
    }

    /// Waehrend des Starts ist die PID noch unbekannt (0). Auch dann muss ein
    /// zweiter Versuch abgewiesen werden -- sonst schluepfen zwei gleichzeitig
    /// eintreffende Deep-Links beide durch, und genau das erzeugte die vier
    /// Starts in 16 Sekunden aus dem Systemprotokoll.
    #[test]
    fn a_session_is_reserved_before_the_process_exists() {
        let sessions = Sessions::default();
        assert!(sessions.claim("linux").is_ok());
        assert_eq!(sessions.claim("linux"), Err(Some(0)));
    }

    /// Das Sitzungsprotokoll darf keine Pfadtrenner aus der Profil-ID erben.
    /// Die ID stammt aus einer Datei, die auch von Hand entstehen kann.
    #[test]
    fn the_session_log_stays_inside_its_folder() {
        let path = session_log_path("../../etc/passwd").expect("Pfad erwartet");
        let name = path.file_name().unwrap().to_string_lossy().to_string();
        assert!(!name.contains('/'), "Dateiname enthaelt Pfadtrenner: {name}");
        assert!(name.ends_with(".log"));
        assert_eq!(path.parent().unwrap().file_name().unwrap(), "logs");
    }
}
