import { invoke } from "@tauri-apps/api/core";
import type { MonitorInfo, RemoteProfile } from "./types";

export const listMonitors = () => invoke<MonitorInfo[]>("list_monitors");
export const listProfiles = () => invoke<RemoteProfile[]>("list_profiles");
export const saveProfile = (profile: RemoteProfile) =>
  invoke<RemoteProfile>("save_profile", { profile });
export const deleteProfile = (id: string) => invoke<void>("delete_profile", { id });
export const createDesktopShortcut = (id: string) => invoke<string>("create_desktop_shortcut", { id });
export const connectProfile = (profile: RemoteProfile) =>
  invoke<void>("connect_profile", { profile });
export const startVncSession = (profile: RemoteProfile) =>
  invoke<{ websocketUrl: string }>("start_vnc_session", { profile });
export const startSshSession = (profile: RemoteProfile, columns: number, rows: number, keySetup?: "unix" | "windows") =>
  invoke<void>("start_ssh_session", { profile, columns, rows, keySetup });
export const writeSshSession = (profileId: string, data: number[]) =>
  invoke<void>("write_ssh_session", { profileId, data });
export const resizeSshSession = (profileId: string, columns: number, rows: number) =>
  invoke<void>("resize_ssh_session", { profileId, columns, rows });
export const stopSshSession = (profileId: string) =>
  invoke<void>("stop_ssh_session", { profileId });
export const closeTerminalSession = (profileId: string) =>
  invoke<void>("close_terminal_session", { profileId });
export const minimizeTerminalWindow = () =>
  invoke<void>("minimize_terminal_window");
export const loadPassword = (profileId: string) =>
  invoke<string | null>("load_password", { profileId });
export const savePassword = (profileId: string, password: string) =>
  invoke<void>("save_password", { profileId, password });
export const forgetPassword = (profileId: string) =>
  invoke<void>("forget_password", { profileId });
export const loadGatewayPassword = (profileId: string) =>
  invoke<string | null>("load_gateway_password", { profileId });
export const saveGatewayPassword = (profileId: string, password: string) =>
  invoke<void>("save_gateway_password", { profileId, password });
export const forgetGatewayPassword = (profileId: string) =>
  invoke<void>("forget_gateway_password", { profileId });
export const takePendingLink = () => invoke<string | null>("take_pending_link");
export const minimizeWindow = () => invoke<void>("minimize_window");
export const appVersion = () => invoke<string>("app_version");
export const setUpdateMenuLabel = (label: string) =>
  invoke<void>("set_update_menu_label", { label });
export const activeSessionCount = () => invoke<number>("active_session_count");
export const restartApplication = () => invoke<void>("restart_application");
export const checkLocalNetwork = (host?: string) => invoke<boolean>("check_local_network", { host: host ?? null });
export const openLocalNetworkSettings = () => invoke<void>("open_local_network_settings");
export type AppSettings = { menuBar: boolean; launchAtLogin: boolean; deskletAtStartup: boolean };
export const getAppSettings = () => invoke<AppSettings>("get_app_settings");
export const setAppSettings = (settings: AppSettings) => invoke<AppSettings>("set_app_settings", { settings });
export const setTrayLabels = (labels: { open: string; quit: string; empty: string }) =>
  invoke<void>("set_tray_labels", { labels });
export const revealMainWindow = () => invoke<void>("reveal_main_window");
export const openVmDesklet = () => invoke<void>("open_vm_desklet");
export const pingVm = (address: string) => invoke<boolean>("ping_vm", { address });
export const validateVmAddress = (address: string) => invoke<string>("validate_vm_address", { address });
export const createDeskletShortcut = () => invoke<string>("create_desklet_shortcut");
