import { t } from "./i18n";
export type DisplayMode = "window" | "workarea" | "fullscreen";
export const rustdeskModes = ["desktop", "files", "terminal", "camera", "tunnel"] as const;
export type Protocol = "rdp" | "vrde" | "rustdesk" | "vnc" | "ssh" | "sftp" | "mosh";
export type ResizeBehavior = "dynamic" | "scale" | "fixed";
// FreeRDP nimmt nur diese Werte entgegen und bricht sonst mit einem Argumentfehler ab.
export type ColorDepth = "auto" | "32" | "24" | "16" | "15" | "8";

/** Ein als Laufwerk in die Sitzung gereichter Ordner. */
export type SharedFolder = {
  name: string;
  path: string;
};

export type RemoteProfile = {
  id: string;
  name: string;
  protocol: Protocol;
  pc: {direct?:boolean; system:string; unlock:string; mac:string; broadcast:string; delay:number};
  vmConsole: string; vmGuest: string; vmSsh: string; vmName: string; vmWait: number; vmStop: boolean;
  rustdeskMode: typeof rustdeskModes[number];
  rustdeskRelay: boolean;
  rustdeskApproval: boolean;
  rustdeskConfirm: boolean;
  rustdeskMinimize: boolean;
  host: string;
  username: string;
  domain: string;
  rdpTcpPort: number;
  rdpUdpPort: number;
  vncPort: number;
  sshPort: number;
  sshTerminal: string;
  sshCommand: string;
  sshCommandDetached: boolean;
  sshCloseAfterLaunch: boolean;
  x11Forwarding: boolean;
  x11Command: string;
  x11CloseXquartz: boolean;
  udpPreferred: boolean;
  clipboard: boolean;
  audio: boolean;
  audioSsh: string;
  krdpAudioSsh: string;
  displayMode: DisplayMode;
  width: number;
  height: number;
  resizeBehavior: ResizeBehavior;
  colorDepth: ColorDepth;
  resizeGuest: string; resizeOutput: string; shareGuest: string; shareWrite: boolean; sshFolders: SharedFolder[];
  folderMode: "native" | "off" | "sshfs";
  sharedFolders: SharedFolder[];
  rdpTarget: "other" | "windows" | "gnome" | "xrdp" | "krdp";
  cupsSsh: string;
  macPrinter: string;
  printer: boolean;
  smartcard: boolean;
  video: boolean;
  /** FreeRDPs Wiederverbindung nach kurzem Aussetzer (dort standardmäßig aus). */
  autoReconnect: boolean;
  gatewayEnabled: boolean;
  gatewayHost: string;
  gatewayPort: number;
  gatewayUsername: string;
  gatewayDomain: string;
  microphone: boolean;
  /** Prozent; 0 = Vorgabe des Servers. Erlaubt: 100, 140, 180. */
  scale: number;
  /** Prozent; 0 = Vorgabe. Erlaubt: 100–500. */
  scaleDesktop: number;
  adminSession: boolean;
  entraId: boolean;
  multimon: boolean;
  monitors: string;
  keyboardLayout: string;
  keyboardRemap: string;
  extraRdpArgs: string;
  timezone: string;
  /** @deprecated RemoteApp wurde aus der Oberfläche entfernt; die Felder bleiben,
   *  damit alte Profile unverändert geladen und gespeichert werden können. */
  remoteAppProgram: string;
  /** @deprecated Siehe remoteAppProgram. */
  remoteAppCmd: string;
  /** @deprecated Siehe remoteAppProgram. */
  remoteAppName: string;
  certificateMode: "prompt" | "tofu" | "ignore";
  updatedAt: string;
};

/** Gängige Zielauflösungen; FreeRDP verlangt gerade Werte. */
export const resolutionPresets = [
  { label: "1280 × 800", width: 1280, height: 800 },
  { label: "1440 × 900", width: 1440, height: 900 },
  { label: "1600 × 1000", width: 1600, height: 1000 },
  { label: "1920 × 1080", width: 1920, height: 1080 },
  { label: "2560 × 1440", width: 2560, height: 1440 },
] as const;

export const emptyProfile = (): RemoteProfile => ({
  id: crypto.randomUUID(),
  // Vorbelegung folgt der Oberflaechensprache; ab dem Speichern ist es ein Datenwert.
  name: t("top.untitled"),
  protocol: "rdp",
  pc: {system:"", unlock:"", mac:"", broadcast:"", delay:0},
  vmConsole: "", vmGuest: "", vmSsh: "", vmName: "", vmWait: 30, vmStop: false,
  rustdeskMode: "desktop",
  rustdeskRelay: false,
  rustdeskApproval: false,
  rustdeskConfirm: false,
  rustdeskMinimize: false,
  host: "",
  username: "",
  domain: "",
  rdpTcpPort: 3389,
  rdpUdpPort: 3389,
  vncPort: 5900,
  sshPort: 22,
  sshTerminal: "xterm-256color",
  sshCommand: "",
  sshCommandDetached: false,
  sshCloseAfterLaunch: false,
  x11Forwarding: false,
  x11Command: "",
  x11CloseXquartz: false,
  udpPreferred: true,
  clipboard: true,
  audio: false, audioSsh: "", krdpAudioSsh: "",
  displayMode: "window",
  width: 1600,
  height: 1000,
  resizeBehavior: "dynamic",
  colorDepth: "auto",
  resizeGuest: "", resizeOutput: "", shareGuest: "", shareWrite: false, sshFolders: [],
  folderMode: "native", sharedFolders: [],
  rdpTarget: "other", cupsSsh: "", macPrinter: "",
  printer: false,
  smartcard: false,
  video: false,
  autoReconnect: true,
  gatewayEnabled: false,
  gatewayHost: "",
  gatewayPort: 443,
  gatewayUsername: "",
  gatewayDomain: "",
  microphone: false,
  scale: 0,
  scaleDesktop: 0,
  adminSession: false,
  entraId: false,
  multimon: false,
  monitors: "",
  keyboardLayout: "",
  keyboardRemap: "",
  extraRdpArgs: "",
  timezone: "",
  remoteAppProgram: "",
  remoteAppCmd: "",
  remoteAppName: "",
  certificateMode: "tofu",
  updatedAt: new Date().toISOString(),
});

export interface MonitorInfo {
  id: number;
  name: string;
  width: number;
  height: number;
  x: number;
  y: number;
  primary: boolean;
}
