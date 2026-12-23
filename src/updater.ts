/**
 * Software-Aktualisierung über den Tauri-Updater (wie in DualBeam).
 *
 * Beim Start wird still geprüft und nur bei einer neuen Version nachgefragt.
 * Über das Menü angestoßen meldet sich die Prüfung auch, wenn alles aktuell
 * ist, und zeigt Fehler an. Download und Austausch laufen im Rust-Backend.
 */
import { invoke } from "@tauri-apps/api/core";
import { check } from "@tauri-apps/plugin-updater";
import { activeSessionCount, appVersion, restartApplication, revealMainWindow } from "./api";
import { confirmDialog, infoDialog } from "./dialogs";
import { t } from "./i18n";

/** Fortschrittsmeldung als Schlüssel samt Parametern für die Zustandszeile. */
export type UpdateReporter = (key: string | null, params?: Record<string, string | number>) => void;

/** Verhindert zwei gleichzeitige Prüfungen, etwa Start und Menübefehl. */
let running = false;

const offeredVersion = "remotedesk:rustdesk-offered";
type RustDeskStatus = { installed: string | null; available: string; online: boolean; offer: boolean };

async function offerRustDesk(interactive: boolean, report: UpdateReporter, managerCurrent = false) {
  try {
    const status = await invoke<RustDeskStatus>("rustdesk_status");
    const { installed, available, online, offer } = status;
    const prefix = interactive && managerCurrent ? t("update.upToDate", { version: await appVersion() }) + "\n\n" : "";
    if (!offer) {
      if (interactive) await infoDialog(prefix + t(online ? "update.rdCurrent" : "update.rdOffline", { installed: installed ?? "" }));
      return;
    }
    await revealMainWindow().catch(() => {});
    const question = t(installed ? "update.rdUpgrade" : "update.rdInstall", { available, installed: installed ?? "" });
    if (!(await confirmDialog(prefix + question + "\n\n" + t("update.rdOptional")))) return;
    report("update.rdLoading");
    await invoke("open_rustdesk_installer", { version: available });
  } catch {
    if (interactive || !managerCurrent) await infoDialog(t("update.rdFailed"), "error");
  } finally {
    report(null);
  }
}

export async function checkForUpdates(interactive = false, report: UpdateReporter = () => {}): Promise<void> {
  if (running) return;
  running = true;
  try {
    if (interactive) report("update.checking");
    const current = await appVersion();
    // Older updaters cannot ask before restarting into this version.
    const firstLaunch = localStorage.getItem(offeredVersion) !== current;
    if (firstLaunch && !interactive) {
      await offerRustDesk(false, report);
      localStorage.setItem(offeredVersion, current);
    }
    const update = await check();
    if (!update) {
      report(null);
      if (interactive) {
        await offerRustDesk(true, report, true);
        localStorage.setItem(offeredVersion, current);
      }
      return;
    }
    report(null);
    // Im Menüleisten-Betrieb kann das Fenster verborgen sein; die Rückfrage
    // ginge dann unter.
    await revealMainWindow().catch(() => {});
    const question = `${t("update.available", { version: update.version, current: update.currentVersion })}\n\n${t("update.question")}`;
    if (!(await confirmDialog(question))) { await update.close().catch(() => {}); return; }

    // SSH- und VNC-Sitzungen laufen im Prozess, RDP-Sitzungen werden beim
    // Neustart beendet – das darf nicht unangekündigt passieren.
    const open = await activeSessionCount().catch(() => 0);
    if (open > 0 && !(await confirmDialog(t("update.sessionsOpen", { count: open })))) { await update.close().catch(() => {}); return; }

    if (!firstLaunch || interactive) await offerRustDesk(false, report);
    let total = 0;
    let loaded = 0;
    report("update.preparing");
    await update.downloadAndInstall((event) => {
      switch (event.event) {
        case "Started":
          total = event.data.contentLength ?? 0;
          break;
        case "Progress":
          loaded += event.data.chunkLength;
          if (total > 0) report("update.downloading", { percent: Math.min(100, Math.round((loaded / total) * 100)) });
          break;
        case "Finished":
          report("update.installing");
          break;
      }
    });
    localStorage.setItem(offeredVersion, update.version);
    report("update.done", { version: update.version });
    await infoDialog(t("update.done", { version: update.version }));
    await restartApplication();
  } catch (err) {
    const detail = err instanceof Error ? err.message : String(err);
    console.error("Update-Prüfung fehlgeschlagen:", detail);
    report(interactive ? "err.update.failed" : null, { error: detail });
    if (interactive) {
      await infoDialog(t("err.update.failed", { error: detail }), "error");
      await offerRustDesk(true, report);
    }
  } finally {
    running = false;
  }
}
