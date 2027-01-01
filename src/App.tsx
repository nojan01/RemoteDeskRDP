import { invoke } from "@tauri-apps/api/core";
import { For, Index, Show, createEffect, createSignal, onCleanup, onMount, untrack } from "solid-js";
import RFB from "@novnc/novnc";
import { openVmDesklet, checkLocalNetwork, closeTerminalSession, connectProfile, createDesktopShortcut, deleteProfile, forgetGatewayPassword, forgetPassword, listMonitors, listProfiles, loadGatewayPassword, loadPassword, minimizeWindow, openLocalNetworkSettings, revealMainWindow, saveGatewayPassword, savePassword, saveProfile, setTrayLabels, setUpdateMenuLabel, startVncSession, takePendingLink, getAppSettings, setAppSettings, type AppSettings } from "./api";
import { checkForUpdates, type UpdateReporter } from "./updater";
import { listen } from "@tauri-apps/api/event";
import { WebviewWindow } from "@tauri-apps/api/webviewWindow";
import { open } from "@tauri-apps/plugin-dialog";
import { rustdeskModes, emptyProfile, resolutionPresets, type ColorDepth, type DisplayMode, type MonitorInfo, type Protocol, type RemoteProfile, type ResizeBehavior, type SharedFolder } from "./types";
import { cycleLangMode, errMsg, getLangMode, langIcon, t } from "./i18n";
import { cycleThemeMode, getThemeMode, themeIcon } from "./theme";
import { SshTerminal } from "./SshTerminal";
import { confirmDialog, infoDialog } from "./dialogs";

type Field = keyof RemoteProfile;

/** Die Zustandszeile hält einen Schlüssel statt fertigem Text. Nur so wechselt
 *  auch eine stehende Meldung mit, wenn der Nutzer die Sprache umschaltet.
 *  `error` bleibt roh und wird erst beim Zeichnen übersetzt. */
type Status = { key: string; name?: string; error?: unknown; params?: Record<string, string | number> };

/** Reihenfolge der Hilfeabschnitte; die Texte stehen in den Wörterbüchern. */
const helpSections = [
  "targets", "krdp", "wake", "macWake", "rustBoot", "virtual", "ports", "vnc", "ssh", "sftp", "mosh", "gateway", "udp", "reconnect", "display", "files", "folders",
  "limits", "printer", "smartcard", "video", "microphone", "admin", "signin", "entra", "multimon", "scaling", "keyboard", "security", "localNetwork", "appearance", "menubar", "dualbeam",
] as const;

/** Häufige Windows-Tastaturlayouts (KLID). Freie Eingabe bleibt möglich. */
const keyboardLayouts = [
  { id: "0x00000407", label: "Deutsch" },
  { id: "0x00000807", label: "Deutsch (Schweiz)" },
  { id: "0x00000c07", label: "Deutsch (Österreich)" },
  { id: "0x00000409", label: "English (US)" },
  { id: "0x00000809", label: "English (UK)" },
  { id: "0x0000040c", label: "Français" },
  { id: "0x0000100c", label: "Français (Suisse)" },
  { id: "0x00000410", label: "Italiano" },
  { id: "0x0000040a", label: "Español" },
  { id: "0x00000413", label: "Nederlands" },
] as const;

/** Auswahl aus `sdl-freerdp /list:timezones`; FreeRDP verlangt den genauen Namen. */
const windowsTimezones = [
  "W. Europe Standard Time", "Central Europe Standard Time", "Romance Standard Time",
  "GMT Standard Time", "UTC", "E. Europe Standard Time", "FLE Standard Time",
  "Russian Standard Time", "Eastern Standard Time", "Central Standard Time",
  "Mountain Standard Time", "Pacific Standard Time", "Tokyo Standard Time",
  "China Standard Time", "India Standard Time", "AUS Eastern Standard Time",
] as const;

/** Reihenfolge der Lizenzabschnitte; die Texte stehen in den Wörterbüchern. */
const licenseSections = ["mit", "rustdesk", "modules", "novnc", "source", "freerdp"] as const;

/** FreeRDP lehnt ungerade Kantenlängen ab, deshalb wird hier gerundet. */
function readPixels(value: string, fallback: number) {
  const number = Math.round(Number(value) / 2) * 2;
  return Number.isFinite(number) && number >= 640 && number <= 7680 ? number : fallback;
}

/** Fensterbezeichner erlauben nur wenige Zeichen. Ein Ersetzen durch „-“ ließe
 *  zwei verschiedene IDs auf dasselbe Fenster fallen; Hex ist eindeutig. */
function labelId(id: string) {
  return Array.from(new TextEncoder().encode(id), (byte) => byte.toString(16).padStart(2, "0")).join("");
}

const trustedLinksKey = "remotedesk.trustedLinks";
/** Ein Vertrauen gilt nur für das Ziel, dem es ausgesprochen wurde: Ändert sich
 *  Protokoll, Host, Port, Benutzer oder Gateway, wird erneut nachgefragt. */
function linkFingerprint(profile: RemoteProfile, ssh?: RemoteProfile, targets?: RemoteProfile[]) {
  return JSON.stringify([
    profile.id, profile.protocol, profile.host, profile.username,
    ...(["rdp", "vrde"].includes(profile.protocol) && (profile.keyboardRemap || profile.extraRdpArgs)
      ? [profile.keyboardRemap, profile.extraRdpArgs] : []),
    ...(["rdp","vnc"].includes(profile.protocol) && profile.pc?.direct ? [profile.pc.mac,profile.pc.broadcast,profile.rdpTcpPort,profile.vncPort] : []),
    ...(profile.protocol === "rdp" && profile.rdpTarget !== "other" ? [profile.rdpTarget,profile.cupsSsh,profile.macPrinter,
      targets?.filter(p => p.id === profile.cupsSsh).map(p => [p.host,p.username,p.sshPort])] : []),
    ...(profile.protocol === "rdp" && profile.rdpTarget === "krdp" && profile.krdpAudioSsh ? [profile.krdpAudioSsh,
      targets?.filter(p => p.id === profile.krdpAudioSsh).map(p => [p.host,p.username,p.sshPort])] : []),
    ...(profile.protocol === "rdp" && profile.rdpTarget !== "krdp" && profile.audio && profile.audioSsh ? [profile.audioSsh,
      targets?.filter(p => p.id === profile.audioSsh).map(p => [p.host,p.username,p.sshPort])] : []),
    ...(profile.vmSsh ? [profile.vmSsh, profile.vmName, profile.vmWait, profile.vmStop, ssh?.host, ssh?.username, ssh?.sshPort] : []),
    ...(profile.protocol === "rustdesk" ? [profile.rustdeskMode, profile.rustdeskRelay,
      profile.rustdeskApproval, profile.rustdeskConfirm] : []),
    ...(["vrde","rustdesk"].includes(profile.protocol) && profile.resizeGuest ? [profile.resizeGuest, profile.resizeBehavior, ...(profile.protocol === "rustdesk" ? [profile.resizeOutput] : []),
      targets?.filter(p => p.id === profile.resizeGuest).map(p => [p.host,p.username,p.sshPort])] : []),
    ...(profile.vmConsole ? [profile.vmConsole, profile.vmGuest, targets?.filter(p => p.id === profile.vmConsole || p.id === profile.vmGuest).map(p => [p.id, p.protocol, p.host, p.username, p.rdpTcpPort, p.sshPort, p.gatewayEnabled, p.gatewayHost, p.gatewayPort])] : []),
    ...(profile.protocol === "rdp" && profile.folderMode === "native" && profile.sharedFolders.length ? [profile.sharedFolders] : []),
    ...((["vrde","rustdesk"].includes(profile.protocol) || profile.folderMode === "sshfs") && profile.shareGuest ? [profile.shareGuest, profile.shareWrite, profile.sshFolders,
      targets?.filter(p => p.id === profile.shareGuest).map(p => [p.host,p.username,p.sshPort])] : []),
    ...(profile.protocol === "rustdesk" && profile.pc?.system ? [profile.pc,
      targets?.filter(p => p.id === profile.pc.system || p.id === profile.pc.unlock).map(p => [p.id,p.host,p.username,p.sshPort])] : []),
    profile.rdpTcpPort, profile.vncPort, profile.sshPort,
    profile.gatewayEnabled, profile.gatewayHost, profile.gatewayPort,
    // Ein Link darf nicht unbemerkt die Administratorsitzung, eine andere
    // Anmeldung oder eine andere Bildschirmaufteilung starten.
    profile.adminSession, profile.entraId, profile.multimon,
    profile.monitors.split(",").map((id) => id.trim()).filter(Boolean).join(","),
  ]);
}
function readTrustedLinks(): string[] {
  try {
    const stored: unknown = JSON.parse(localStorage.getItem(trustedLinksKey) ?? "[]");
    return Array.isArray(stored) ? stored.filter((item): item is string => typeof item === "string") : [];
  } catch { return []; }
}
function trustLink(profile: RemoteProfile, ssh?: RemoteProfile, targets?: RemoteProfile[]) {
  const fingerprint = linkFingerprint(profile, ssh, targets);
  const others = readTrustedLinks().filter((item) => {
    try { return JSON.parse(item)[0] !== profile.id; } catch { return false; }
  });
  localStorage.setItem(trustedLinksKey, JSON.stringify([...others, fingerprint]));
}

export function App() {
  // Ein VNC-Fenster lädt dieselbe Oberfläche mit einer Profil-ID in der URL.
  // Es zeigt ausschließlich die Sitzung; das Hauptfenster bleibt Profilzentrale.
  const vncProfileId = new URLSearchParams(window.location.search).get("vnc");
  const terminalProfileId = new URLSearchParams(window.location.search).get("terminal") ?? new URLSearchParams(window.location.search).get("ssh");
  const isVncWindow = vncProfileId !== null;
  const isTerminalWindow = terminalProfileId !== null;
  const [profiles, setProfiles] = createSignal<RemoteProfile[]>([]);
  const [current, setCurrent] = createSignal<RemoteProfile>(emptyProfile());
  const [selectedId, setSelectedId] = createSignal<string | null>(null);
  // Only the generated name of an unsaved draft follows language changes.
  let draftNameEdited = false;
  createEffect(() => {
    const name = t("top.untitled");
    if (!untrack(selectedId) && !draftNameEdited) {
      setCurrent(profile => profile.name === name ? profile : { ...profile, name });
    }
  });
  const [status, setStatus] = createSignal<Status>({ key: "state.ready" });
  // true = Freigabe „Lokales Netzwerk“ fehlt; null = ausgeblendet/unbekannt.
  const [localNetworkDenied, setLocalNetworkDenied] = createSignal<boolean | null>(null);
  const [helpOpen, setHelpOpen] = createSignal(false);
  const [monitors, setMonitors] = createSignal<MonitorInfo[]>([]);
  const [monitorsLoading, setMonitorsLoading] = createSignal(false);
  const selectedMonitorIds = () => current().monitors.split(",").map((id) => id.trim()).filter(Boolean);
  const toggleMonitor = (id: number) => {
    const ids = selectedMonitorIds();
    const key = String(id);
    update("monitors", (ids.includes(key) ? ids.filter((value) => value !== key) : [...ids, key]).join(","));
  };
  // Ein später Monitor-Scan darf nicht die Liste eines inzwischen gewechselten
  // Profils überschreiben; beim Profilwechsel wird die Liste verworfen.
  let monitorGeneration = 0;
  const resetMonitors = () => { monitorGeneration++; setMonitors([]); setMonitorsLoading(false); };
  const detectMonitors = async () => {
    const generation = ++monitorGeneration;
    setMonitorsLoading(true);
    try {
      const found = await listMonitors();
      if (generation === monitorGeneration) setMonitors(found);
    } catch (error) {
      if (generation === monitorGeneration) setStatus({ key: "state.monitorsFailed", error });
    } finally {
      if (generation === monitorGeneration) setMonitorsLoading(false);
    }
  };
  const [licenseOpen, setLicenseOpen] = createSignal(false);
  const [settingsOpen, setSettingsOpen] = createSignal(false);
  const [appSettings, setAppSettingsState] = createSignal<AppSettings>({ menuBar: false, launchAtLogin: false, deskletAtStartup: false });
  const [dirty, setDirty] = createSignal(false);
  const [password, setPassword] = createSignal("");
  const [revealPassword, setRevealPassword] = createSignal(false);
  const [gatewayPassword, setGatewayPassword] = createSignal("");
  const [revealGatewayPassword, setRevealGatewayPassword] = createSignal(false);
  const [vncSession, setVncSession] = createSignal<{ profile: RemoteProfile; websocketUrl: string } | null>(null);
  const [vncCredentialsNeeded, setVncCredentialsNeeded] = createSignal(false);
  const [vncPassword, setVncPassword] = createSignal("");
  const [vncSavePassword, setVncSavePassword] = createSignal(false);
  let vncDisplay: HTMLDivElement | undefined;
  let vncRfb: RFB | undefined;
  // Ein später Keychain-Lesevorgang darf nie die Daten eines inzwischen
  // ausgewählten Profils überschreiben.
  let secretLoadGeneration = 0;
  // Zuletzt aus dem Schlüsselbund gelesene bzw. dorthin geschriebene Werte.
  // Nur Abweichungen davon werden beim Speichern zurückgeschrieben.
  let storedPassword = "";
  let storedGatewayPassword = "";

  /** Setzt die Meldung erst beim Zeichnen zusammen – dadurch folgt sie der Sprache. */
  const statusText = () => {
    const s = status();
    return t(s.key, {
      ...s.params,
      name: s.name ?? "",
      error: s.error === undefined ? "" : errMsg(s.error),
    });
  };

  const loadSecret = async (profileId: string) => {
    const generation = ++secretLoadGeneration;
    if (current().protocol === "rustdesk") {
      storedPassword = storedGatewayPassword = "";
      setPassword(""); setGatewayPassword("");
      return;
    }
    const [sessionPassword, gatewaySecret] = await Promise.all([
      loadPassword(profileId).catch(() => null),
      loadGatewayPassword(profileId).catch(() => null),
    ]);
    if (generation !== secretLoadGeneration || selectedId() !== profileId) return;
    storedPassword = sessionPassword ?? "";
    storedGatewayPassword = gatewaySecret ?? "";
    setPassword(storedPassword);
    setGatewayPassword(storedGatewayPassword);
  };

  const startVnc = async (profile: RemoteProfile) => {
    setVncCredentialsNeeded(false); setVncPassword(""); setVncSavePassword(Boolean(password()));
    const endpoint = await startVncSession(profile);
    setVncSession({ profile, websocketUrl: endpoint.websocketUrl });
  };
  const closeVnc = () => {
    setVncCredentialsNeeded(false); setVncPassword(""); vncRfb?.disconnect(); vncRfb = undefined;
    setVncSession(null); setStatus({ key: "state.vncClosed" });
    if (isVncWindow) void WebviewWindow.getCurrent().close();
  };
  const closeSsh = async () => {
    if (!isTerminalWindow) return;
    await closeTerminalSession(current().id);
  };
  const submitVncCredentials = async (event: SubmitEvent) => {
    event.preventDefault();
    if (!vncRfb) return;
    const enteredPassword = vncPassword();
    if (vncSavePassword() && selectedId()) {
      try {
        await savePassword(selectedId()!, enteredPassword);
        storedPassword = enteredPassword;
        setPassword(enteredPassword);
      } catch (error) {
        setStatus({ key: "state.connectFailed", error });
        return;
      }
    }
    setVncCredentialsNeeded(false);
    vncRfb.sendCredentials({ password: enteredPassword });
    setVncPassword("");
  };
  const cancelVncCredentials = () => { setVncCredentialsNeeded(false); setVncPassword(""); vncRfb?.disconnect(); };
  createEffect(() => {
    const session = vncSession();
    if (!session || !vncDisplay) return;
    // Das Passwort nur lesen, nicht verfolgen: Eine spätere Eingabe darf die
    // laufende Sitzung nicht neu aufbauen.
    const savedPassword = untrack(password);
    const rfb = new RFB(vncDisplay, session.websocketUrl, {
      credentials: savedPassword ? { password: savedPassword } : {},
    });
    vncRfb = rfb;
    rfb.scaleViewport = true;
    rfb.resizeSession = false;
    rfb.addEventListener("credentialsrequired", () => {
      const known = untrack(password);
      if (known) {
        rfb.sendCredentials({ password: known });
      } else {
        setVncPassword("");
        setVncSavePassword(false);
        setVncCredentialsNeeded(true);
      }
    });
    rfb.addEventListener("disconnect", (event) => {
      const clean = Boolean((event.detail as { clean?: boolean } | undefined)?.clean);
      if (vncRfb === rfb) { vncRfb = undefined; setVncCredentialsNeeded(false); setVncSession(null); if (!clean) setStatus({ key: "state.connectFailed", error: "err.vncDisconnected" }); }
    });
    onCleanup(() => { if (vncRfb === rfb) rfb.disconnect(); });
  });

  /** Öffnet die VNC-Sitzung in einem eigenen Fenster. Ein Profil besitzt nur
   *  ein solches Fenster; ein zweiter Aufruf bringt das vorhandene nach vorn. */
  const openVncWindow = async (profile: RemoteProfile) => {
    const label = `vnc-${labelId(profile.id)}`;
    const existing = await WebviewWindow.getByLabel(label);
    if (existing) { await existing.setFocus(); return; }
    const child = new WebviewWindow(label, {
      url: `/?vnc=${encodeURIComponent(profile.id)}`,
      title: `${profile.name} — RemoteDeskRDP`,
      width: 1280,
      height: 820,
      minWidth: 700,
      minHeight: 500,
      resizable: true,
      center: true,
    });
    await child.once("tauri://error", (event) => setStatus({ key: "state.connectFailed", error: String(event.payload) }));
  };
  const openTerminalWindow = async (profile: RemoteProfile) => {
    const label = `${profile.protocol}-${labelId(profile.id)}`;
    const existing = await WebviewWindow.getByLabel(label);
    if (existing) { await existing.setFocus(); return; }
    const child = new WebviewWindow(label, { url: `/?terminal=${encodeURIComponent(profile.id)}`, title: `${profile.name} — RemoteDeskRDP`, width: 1280, height: 820, minWidth: 700, minHeight: 500, resizable: true, center: true });
    await child.once("tauri://error", (event) => setStatus({ key: "state.connectFailed", error: String(event.payload) }));
  };

  const [keyTarget, setKeyTarget] = createSignal<RemoteProfile>();
  const [keyOS, setKeyOS] = createSignal<"unix" | "windows">("unix");
  const [keyRunning, setKeyRunning] = createSignal(false);
  const setupKey = (profile: RemoteProfile) => {
    setKeyOS("unix");
    setKeyRunning(false);
    setKeyTarget({ ...profile, id: crypto.randomUUID(), x11Forwarding: false, sshCommand: "", x11Command: "" });
  };
  const [bootState, setBootState] = createSignal("");
  const [bootTarget, setBootTarget] = createSignal("");
  let answer: ((value: string | null) => void) | undefined;
  let cancelled = false;
  const startPc = async (profile: RemoteProfile) => {
    if (bootState()) return false;
    cancelled = false;
    const cfg = profile.pc;
    const boot = profiles().find(p => p.id === cfg.unlock);
    setBootTarget(boot ? `${boot.username.trim()}@${boot.host.trim()}:${boot.sshPort}` : profile.name);
    const step = (action: string, passphrase?: string) =>
      invoke<string>("pc_step", {profileId:profile.id, action, endpoint:bootTarget(), passphrase});
    const direct = profile.protocol !== "rustdesk";
    setBootState(direct ? "pc.directWait" : "pc.wait");
    try {
      await revealMainWindow().catch(() => {});
      const deadline = Date.now() + 600000;
      let sent = false;
      let woke = false;
      let waited = false;
      while (!cancelled && Date.now() < deadline) {
        const state = await step("probe");
        if (cancelled) return false;
        if (state === "ready") {
          if (!direct && waited && cfg.delay) {
            setBootState("pc.delayWait");
            for (let i=0; i<cfg.delay && !cancelled; i++) await new Promise(r=>setTimeout(r,1000));
          }
          return !cancelled;
        }
        waited = true;
        if (state === "locked" && !sent) {
          setBootState("pc.prompt");
          let secret = await new Promise<string | null>(resolve => { answer = resolve; });
          answer = undefined;
          if (!secret || cancelled) return false;
          setBootState("pc.wait");
          const pending = step("unlock", secret);
          secret = null;
          await pending;
          sent = true;
        } else if (state === "waiting" && !sent && !woke && cfg.mac) {
          await step("wake");
          woke = true;
        }
        if (!cancelled) await new Promise(r=>setTimeout(r,1500));
      }
      if (!cancelled) throw new Error(direct ? "err.directTimeout" : "err.pcTimeout");
      return false;
    } finally { setBootState(""); answer = undefined; }
  };

  const launchExternal = async (profile: RemoteProfile) => {
    const rustdesk = profile.protocol === "rustdesk";
    if (rustdesk && profile.rustdeskConfirm) {
      await revealMainWindow().catch(() => {});
      if (!await confirmDialog(t("rustdesk.confirmStart", {
        name: profile.name, id: profile.host, mode: t("rustdesk." + profile.rustdeskMode),
      }))) {
        setStatus({ key: "state.linkDeclined" });
        return false;
      }
    }
    if (((rustdesk && profile.pc?.system) || (profile.protocol === "rdp" && profile.pc?.direct)) && !await startPc(profile)) {
      setStatus({key:"state.linkDeclined"}); return false;
    }
    if (rustdesk && profile.vmSsh && profile.vmConsole) setStatus({ key: "vm.unlock" });
    await connectProfile(profile);
    setStatus({ key: rustdesk ? "state.rustdeskStarted" : "state.connected", name: profile.name });
    if (rustdesk && profile.rustdeskMinimize) await minimizeWindow().catch(() => {});
    return true;
  };

  /** Verbindet ein Profil, das von aussen angefordert wurde (Deep-Link aus
   *  DualBeam). Unbekannte Kennungen werden gemeldet statt still verworfen.
   *  Meldet zurück, ob die Sitzung wirklich anlief – nur dann darf sich das
   *  Fenster wegklappen, sonst verschwände die Fehlermeldung mit ihm. */
  const openById = async (id: string, keepEditor = false): Promise<RemoteProfile | null> => {
    const profile = profiles().find((item) => item.id === id);
    if (!profile) { setStatus({ key: "state.linkUnknown" }); return null; }
    // Ungespeicherte Änderungen im Editor bleiben stehen; die Verbindung
    // nutzt ohnehin das gespeicherte Profil.
    if (!keepEditor) {
      setCurrent(profile); setSelectedId(profile.id); setDirty(false);
      await loadSecret(profile.id);
    }
    setStatus({ key: "state.connecting" });
    try {
      if (profile.protocol === "vnc") {
        if (profile.pc?.direct && !await startPc(profile)) { setStatus({key:"state.linkDeclined"}); return null; }
        await openVncWindow(profile);
        setStatus({ key: "state.vncWindowOpened", name: profile.name });
      } else if (["ssh", "sftp", "mosh"].includes(profile.protocol)) {
        await openTerminalWindow(profile);
        setStatus({ key: "state.connected", name: profile.name });
      } else {
        if (!await launchExternal(profile)) return null;
      }
      return profile;
    } catch (error) { setStatus({ key: "state.connectFailed", error }); void recheckAfterFailure(profile, error); return null; }
  };

  // Die Menübeschriftung folgt der Sprache; das Menü gehört dem Hauptfenster.
  if (!isTerminalWindow && !isVncWindow) {
    createEffect(() => void setUpdateMenuLabel(t("menu.checkUpdates")).catch(() => {}));
    createEffect(() => void setTrayLabels({ open: t("tray.open"), quit: t("tray.quit"), empty: t("tray.empty") }).catch(() => {}));
  }

  onMount(async () => {
    try {
      const loaded = await listProfiles();
      setProfiles(loaded);
      if (loaded[0]) { setCurrent(loaded[0]); setSelectedId(loaded[0].id); void loadSecret(loaded[0].id); }
    } catch (error) { setStatus({ key: "state.loadFailed", error }); }

    if (terminalProfileId) {
      const profile = profiles().find((item) => item.id === terminalProfileId);
      if (!profile) { setStatus({ key: "state.linkUnknown" }); return; }
      setCurrent(profile); setSelectedId(profile.id); setDirty(false); return;
    }
    if (vncProfileId) {
      const profile = profiles().find((item) => item.id === vncProfileId);
      if (!profile) { setStatus({ key: "state.linkUnknown" }); return; }
      setCurrent(profile); setSelectedId(profile.id); setDirty(false);
      await loadSecret(profile.id);
      setStatus({ key: "state.connecting" });
      try {
        await startVnc(profile);
        setStatus({ key: "state.vncConnected", name: profile.name });
      } catch (error) { setStatus({ key: "state.connectFailed", error }); }
      return;
    }

    // Das Ereignis ist nur ein Weckruf; die ID kommt immer aus dem Speicher.
    // Erst lauschen, dann abholen - sonst faellt eine URL, die genau dazwischen
    // eintrifft, durch beide Raster.
    const drainLink = async () => {
      let pending: string | null = null;
      try { pending = await takePendingLink(); }
      catch { return; /* ohne wartenden Link ist nichts zu tun */ }
      if (!pending) return;
      // Ein fremder Link darf nicht unbemerkt eine Verbindung aufbauen. Beim
      // ersten Mal wird nachgefragt; danach gilt das Profil als vertraut.
      const linked = profiles().find((item) => item.id === pending);
      const ssh = profiles().find(p => p.id === linked?.vmSsh);
      if (linked && !readTrustedLinks().includes(linkFingerprint(linked, ssh, profiles()))) {
        await revealMainWindow().catch(() => {});
        const target = (linked.vmSsh ? `VirtualBox ${linked.vmName} @ ${ssh?.host ?? "?"} · ` : "") + `${linked.name} (${linked.protocol.toUpperCase()} ${linked.host})` + (linked.protocol === "rustdesk" ? " · " + t("rustdesk." + linked.rustdeskMode) : "");
        if (!(await confirmDialog(t("confirm.deepLink", { name: target })))) { setStatus({ key: "state.linkDeclined" }); return; }
        if (await confirmDialog(t("confirm.deepLinkTrust", { name: linked.name }))) trustLink(linked, ssh, profiles());
      }
      // RDP und VNC laufen jeweils in einem eigenen Fenster. Nach einem
      // DualBeam-Aufruf kann die Profilverwaltung daher stets wegklappen.
      const profile = await openById(pending);
      if (!profile) await revealMainWindow().catch(() => {});
      else if (profile.protocol !== "rustdesk") await minimizeWindow();
    };
    await listen("deep-link-connect", () => void drainLink());
    await drainLink();
    // FreeRDP scheitert oft erst nach ein bis zwei Sekunden; das Backend
    // meldet solche späten Abbrüche nach, damit nicht „Verbunden“ stehen bleibt.
    // Start aus dem Menüleisten-Symbol. Scheitert er, kommt das Fenster
    // hervor, damit die Meldung nicht im Verborgenen steht.
    await listen<string>("tray-connect", async (event) => {
      const profile = await openById(event.payload, dirty());
      if (!profile) await revealMainWindow().catch(() => {});
    });
    await listen<{ id: string; message: string }>("share-failed", event => {
      setStatus({key: event.payload.message});
    });
    await listen<{message: string}>("linux-audio-failed", event => setStatus({key:event.payload.message}));
    await listen("resize-unavailable", () => setStatus({key:"state.resizeUnavailable"}));
    await listen<{ id: string; message: string }>("session-failed", (event) => {
      void revealMainWindow().catch(() => {});
      setStatus({ key: "state.connectFailed", error: event.payload.message });
      void recheckAfterFailure(profiles().find((item) => item.id === event.payload.id), event.payload.message);
    });
    void recheckLocalNetwork();
    void getAppSettings().then(setAppSettingsState).catch(() => {});

    // Nur das Hauptfenster kümmert sich um Updates; Terminal- und VNC-Fenster
    // sind oben bereits ausgestiegen.
    const reportUpdate: UpdateReporter = (key, params) => setStatus(key ? { key, params } : { key: "state.ready" });
    await listen("remotedesk://check-updates", () => void checkForUpdates(true, reportUpdate));
    setTimeout(() => void checkForUpdates(false, reportUpdate), 3000);
  });

  // Die Prüfung stößt zugleich die Systemabfrage an und frischt den
  // Freigabe-Zwischenspeicher nach einem Update auf; ein Fehlschlag der
  // Prüfung selbst soll nie eine Warnung auslösen.
  const recheckLocalNetwork = async (host?: string) => {
    try { setLocalNetworkDenied(!(await checkLocalNetwork(host))); } catch { setLocalNetworkDenied(false); }
  };

  // Ein CONNECT_FAILED ist oft nur die fehlende Freigabe „Lokales Netzwerk“.
  // Geprüft wird gegen den Zielrechner selbst: Nur so zeigt sich, ob gerade
  // dieser Weg gesperrt ist.
  const recheckAfterFailure = (profile: RemoteProfile | undefined, error: unknown) => {
    if (!String(error).includes("CONNECT_FAILED")) return;
    void recheckLocalNetwork(profile?.host);
  };

  /** Übernimmt eine Einstellung sofort. Scheitert das, springt der Schalter
   *  auf den tatsächlichen Stand zurück. Dazu wird er kurz auf den gewünschten
   *  Wert gesetzt, weil Solid sonst einen unveränderten Wert nicht ins
   *  Kontrollkästchen zurückschreibt. */
  const changeSettings = async (change: Partial<AppSettings>) => {
    const wanted = { ...appSettings(), ...change };
    try { setAppSettingsState(await setAppSettings(wanted)); }
    catch (error) {
      setAppSettingsState(wanted);
      setAppSettingsState(await getAppSettings().catch(() => untrack(appSettings)));
      await infoDialog(errMsg(error), "error");
    }
  };

  const update = <K extends Field>(field: K, value: RemoteProfile[K]) => {
    if (field === "name") draftNameEdited = true;
    setCurrent((profile) => ({ ...profile, [field]: value }));
    setDirty(true);
  };
  const vrde = () => current().protocol === "vrde";
  const graphicalRdp = () => vrde() || current().protocol === "rdp";
  const krdp = () => current().protocol === "rdp" && current().rdpTarget === "krdp";
  const useMultimon = () => current().multimon && !krdp();
  const restrictedDepth = () => current().protocol === "rdp" && ["gnome", "krdp"].includes(current().rdpTarget);
  const linuxRdp = () => current().protocol === "rdp" && ["gnome","xrdp","krdp"].includes(current().rdpTarget);
  const nativeDrives = () => current().protocol === "rdp" && !["gnome","krdp"].includes(current().rdpTarget);
  const [macPrinters,setMacPrinters] = createSignal<string[]>([]);
  const refreshPrinters = () => invoke<string[]>("mac_printers").then(setMacPrinters).catch(() => setStatus({key:"cups.error"}));
  createEffect(() => { if (linuxRdp()) void refreshPrinters(); });
  const audioHosts = () => profiles().filter(p => p.protocol === "ssh" && p.id !== current().vmSsh &&
    p.host.trim().toLowerCase() === current().host.trim().toLowerCase() &&
    p.username.trim());
  const matchingSshProfiles = () => audioHosts().filter(p => p.username.trim() === current().username.trim());
  const [audioBusy, setAudioBusy] = createSignal(false);
  const audioStep = async (action: "test" | "persist") => {
    const profile = current();
    if (action === "persist" && !await confirmDialog(t("audio.confirm", {host:profile.host}))) return;
    setAudioBusy(true);
    try {
      await invoke("linux_audio_step", {profile, action});
      await infoDialog(t(action === "test" ? "audio.played" : "audio.saved"));
    } catch (error) {
      await infoDialog(errMsg(error), "error");
    } finally { setAudioBusy(false); }
  };
  const desktopShares = () => ["rdp", "vnc"].includes(current().protocol);
  const folderMode = () => !nativeDrives() && current().folderMode === "native" ? "off" : current().folderMode;
  const sshShares = () => !desktopShares() || folderMode() === "sshfs";
  const config = () => current().pc ?? {system:"",unlock:"",mac:"",broadcast:"",delay:0};
  const changePc = (patch: Partial<RemoteProfile["pc"]>) => update("pc",{...config(),...patch});
  const activeFolders = () => sshShares() ? current().sshFolders : current().sharedFolders;
  const setFolders = (folders: SharedFolder[]) => update(sshShares() ? "sshFolders" : "sharedFolders", folders);
  /** FreeRDP trennt Name und Pfad am Komma, deshalb darf keines im Namen landen. */
  const addFolder = async () => {
    const chosen = await open({ directory: true, multiple: false, title: t("session.pickFolder") });
    if (typeof chosen !== "string") return;
    const fallback = t("session.shareFallbackName");
    const base = chosen.split("/").filter(Boolean).pop() ?? fallback;
    const folders = activeFolders();
    if (folders.some((folder) => folder.path === chosen)) { setStatus({ key: "state.folderTwice" }); return; }
    let name = base.replace(/,/g, " ").trim() || fallback;
    while (folders.some((folder) => folder.name === name)) name = `${name}_`;
    setFolders([...folders, { name, path: chosen }]);
  };
  const renameFolder = (index: number, name: string) =>
    setFolders(activeFolders().map((folder, position) => (position === index ? { ...folder, name } : folder)));
  const removeFolder = (index: number) =>
    setFolders(activeFolders().filter((_, position) => position !== index));
  const selectProfile = async (profile: RemoteProfile) => {
    resetMonitors();
    setCurrent(profile); setSelectedId(profile.id); setDirty(false);
    setStatus({ key: "state.profileLoaded" }); await loadSecret(profile.id);
  };
  const newProfile = () => {
    secretLoadGeneration++;
    resetMonitors();
    draftNameEdited = false;
    const profile = emptyProfile();
    setCurrent(profile); setSelectedId(null); setPassword(""); setGatewayPassword("");
    storedPassword = ""; storedGatewayPassword = "";
    setDirty(true); setStatus({ key: "state.newProfile" });
  };
  const clearPassword = async () => {
    const id = selectedId();
    if (!id) { setPassword(""); return; }
    try { await forgetPassword(id); setPassword(""); storedPassword = ""; setStatus({ key: "state.passwordCleared" }); }
    catch (error) { setStatus({ key: "state.passwordClearFailed", error }); }
  };
  const clearGatewayPassword = async () => {
    const id = selectedId();
    if (!id) { setGatewayPassword(""); return; }
    try { await forgetGatewayPassword(id); setGatewayPassword(""); storedGatewayPassword = ""; setStatus({ key: "state.gatewayPasswordCleared" }); }
    catch (error) { setStatus({ key: "state.gatewayPasswordClearFailed", error }); }
  };
  const persist = async () => {
    const profile = current();
    // Fehlercode statt Satz – die Oberfläche übersetzt ihn wie die des Backends.
    if (profile.protocol === "rustdesk" && !profile.host.trim()) throw new Error("err.rustdeskId");
    if (!profile.name.trim() || !profile.host.trim()) throw new Error("err.nameAndHostRequired");
    if (document.querySelector("input[data-network-port]:invalid")) throw new Error("err.portRange");
    const saved = await saveProfile({ ...profile, updatedAt: new Date().toISOString() });
    const isNew = saved.id !== selectedId();
    if (profile.protocol !== "rustdesk" && password() && (isNew || password() !== storedPassword)) { await savePassword(saved.id, password()); storedPassword = password(); }
    if (profile.protocol !== "rustdesk" && gatewayPassword() && (isNew || gatewayPassword() !== storedGatewayPassword)) { await saveGatewayPassword(saved.id, gatewayPassword()); storedGatewayPassword = gatewayPassword(); }
    setProfiles((items) => [saved, ...items.filter((item) => item.id !== saved.id)]);
    setCurrent(saved); setSelectedId(saved.id); setDirty(false);
    return saved;
  };
  const save = async () => {
    try { await persist(); setStatus({ key: "state.saved" }); }
    catch (error) { setStatus({ key: "state.saveFailed", error }); }
  };
  const remove = async () => {
    const id = selectedId();
    if (!id || !(await confirmDialog(t("confirm.delete")))) return;
    try {
      await deleteProfile(id); setProfiles((items) => items.filter((item) => item.id !== id));
      newProfile(); setStatus({ key: "state.deleted" });
    } catch (error) { setStatus({ key: "state.deleteFailed", error }); }
  };
  /** Legt ein Startsymbol aufs Schreibtisch; ungesicherte Änderungen werden
   *  vorher gespeichert, damit Name und Ziel der Verknüpfung stimmen. */
  const addShortcut = async () => {
    try {
      const saved = await persist();
      const file = await createDesktopShortcut(saved.id);
      setStatus({ key: "state.shortcutCreated", name: file.replace(/\.app$/, "") });
    } catch (error) { setStatus({ key: "state.shortcutFailed", error }); }
  };
  const connect = async () => {
    setStatus({ key: "state.connecting" });
    let profile: RemoteProfile | undefined;
    try {
      profile = await persist();
      if (profile.protocol === "vnc") {
        if (profile.pc?.direct && !await startPc(profile)) { setStatus({key:"state.linkDeclined"}); return; }
        await openVncWindow(profile);
        setStatus({ key: "state.vncWindowOpened", name: profile.name });
      } else if (["ssh", "sftp", "mosh"].includes(profile.protocol)) {
        await openTerminalWindow(profile);
        setStatus({ key: "state.connected", name: profile.name });
      } else {
        await launchExternal(profile);
      }
    }
    catch (error) { setStatus({ key: "state.connectFailed", error }); void recheckAfterFailure(profile, error); }
  };
  createEffect(() => { document.title = dirty() ? "• RemoteDeskRDP" : "RemoteDeskRDP"; });

  const themeTitle = () => t("side.themeTitle", { label: t(`theme.${getThemeMode()}`) });
  const langTitle = () => t("side.langTitle", { label: t(`lang.${getLangMode()}`) });

  return <main class="app-shell" classList={{ "vnc-window": isVncWindow, "ssh-window": isTerminalWindow }}>
    <Show when={bootState()}>
      <div class="boot-screen" role="dialog" aria-modal="true">
        <section class="section-card">
          <h2>{t(bootState())}</h2>
          <Show when={bootState()==="pc.prompt"}>
            <p>{bootTarget()}</p>
            <form onSubmit={e=>{ e.preventDefault(); const el=e.currentTarget.querySelector("input")!; answer?.(el.value); el.value=""; }}>
              <input ref={el=>queueMicrotask(()=>el.focus())} type="password" required autocomplete="off" aria-label="LUKS"/>
              <button type="submit" class="connect">{t("pc.unlock")}</button>
            </form>
          </Show>
          <button class="secondary" onClick={()=>{cancelled=true;answer?.(null);}}>{t("vnc.cancel")}</button>
        </section>
      </div>
    </Show>
    <aside class="sidebar">
      <div class="brand"><div class="brand-mark">◫</div><div><strong>RemoteDeskRDP</strong><span>{t("brand.subtitle")}</span></div></div>
      <div class="side-label">{t("side.connections")}</div>
      <div class="profile-list">
        <For each={profiles()}>{(profile) => <button classList={{ profile: true, selected: profile.id === selectedId() }} onClick={() => selectProfile(profile)}>
          <span class="dot"></span><span class="profile-copy"><strong>{profile.name}</strong><small>{profile.protocol.toUpperCase()} · {profile.host || t("side.notConfigured")}</small></span>
        </button>}</For>
        <Show when={profiles().length === 0}><div class="empty-list">{t("side.empty")}</div></Show>
      </div>
      <div class="side-footer">
        <button onClick={newProfile}>{t("side.newProfile")}</button>
        <button class="quiet" onClick={() => void openVmDesklet().catch(error => infoDialog(String(error)))}>{t("desklet.open")}</button>
        <button class="quiet" onClick={() => setHelpOpen(true)}>{t("side.help")}</button>
        <button class="quiet" onClick={() => setLicenseOpen(true)}>{t("side.license")}</button>
        <button class="quiet" onClick={() => setSettingsOpen(true)}>{t("side.settings")}</button>
        <div class="side-switches">
          <button class="quiet switch-btn" title={themeTitle()} aria-label={themeTitle()} onClick={cycleThemeMode}>{themeIcon(getThemeMode())}</button>
          <button class="quiet switch-btn" title={langTitle()} aria-label={langTitle()} onClick={cycleLangMode}>{langIcon(getLangMode())}</button>
        </div>
      </div>
    </aside>

    <section class="editor">
      <header class="topbar"><div><span class="eyebrow">{t("top.eyebrow")}</span><h1>{current().name || t("top.untitled")}</h1></div><div class="status-chip"><span></span>{statusText()}</div></header>
      <Show when={isTerminalWindow && ["ssh", "sftp", "mosh"].includes(current().protocol)}><section class="ssh-session"><header><div><span class="eyebrow">{current().protocol.toUpperCase()}</span><h2>{current().name}</h2></div><button class="secondary" onClick={() => void closeSsh()}>{t("ssh.disconnect")}</button></header><div class="ssh-frame"><SshTerminal profile={current()} /></div></section></Show>
      <Show when={vncSession()}>{(session) => <section class="vnc-session"><header><div><span class="eyebrow">VNC</span><h2>{session().profile.name}</h2></div><button class="secondary" onClick={closeVnc}>{t("vnc.disconnect")}</button></header><div class="vnc-frame"><div class="vnc-display" ref={(element) => { vncDisplay = element; }} /><Show when={vncCredentialsNeeded()}><form class="vnc-auth" onSubmit={submitVncCredentials}><h3>{t("vnc.passwordRequired")}</h3><p>{t("vnc.passwordHelp", { name: session().profile.name })}</p><input type="password" value={vncPassword()} onInput={(event) => setVncPassword(event.currentTarget.value)} autofocus /><label class="vnc-save-password"><input type="checkbox" checked={vncSavePassword()} onChange={(event) => setVncSavePassword(event.currentTarget.checked)} />{t("vnc.savePassword")}</label><div><button type="button" class="secondary" onClick={cancelVncCredentials}>{t("vnc.cancel")}</button><button class="connect" type="submit">{t("action.connect")}</button></div></form></Show></div></section>}</Show>
      <div class="editor-scroll" classList={{ hidden: !!vncSession() || isVncWindow || isTerminalWindow }}>
        <Show when={localNetworkDenied()}>
            <div class="notice" role="alert">
              <p>{t("localNetwork.denied")}</p>
              <div class="notice-actions">
                <button class="secondary small" onClick={() => void openLocalNetworkSettings().catch(() => {})}>{t("localNetwork.openSettings")}</button>
                <button class="secondary small" onClick={() => void recheckLocalNetwork()}>{t("localNetwork.recheck")}</button>
                <button class="secondary small" onClick={() => setLocalNetworkDenied(null)}>{t("localNetwork.dismiss")}</button>
              </div>
            </div>
        </Show>
        <section class="identity-card">
          <div class="field-grid">
            <label class="wide"><span>{t("field.name")}</span><input value={current().name} onInput={(event) => update("name", event.currentTarget.value)} placeholder={t("field.namePlaceholder")} /></label>
            <label><span>{t("field.protocol")}</span><select value={current().protocol} onChange={(event) => { const next = event.currentTarget.value as Protocol;
              if ((next === "rustdesk") !== (current().protocol === "rustdesk")) {
                ++secretLoadGeneration;
                update("host", "");
                setGatewayPassword("");
              }
              if (next !== current().protocol) {
                update("folderMode","off");
                update("audioSsh","");
                update("krdpAudioSsh","");
                update("cupsSsh","");
                update("rdpTarget","other");
                update("shareGuest","");
                update("shareWrite",false);
                update("resizeGuest","");
                update("resizeOutput","");
                update("pc",emptyProfile().pc);
              }
              if (next === "vrde") {
                update("entraId", false);
                update("gatewayEnabled", false);
                if (current().rdpTcpPort === 3389) update("rdpTcpPort", 5001);
                if (current().vmWait === 30) update("vmWait", 3);
              }
              if (!(graphicalRdp() && ["vrde","rdp"].includes(next))) setPassword("");
              update("protocol", next); setRevealPassword(false); }}><option value="rdp">{t("protocol.rdp")}</option><option value="vrde">{t("protocol.vrde")}</option><option value="rustdesk">{t("protocol.rustdesk")}</option><option value="vnc">{t("protocol.vnc")}</option><option value="ssh">{t("protocol.ssh")}</option><option value="sftp">{t("protocol.sftp")}</option><option value="mosh">{t("protocol.mosh")}</option></select></label>
            <Show when={current().protocol === "rdp"}>
              <label class="wide"><span>{t("target.label")}</span>
                <select value={current().rdpTarget} onChange={event => {
                  update("rdpTarget",event.currentTarget.value as RemoteProfile["rdpTarget"]);
                  update("cupsSsh","");
                }}>
                  <option value="other">{t("target.other")}</option>
                  <option value="windows">Windows</option>
                  <option value="gnome">Linux · GNOME Remote Desktop</option>
                  <option value="xrdp">Linux · xRDP</option>
                  <option value="krdp">Linux · KDE KRDP</option>
                </select>
              </label>
            </Show>
            <label class="wide"><span>{t(current().protocol === "rustdesk" ? "field.rustdeskId" : "field.host")}</span><input value={current().host} onInput={(event) => update("host", event.currentTarget.value)} placeholder={current().protocol === "rustdesk" ? "123 456 789" : t("field.hostPlaceholder")} /></label>
            <Show when={current().protocol !== "vnc" && current().protocol !== "rustdesk"}><label><span>{t("field.username")}</span><input value={current().username} onInput={(event) => update("username", event.currentTarget.value)} placeholder={current().entraId ? t("field.entraIdUser") : t("field.optional")} /></label>
              <Show when={graphicalRdp()}>
              <label><span>{t("field.domain")}</span><input value={current().domain} disabled={current().entraId} onInput={(event) => update("domain", event.currentTarget.value)} placeholder={t("field.optional")} /></label>
              <label class="wide"><span>{t("field.password")}</span><div class="password-input"><input type={revealPassword() ? "text" : "password"} value={password()} disabled={current().entraId} onInput={(event) => setPassword(event.currentTarget.value)} placeholder={t("field.passwordPlaceholder")} /><button type="button" disabled={current().entraId} onClick={() => setRevealPassword((value) => !value)}>{revealPassword() ? t("action.hide") : t("action.reveal")}</button><Show when={password()}><button type="button" onClick={() => void clearPassword()}>{t("action.remove")}</button></Show></div><small>{current().entraId ? t("field.entraIdPasswordNote") : t("field.passwordNote")}</small></label></Show>
              </Show>
          </div>
          <Show when={current().protocol === "rdp"}><div class="identity-toggle"><Toggle label={t("session.entraId")} checked={current().entraId} onChange={(value) => update("entraId", value)} /><Show when={current().entraId}><small>{t("session.entraIdNote")}</small></Show></div></Show>
        </section>

        <Show when={["rdp","vnc"].includes(current().protocol)}>
          <section class="section-card pc-options">
            <Toggle label={t("pc.direct")} checked={!!current().pc?.direct} onChange={direct => changePc({direct})} />
            <Show when={current().pc?.direct}>
              <div class="field-grid">
                <label><span>{t("pc.directMac")}</span><input placeholder="00:11:22:33:44:55" value={config().mac} onInput={e=>changePc({mac:e.currentTarget.value.trim()})}/></label>
                <label><span>{t("pc.broadcast")}</span><input placeholder="192.168.8.255" value={config().broadcast} onInput={e=>changePc({broadcast:e.currentTarget.value.trim()})}/></label>
              </div>
              <p>{t("pc.directNote")}</p>
            </Show>
          </section>
        </Show>
        <Show when={current().protocol==="rustdesk" && !current().vmSsh}>
          <section class="section-card pc-options">
            <div class="section-head"><h2>{t("pc.title")}</h2></div>
            <label class="select-label">{t("pc.system")}
              <select value={config().system} onChange={e=>changePc(e.currentTarget.value ? {system:e.currentTarget.value,delay:15} : {system:"",mac:"",broadcast:"",unlock:"",delay:0})}>
                <option value="">{t("vm.off")}</option>
                <For each={profiles().filter(p=>p.protocol==="ssh" && p.id!==current().id)}>{p=>
                  <option value={p.id} selected={config().system===p.id}>{p.name} · {p.host}:{p.sshPort}</option>}</For>
              </select>
            </label>
            <Show when={config().system}>
              <div class="field-grid">
                <label><span>{t("pc.mac")}</span><input placeholder="00:11:22:33:44:55" value={config().mac} onInput={e=>changePc({mac:e.currentTarget.value.trim()})}/></label>
                <label><span>{t("pc.broadcast")}</span><input placeholder="192.168.8.255" value={config().broadcast} onInput={e=>changePc({broadcast:e.currentTarget.value.trim()})}/></label>
                <label><span>{t("pc.early")}</span><select value={config().unlock} onChange={e=>changePc({unlock:e.currentTarget.value})}>
                  <option value="">{t("vm.off")}</option>
                  <For each={profiles().filter(p=>p.protocol==="ssh" && p.id!==config().system && p.id!==current().id)}>{p=>
                    <option value={p.id} selected={config().unlock===p.id}>{p.name} · {p.host}:{p.sshPort}</option>}</For>
                </select></label>
                <label><span>{t("pc.delay")}</span><input type="number" min="0" max="600" value={config().delay} onInput={e=>changePc({delay:Number(e.currentTarget.value)})}/></label>
              </div>
              <p>{t("pc.note")}</p>
            </Show>
          </section>
        </Show>
        <Show when={["rustdesk", "rdp", "vrde", "vnc"].includes(current().protocol) && !(current().protocol==="rustdesk" && config().system)}>
          <section class="section-card vm-options">
            <div class="section-head"><div><span class="eyebrow">VirtualBox</span><h2>{t("vm.title")}</h2></div></div>
            <label class="select-label">{t("vm.host")}
              <select value={current().vmSsh} onChange={e => update("vmSsh", e.currentTarget.value)}>
                <option value="">{t("vm.off")}</option>
                <For each={profiles().filter(p => p.protocol === "ssh" && p.id !== current().id)}>{p =>
                  <option value={p.id} selected={p.id === current().vmSsh}>{p.name} · {p.host}</option>}</For>
                <Show when={current().vmSsh && !profiles().some(p => p.protocol === "ssh" && p.id === current().vmSsh)}>
                  <option selected value={current().vmSsh}>{t("err.vmConfig")}</option>
                </Show>
              </select>
            </label>
            <p>{t("vm.help")}</p>
            <Show when={current().vmSsh}>
              <label>{t("vm.name")}<input value={current().vmName} onInput={e => update("vmName", e.currentTarget.value)} /></label>
              <Show when={current().protocol === "rustdesk"}>
                <label class="select-label">{t("vm.console")}
                  <select value={current().vmConsole} onChange={e => update("vmConsole", e.currentTarget.value)}>
                    <option value="">{t("vm.off")}</option>
                    <For each={profiles().filter(p => ["rdp","vrde"].includes(p.protocol) && p.id !== current().id)}>{p =>
                      <option selected={current().vmConsole === p.id} value={p.id}>{p.name} · {p.host}:{p.rdpTcpPort}</option>}</For>
                  </select>
                </label>
                <Show when={current().vmConsole}>
                  <label class="select-label">{t("vm.guest")}
                    <select value={current().vmGuest} onChange={e => update("vmGuest", e.currentTarget.value)}>
                      <option value="">{t("vm.manual")}</option>
                      <For each={profiles().filter(p => p.protocol === "ssh" && p.id !== current().vmSsh && p.id !== current().id)}>{p =>
                        <option selected={current().vmGuest === p.id} value={p.id}>{p.name} · {p.host}:{p.sshPort}</option>}</For>
                    </select>
                  </label>
                  <p>{t("vm.instructions")}</p>
                </Show>
              </Show>
              <label>{t(current().protocol === "rustdesk" && current().vmConsole ? "vm.delay" : "vm.wait")}<input type="number" min="0" max="600" value={current().vmWait} onInput={e => update("vmWait", Number(e.currentTarget.value))} /></label>
              <Toggle label={t("vm.stop")} checked={current().vmStop} onChange={v => update("vmStop", v)} />
              <Show when={current().vmStop}><p>{t("vm.note")}</p></Show>
            </Show>
          </section>
        </Show>

        <Show when={current().protocol !== "rustdesk"} fallback={
          <section class="section-card rustdesk-options">
            <div class="section-head"><div><span class="eyebrow">RustDesk</span><h2>{t("rustdesk.title")}</h2></div></div>
            <label class="select-label"><span>{t("rustdesk.mode")}</span>
              <select value={current().rustdeskMode} onChange={(e) => update("rustdeskMode", e.currentTarget.value as RemoteProfile["rustdeskMode"])}>
                <For each={rustdeskModes}>{mode => <option value={mode}>{t("rustdesk." + mode)}</option>}</For>
              </select>
            </label>
            <p>{t("rustdesk.hint." + current().rustdeskMode)}</p>
            <Show when={current().rustdeskMode === "desktop"}>
            <label class="select-label"><span>{t("display.wayland")}</span>
              <select value={current().resizeGuest || ""} onChange={e => {update("resizeGuest", e.currentTarget.value); update("resizeOutput","");}}>
                <option value="">{t("vm.off")}</option>
                <For each={profiles().filter(p => p.protocol === "ssh" && p.id !== current().vmSsh)}>{g =>
                  <option value={g.id} selected={current().resizeGuest === g.id}>{g.name} · {g.username}@{g.host}</option>
                }</For>
              </select>
              <small>{t("display.remoteNote")}</small>
            </label>
              <Show when={current().resizeGuest}>
                <label><span>{t("display.output")}</span>
                  <input value={current().resizeOutput || ""} placeholder={t("display.autoOutput")} onInput={e => update("resizeOutput", e.currentTarget.value.trim())} />
                </label>
              </Show>
            </Show>
            <div class="toggle-grid">
              <Toggle label={t("rustdesk.relay")} checked={current().rustdeskRelay} onChange={v => update("rustdeskRelay", v)} />
              <Toggle label={t("rustdesk.approval")} checked={current().rustdeskApproval} onChange={v => update("rustdeskApproval", v)} />
              <Toggle label={t("rustdesk.confirm")} checked={current().rustdeskConfirm} onChange={v => update("rustdeskConfirm", v)} />
              <Toggle label={t("rustdesk.minimize")} checked={current().rustdeskMinimize} onChange={v => update("rustdeskMinimize", v)} />
            </div>
            <p>{t("rustdesk.note")}</p>
          </section>
        }>
        <Show when={!vrde()} fallback={
          <section class="section-card">
            <div class="port-row"><Port profileId={current().id} label={t("vrde.port")} value={current().rdpTcpPort} onChange={v => update("rdpTcpPort", v)} />
              <Toggle label={t("transport.autoReconnect")} checked={current().autoReconnect} onChange={v => update("autoReconnect",v)} />
            </div><p>{t("vrde.help")}</p>
          </section>
        }>
        <section class="section-card"><div class="section-head"><div><span class="eyebrow">{t("transport.eyebrow")}</span><h2>{t("transport.title")}</h2></div><span class="secure-note">{t("transport.fallback")}</span></div>
          <Show when={current().protocol === "rdp"} fallback={<Show when={current().protocol === "vnc"} fallback={<><div class="port-row"><Port profileId={current().id} label={t("terminal.port")} value={current().sshPort} onChange={(value) => update("sshPort", value)} /><label class="port"><span>{t("ssh.terminal")}</span><select value={current().sshTerminal} onChange={(event) => update("sshTerminal", event.currentTarget.value)}><option value="xterm-256color">{t("ssh.terminal.xterm256")}</option><option value="xterm">{t("ssh.terminal.xterm")}</option><option value="screen-256color">{t("ssh.terminal.screen")}</option><option value="tmux-256color">{t("ssh.terminal.tmux")}</option><option value="vt100">{t("ssh.terminal.vt100")}</option><option value="linux">{t("ssh.terminal.linux")}</option></select></label></div><p>{current().protocol === "sftp" ? t("sftp.note") : current().protocol === "mosh" ? t("mosh.note") : t("ssh.terminalNote")}</p></>}><div class="port-row"><Port profileId={current().id} label="VNC" value={current().vncPort} onChange={(value) => update("vncPort", value)} /></div><p>{t("vnc.note")}</p></Show>}><div class="port-row"><Port profileId={current().id} label="RDP TCP" value={current().rdpTcpPort} onChange={(value) => update("rdpTcpPort", value)} /><Port profileId={current().id} label="RDP UDP" value={current().rdpUdpPort} onChange={(value) => update("rdpUdpPort", value)} /><Toggle label={t("transport.udpPreferred")} checked={current().udpPreferred} onChange={(value) => update("udpPreferred", value)} /><Toggle label={t("transport.autoReconnect")} checked={current().autoReconnect} onChange={(value) => update("autoReconnect", value)} /></div><p>{t("transport.note")}</p></Show>
          <Show when={current().protocol === "ssh"}>
            <button type="button" class="secondary" disabled={!current().host.trim()} onClick={() => setupKey(current())}>{t("ssh.keySetup")}</button>
            <div class="x11-settings">
              <Toggle label={t("ssh.x11.enable")} checked={current().x11Forwarding} onChange={(value) => update("x11Forwarding", value)} />
              <Show when={!current().x11Forwarding}>
                <label class="x11-command"><span>{t("ssh.command")}</span><input value={current().sshCommand} onInput={(event) => update("sshCommand", event.currentTarget.value)} placeholder={t("ssh.commandPlaceholder")} /><small>{t("ssh.commandNote")}</small></label>
                <Show when={current().sshCommand.trim()}>
                  <Toggle label={t("ssh.commandDetached")} checked={current().sshCommandDetached} onChange={(value) => update("sshCommandDetached", value)} />
                  <Show when={current().sshCommandDetached}>
                    <Toggle label={t("ssh.closeAfterLaunch")} checked={current().sshCloseAfterLaunch} onChange={(value) => update("sshCloseAfterLaunch", value)} />
                    <p>{t("ssh.commandDetachedNote")}</p>
                  </Show>
                </Show>
              </Show>
              <Show when={current().x11Forwarding}>
                <label class="x11-command"><span>{t("ssh.x11.command")}</span><input value={current().x11Command} onInput={(event) => update("x11Command", event.currentTarget.value)} placeholder={t("ssh.x11.commandPlaceholder")} /><small>{t("ssh.x11.commandNote")}</small></label>
                <Toggle label={t("ssh.x11.closeXquartz")} checked={current().x11CloseXquartz} onChange={(value) => update("x11CloseXquartz", value)} />
                <p>{t("ssh.x11.note")}</p>
              </Show>
            </div>
          </Show>
        </section>
        </Show>
        </Show>
        <Show when={current().protocol === "rdp"}><section class="section-card"><div class="section-head"><div><span class="eyebrow">{t("gateway.eyebrow")}</span><h2>{t("gateway.title")}</h2></div></div>
          <Toggle label={t("gateway.enable")} checked={current().gatewayEnabled} onChange={(value) => update("gatewayEnabled", value)} />
          <Show when={current().gatewayEnabled}>
            <div class="field-grid">
              <label class="wide"><span>{t("gateway.host")}</span><input value={current().gatewayHost} onInput={(event) => update("gatewayHost", event.currentTarget.value)} placeholder="gateway.example.net" /><small>{t("gateway.hostNote")}</small></label>
              <Port profileId={current().id} label={t("gateway.port")} value={current().gatewayPort} onChange={(value) => update("gatewayPort", value)} />
              <label><span>{t("gateway.username")}</span><input value={current().gatewayUsername} onInput={(event) => update("gatewayUsername", event.currentTarget.value)} placeholder={t("gateway.sameAsSession")} /></label>
              <label><span>{t("gateway.domain")}</span><input value={current().gatewayDomain} onInput={(event) => update("gatewayDomain", event.currentTarget.value)} placeholder={t("gateway.sameAsSession")} /></label>
              <label class="wide"><span>{t("gateway.password")}</span><div class="password-input"><input type={revealGatewayPassword() ? "text" : "password"} value={gatewayPassword()} onInput={(event) => setGatewayPassword(event.currentTarget.value)} placeholder={t("gateway.sameAsSession")} /><button type="button" onClick={() => setRevealGatewayPassword((value) => !value)}>{revealGatewayPassword() ? t("action.hide") : t("action.reveal")}</button><Show when={gatewayPassword()}><button type="button" onClick={() => void clearGatewayPassword()}>{t("action.remove")}</button></Show></div><small>{t("gateway.passwordNote")}</small></label>
            </div>
            <p>{t("gateway.note")}</p>
          </Show>
        </section></Show>

        <Show when={graphicalRdp()}><section class="section-card"><div class="section-head"><div><span class="eyebrow">{t("display.eyebrow")}</span><h2>{t("display.title")}</h2></div></div>
          <Show when={!krdp()}><div class="toggle-grid"><Toggle label={t("display.multimon")} checked={useMultimon()} onChange={(value) => { update("multimon", value); if (!value) update("monitors", ""); }} /></div></Show>
          <Show when={useMultimon()}>
            <label><span>{t("display.monitors")}</span><div class="password-input"><input value={current().monitors} onInput={(event) => update("monitors", event.currentTarget.value)} placeholder={t("display.monitorsAll")} /><button type="button" disabled={monitorsLoading()} onClick={() => void detectMonitors()}>{t("display.detectMonitors")}</button></div></label>
            <Show when={monitors().length > 0}>
              <div class="preset-row"><For each={monitors()}>{(monitor) => <button type="button" classList={{ preset: true, active: selectedMonitorIds().includes(String(monitor.id)) }} onClick={() => toggleMonitor(monitor.id)} title={`${monitor.width}×${monitor.height} @ ${monitor.x},${monitor.y}`}>{`${monitor.id}: ${monitor.name}${monitor.primary ? " ★" : ""}`}</button>}</For></div>
            </Show>
            <p>{t("display.multimonNote")}</p>
          </Show>
          <Show when={!useMultimon()}>
          <label class="select-label"><span>{t("display.mode")}</span><select value={current().displayMode} onChange={(event) => update("displayMode", event.currentTarget.value as DisplayMode)}>
            <option value="window">{t("display.mode.window")}</option>
            <option value="workarea">{t("display.mode.workarea")}</option>
            <option value="fullscreen">{t("display.mode.fullscreen")}</option>
          </select></label>
          <Show when={current().displayMode === "window"}>
            <div class="port-row">
              <Pixels label={t("display.width")} value={current().width} onChange={(value) => update("width", value)} />
              <Pixels label={t("display.height")} value={current().height} onChange={(value) => update("height", value)} />
            </div>
            <div class="preset-row"><For each={resolutionPresets}>{(preset) => <button type="button" classList={{ preset: true, active: current().width === preset.width && current().height === preset.height }} onClick={() => { update("width", preset.width); update("height", preset.height); }}>{preset.label}</button>}</For></div>
          </Show>
          </Show>
          <label class="select-label"><span>{t("display.resize")}</span><select value={current().resizeBehavior} onChange={(event) => update("resizeBehavior", event.currentTarget.value as ResizeBehavior)}>
            <option value="dynamic">{t("display.resize.dynamic")}</option>
            <option value="scale" disabled={useMultimon()}>{t("display.resize.scale")}</option>
            <option value="fixed">{t("display.resize.fixed")}</option>
          </select></label>
          <Show when={vrde() && !useMultimon() && current().resizeBehavior === "scale"}>
            <label class="select-label"><span>{t("display.wayland")}</span>
              <select value={current().resizeGuest || ""} onChange={e => update("resizeGuest", e.currentTarget.value)}>
                <option value="">{t("vm.off")}</option>
                <For each={profiles().filter(p => p.protocol === "ssh" && p.id !== current().vmSsh)}>{g =>
                  <option value={g.id} selected={current().resizeGuest === g.id}>{g.name} · {g.username}@{g.host}</option>
                }</For>
              </select>
              <small>{t("display.waylandNote")}</small>
            </label>
          </Show>
          <label class="select-label"><span>{t("display.depth")}</span><select value={restrictedDepth() && current().colorDepth !== "32" ? "auto" : current().colorDepth} onChange={(event) => update("colorDepth", event.currentTarget.value as ColorDepth)}>
            <option value="auto">{t("display.depth.auto")}</option>
            <option value="32">{t("display.depth.32")}</option>
            <option hidden={restrictedDepth()} disabled={restrictedDepth()} value="24">{t("display.depth.24")}</option>
            <option hidden={restrictedDepth()} disabled={restrictedDepth()} value="16">{t("display.depth.16")}</option>
            <option hidden={restrictedDepth()} disabled={restrictedDepth()} value="15">{t("display.depth.15")}</option>
            <option hidden={restrictedDepth()} disabled={restrictedDepth()} value="8">{t("display.depth.8")}</option>
          </select></label>
          <div class="port-row">
            <label class="select-label"><span>{t("display.scale")}</span><select value={String(current().scale)} onChange={(event) => update("scale", Number(event.currentTarget.value))}>
              <option value="0">{t("display.scale.auto")}</option>
              <option value="100">100 %</option>
              <option value="140">140 %</option>
              <option value="180">180 %</option>
            </select></label>
            <label class="select-label"><span>{t("display.scaleDesktop")}</span><select value={String(current().scaleDesktop)} onChange={(event) => update("scaleDesktop", Number(event.currentTarget.value))}>
              <option value="0">{t("display.scale.auto")}</option>
              <For each={[100, 125, 150, 175, 200, 250, 300, 400, 500]}>{(value) => <option value={String(value)}>{value} %</option>}</For>
            </select></label>
          </div>
          <p>{t(krdp() ? "display.krdpDepth" : restrictedDepth() ? "display.gnomeDepth" : "display.depthNote")}</p>
          <p>{t(krdp() ? "display.krdpResize" : "display.resizeNote")}</p>
          <p>{t("display.scaleNote")}</p>
        </section></Show>

        <Show when={graphicalRdp()}><section class="section-card"><div class="section-head"><div><span class="eyebrow">{t("locale.eyebrow")}</span><h2>{t("locale.title")}</h2></div></div>
          <div class="field-grid">
            <label><span>{t("locale.keyboard")}</span><input list="keyboard-layouts" value={current().keyboardLayout} onInput={(event) => update("keyboardLayout", event.currentTarget.value)} placeholder={t("locale.automatic")} /></label>
            <label><span>{t("locale.timezone")}</span><input list="windows-timezones" value={current().timezone} onInput={(event) => update("timezone", event.currentTarget.value)} placeholder={t("locale.automatic")} /></label>
          </div>
          <datalist id="keyboard-layouts"><For each={keyboardLayouts}>{(layout) => <option value={layout.id}>{layout.label}</option>}</For></datalist>
          <datalist id="windows-timezones"><For each={windowsTimezones}>{(zone) => <option value={zone} />}</For></datalist>
          <p>{t("locale.note")}</p>
          <div class="field-grid">
            <label class="wide"><span>{t("locale.remap")}</span>
              <input spellcheck={false} value={current().keyboardRemap} placeholder="41=86,86=41"
                onInput={event => update("keyboardRemap", event.currentTarget.value)} />
              <small>{t("locale.remapHint")}</small>
            </label>
            <label class="wide"><span>{t("locale.extra")}</span>
              <textarea rows={4} spellcheck={false} value={current().extraRdpArgs} placeholder={"+fonts\n-wallpaper"}
                onInput={event => update("extraRdpArgs", event.currentTarget.value)} />
              <small>{t("locale.extraHint")}</small>
            </label>
          </div>
        </section></Show>

        <Show when={desktopShares() || vrde() || current().protocol==="rustdesk"}><section class="section-card"><div class="section-head"><div><span class="eyebrow">{t("session.eyebrow")}</span><h2>{t("session.title")}</h2></div><span class="keychain">{t("session.keychain")}</span></div>
          <Show when={graphicalRdp()}><div class="toggle-grid">
            <Toggle label={t("session.clipboard")} checked={current().clipboard} onChange={(value) => update("clipboard", value)} />
            <Show when={!krdp()}><Toggle label={t("session.audio")} checked={current().audio} onChange={(value) => update("audio", value)} /></Show>
            <Show when={!vrde() && !linuxRdp()}>
              <Toggle label={t("session.printer")} checked={current().printer} onChange={(value) => update("printer", value)} />
              <Toggle label={t("session.smartcard")} checked={current().smartcard} onChange={(value) => update("smartcard", value)} />
              <Toggle label={t("session.video")} checked={current().video} onChange={(value) => update("video", value)} />
              <Toggle label={t("session.admin")} checked={current().adminSession} onChange={(value) => update("adminSession", value)} />
            </Show>
            <Show when={!vrde() && current().rdpTarget !== "krdp"}>
              <Toggle label={t("session.microphone")} checked={current().microphone} onChange={(value) => update("microphone", value)} />
            </Show>
          </div></Show>
          <Show when={krdp()}>
            <p>{t("session.krdpNote")}</p>
            <div class="shares">
              <label class="select-label">{t("audio.krdpTitle")}
                <select value={current().krdpAudioSsh} onChange={e => update("krdpAudioSsh", e.currentTarget.value)}>
                  <option value="">{t("vm.off")}</option>
                  <For each={audioHosts()}>{p =>
                    <option value={p.id} selected={p.id === current().krdpAudioSsh}>{p.name} · {p.username}@{p.host}</option>
                  }</For>
                  <Show when={current().krdpAudioSsh && !audioHosts().some(p => p.id === current().krdpAudioSsh)}>
                    <option selected value={current().krdpAudioSsh}>{t("audio.krdpError")}</option>
                  </Show>
                </select>
              </label>
              <p>{t("audio.krdpHelp")}</p>
              <Show when={audioHosts().find(p => p.id === current().krdpAudioSsh)}>{guest =>
                <button class="secondary small" onClick={() => setupKey(guest())}>{t("ssh.keySetup")}</button>
              }</Show>
            </div>
          </Show>
          <Show when={linuxRdp()}>
            <div class="shares">
              <label class="select-label">{t("cups.title")}
                <select value={current().cupsSsh} onChange={e => update("cupsSsh",e.currentTarget.value)}>
                  <option value="">{t("vm.off")}</option>
                  <For each={matchingSshProfiles()}>{p =>
                    <option value={p.id} selected={p.id === current().cupsSsh}>{p.name} · {p.username}@{p.host}</option>
                  }</For>
                  <Show when={current().cupsSsh && !matchingSshProfiles().some(p => p.id === current().cupsSsh)}>
                    <option selected value={current().cupsSsh}>{t("cups.target")}</option>
                  </Show>
                </select>
              </label>
              <p>{t("cups.help")}</p>
              <Show when={current().cupsSsh}>
                <label class="select-label">{t("cups.device")}
                  <select value={current().macPrinter} onChange={e => update("macPrinter",e.currentTarget.value)}>
                    <option value="">{t("cups.choose")}</option>
                    <For each={macPrinters()}>{name =>
                      <option value={name} selected={name === current().macPrinter}>{name}</option>
                    }</For>
                  </select>
                </label>
                <button class="secondary small" onClick={refreshPrinters}>{t("cups.refresh")}</button>
              </Show>
            </div>
          </Show>
          <Show when={current().protocol === "rdp" && !krdp() && current().rdpTarget !== "windows" && current().audio}>
            <div class="shares">
              <label class="select-label">{t("audio.title")}
                <select value={current().audioSsh} onChange={event => update("audioSsh",event.currentTarget.value)}>
                  <option value="">{t("vm.off")}</option>
                  <For each={matchingSshProfiles()}>{p =>
                    <option value={p.id} selected={p.id === current().audioSsh}>{p.name} · {p.username}@{p.host}</option>
                  }</For>
                  <Show when={current().audioSsh && !matchingSshProfiles().some(p => p.id === current().audioSsh)}>
                    <option selected value={current().audioSsh}>{t("audio.target")}</option>
                  </Show>
                </select>
              </label>
              <p>{t("audio.help")}</p>
              <Show when={matchingSshProfiles().find(p => p.id === current().audioSsh)}>{guest =>
                <div class="actions">
                  <button class="secondary small" onClick={() => setupKey(guest())}>{t("ssh.keySetup")}</button>
                  <button class="secondary small" disabled={audioBusy()} onClick={() => audioStep("test")}>{t("audio.test")}</button>
                  <button class="secondary small" disabled={audioBusy()} onClick={() => audioStep("persist")}>{t("audio.persist")}</button>
                </div>
              }</Show>
            </div>
          </Show>
          <div class="shares">
            <Show when={desktopShares()}>
              <label class="select-label">{t("shares.mode")}
                <select value={folderMode()} onChange={event => {
                  update("folderMode", event.currentTarget.value as RemoteProfile["folderMode"]);
                  update("shareWrite", false);
                }}>
                  <option value="off">{t("vm.off")}</option>
                  <Show when={nativeDrives()}><option value="native" selected={folderMode() === "native"}>{t("shares.native")}</option></Show>
                  <option value="sshfs">SSHFS</option>
                </select>
              </label>
              <Show when={sshShares()}><p>{t("shares.desktopHelp")}</p></Show>
            </Show>
            <Show when={sshShares()}>
            <label class="select-label">{t(desktopShares() ? "shares.target" : "shares.transport")}
              <select value={current().shareGuest} onChange={event => {
                update("shareGuest",event.currentTarget.value);
                update("shareWrite",false);
              }}>
                <option value="">{t("vm.off")}</option>
                <For each={profiles().filter(p => p.protocol === "ssh" && p.id !== current().id && p.id !== current().vmSsh)}>{guest =>
                  <option value={guest.id} selected={guest.id === current().shareGuest}>SSHFS · {guest.name} · {guest.username}@{guest.host}</option>
                }</For>
                <Show when={current().shareGuest && !profiles().some(p => p.protocol === "ssh" && p.id === current().shareGuest && p.id !== current().vmSsh)}>
                  <option selected value={current().shareGuest}>{t("err.shareTarget")}</option>
                </Show>
              </select>
            </label>
            <Show when={current().shareGuest}>
              <Show when={!desktopShares()}><p>{t(vrde() ? "shares.help" : "pc.shareHelp")}</p></Show>
              <Show when={current().protocol === "rustdesk"}><button class="secondary small" onClick={async()=>{try{await invoke("stop_rustdesk_shares",{profileId:current().id});setStatus({key:"pc.stopped"});}catch(error){setStatus({key:"state.connectFailed",error});}}}>{t("pc.stop")}</button></Show>
              <Show when={profiles().find(p => p.protocol === "ssh" && p.id === current().shareGuest)}>{guest =>
                <button type="button" class="secondary" onClick={() => setupKey(guest())}>{t("ssh.keySetup")}</button>
              }</Show>
              <Toggle label={t("shares.write")} checked={current().shareWrite} onChange={v => update("shareWrite",v)} />
            </Show>
            </Show>
            <Show when={sshShares() ? current().shareGuest : folderMode() === "native"}>
            <div class="shares-head"><span>{t("session.shares")}</span><button class="secondary small" onClick={addFolder}>{t("session.addFolder")}</button></div>
            <Show when={activeFolders().length > 0} fallback={<p class="shares-empty">{t(sshShares() ? "shares.empty" : "session.noShares")}</p>}>
              {/* Keep the input mounted when typing replaces the folder object. */}
              <ul class="share-list"><Index each={activeFolders()}>{(folder, index) => (
                <li>
                  <input value={folder().name} onInput={(event) => renameFolder(index, event.currentTarget.value)} aria-label={t("session.shareName")} />
                  <span title={folder().path}>{folder().path}</span>
                  <button class="danger-quiet" onClick={() => removeFolder(index)} aria-label={t("session.removeShare")}>{t("session.remove")}</button>
                </li>
              )}</Index></ul>
            </Show>
            </Show>
          </div>
          <Show when={graphicalRdp()}>          <label class="select-label"><span>{t("session.certificates")}</span><select value={current().certificateMode} onChange={(event) => update("certificateMode", event.currentTarget.value as RemoteProfile["certificateMode"])}><option value="prompt">{t("session.cert.prompt")}</option><option value="tofu">{t("session.cert.tofu")}</option><option value="ignore">{t("session.cert.ignore")}</option></select></label></Show>
        </section></Show>
      </div>
      <Show when={!vncSession() && !isVncWindow && !isTerminalWindow}><footer class="actionbar"><button type="button" class="danger-quiet" disabled={!selectedId()} onClick={remove}>{t("action.deleteProfile")}</button><div class="actions"><button type="button" class="secondary" disabled={!selectedId()} onClick={addShortcut}>{t("action.desktopShortcut")}</button><button type="button" class="secondary" onClick={save}>{t("action.saveProfile")}</button><button type="button" class="connect" onClick={connect}>{t("action.connect")} <span>→</span></button></div></footer></Show>
    </section>

    <Show when={keyTarget()}>{target =>
      <div class="help-sheet"><section class="help-panel" role="dialog" aria-modal="true" aria-label={t("ssh.keySetup")}>
        <header><h2>{t("ssh.keySetup")}</h2><button onClick={() => setKeyTarget(undefined)}>{t("help.close")}</button></header>
        <div class="help-content">
          <h3>{target().username || t("ssh.localUser")}@{target().host} · {target().sshPort}</h3>
          <p>{t("ssh.keyInfo")}</p>
          <p>{t("ssh.keyVerify")}</p>
          <Show when={!keyRunning()} fallback={<div class="ssh-frame" style={{height:"min(320px, 42vh)"}}><SshTerminal profile={target()} keySetup={keyOS()} /></div>}>
            <label class="select-label">{t("ssh.targetOS")}
              <select value={keyOS()} onChange={e => setKeyOS(e.currentTarget.value === "windows" ? "windows" : "unix")}>
                <option value="unix">Linux / macOS / BSD</option>
                <option value="windows">Windows OpenSSH</option>
              </select>
            </label>
            <Show when={keyOS() === "windows"}><p>{t("ssh.keyWindows")}</p></Show>
            <button class="secondary" onClick={() => setKeyRunning(true)}>{t("ssh.keyStart")}</button>
          </Show>
        </div>
      </section></div>
    }</Show>
    <Show when={helpOpen()}>
      <div class="help-sheet">
        <div class="help-panel">
          <header><div><span class="eyebrow">{t("help.eyebrow")}</span><h2>{t("help.title")}</h2></div><button onClick={() => setHelpOpen(false)}>{t("help.close")}</button></header>
          <div class="help-content">
            {/* Die Abschnitte enthalten Auszeichnungen wie <b> und <ul>. Der Inhalt
                stammt ausschliesslich aus den Woerterbuechern, nie aus Eingaben. */}
            <For each={helpSections}>{(section) => <>
              <h3>{t(`help.${section}.h`)}</h3>
              <div class="help-body" innerHTML={t(`help.${section}.body`)} />
            </>}</For>
          </div>
        </div>
      </div>
    </Show>

    <Show when={settingsOpen()}>
      <div class="help-sheet">
        <div class="help-panel">
          <header><div><span class="eyebrow">{t("settings.eyebrow")}</span><h2>{t("settings.title")}</h2></div><button onClick={() => setSettingsOpen(false)}>{t("help.close")}</button></header>
          <div class="help-content settings-content">
            <Toggle label={t("settings.menuBar")} checked={appSettings().menuBar} onChange={(value) => void changeSettings({ menuBar: value })} />
            <p>{t("settings.menuBarHint")}</p>
            <Toggle label={t("settings.launchAtLogin")} checked={appSettings().launchAtLogin} onChange={(value) => void changeSettings({ launchAtLogin: value })} />
            <p>{t("settings.launchAtLoginHint")}</p>
            <Toggle label={t("settings.deskletAtStartup")} checked={appSettings().deskletAtStartup} onChange={(value) => void changeSettings({ deskletAtStartup: value })} />
            <p>{t("settings.deskletAtStartupHint")}</p>
          </div>
        </div>
      </div>
    </Show>

    <Show when={licenseOpen()}>
      <div class="help-sheet">
        <div class="help-panel">
          <header><div><span class="eyebrow">{t("license.eyebrow")}</span><h2>{t("license.title")}</h2></div><button onClick={() => setLicenseOpen(false)}>{t("license.close")}</button></header>
          <div class="help-content">
            {/* Wie bei der Hilfe: die Auszeichnungen stammen ausschliesslich
                aus den Woerterbuechern, nie aus Eingaben. */}
            <For each={licenseSections}>{(section) => <>
              <h3>{t(`license.${section}.h`)}</h3>
              <div class="help-body" innerHTML={t(`license.${section}.body`)} />
            </>}</For>
          </div>
        </div>
      </div>
    </Show>
  </main>;
}

function Port(props: { profileId: string; label: string; value: number; onChange: (value: number) => void }) {
  return <label class="port"><span>{props.label}</span><div>
    <Show keyed when={props.profileId}>{(_id) =>
      <input type="text" inputMode="numeric" data-network-port required pattern="[0-9]{1,5}"
        value={String(props.value)}
        onFocus={event => event.currentTarget.select()}
        onInput={event => {
          const input = event.currentTarget;
          const port = Number(input.value);
          input.setCustomValidity(port >= 1 && port <= 65535 ? "" : t("err.portRange"));
          if (input.validity.valid) props.onChange(port);
        }} />
    }</Show>
    <b>{t("unit.port")}</b>
  </div></label>;
}
function Pixels(props: { label: string; value: number; onChange: (value: number) => void }) {
  return <label class="port"><span>{props.label}</span><div><input type="number" min="640" max="7680" step="2" value={props.value} onChange={(event) => props.onChange(readPixels(event.currentTarget.value, props.value))} /><b>{t("unit.px")}</b></div></label>;
}
function Toggle(props: { label: string; checked: boolean; onChange: (value: boolean) => void }) {
  return <label class="toggle"><input type="checkbox" checked={props.checked} onChange={(event) => props.onChange(event.currentTarget.checked)} /><span class="switch"><i></i></span><span>{props.label}</span></label>;
}
