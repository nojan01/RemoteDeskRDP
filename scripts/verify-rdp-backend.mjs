import { access, readFile, readdir } from "node:fs/promises";
import { constants } from "node:fs";
import { execFile } from "node:child_process";
import { join, resolve } from "node:path";
import { promisify } from "node:util";

const run = promisify(execFile);

const root = "src-tauri/resources/freerdp/MacFreeRDP.app/Contents";
// sdl-freerdp ist das bevorzugte Backend, MacFreeRDP der Rückfall. Ohne die
// .nib-Dateien startet der native Client ohne Menü und ohne Zertifikats- bzw.
// Kennwortdialog.
const required = [
  [`${root}/MacOS/sdl-freerdp`, constants.X_OK],
  [`${root}/MacOS/MacFreeRDP`, constants.X_OK],
  [`${root}/Info.plist`, constants.R_OK],
  [`${root}/Resources/MainMenu.nib`, constants.R_OK],
];

const missing = [];
for (const [path, mode] of required) {
  try {
    await access(resolve(path), mode);
  } catch {
    missing.push(path);
  }
}

if (missing.length > 0) {
  console.error(
    `The self-contained FreeRDP backend is incomplete (${missing.join(", ")}). ` +
      "Run `npm run build:rdp-backend` before packaging RemoteDeskRDP.",
  );
  process.exitCode = 1;
} else {
  // Prüft den ausführbaren Client statt nur Dateinamen: Ein altes Backend darf
  // nicht versehentlich als neues Release mit deaktiviertem UDP/VideoToolbox
  // ausgeliefert werden. /version und /buildconfig bauen keine Verbindung auf.
  try {
    const metadata = await readFile(resolve("scripts/MacFreeRDP-Info.plist"), "utf8");
    const expectedVersion = metadata.match(/<key>CFBundleShortVersionString<\/key>\s*<string>([^<]+)<\/string>/)?.[1];
    if (!expectedVersion) throw new Error("FreeRDP version is missing from MacFreeRDP-Info.plist");
    const client = resolve(root, "MacOS/sdl-freerdp");
    const { stdout: version } = await run(client, ["/version"], { timeout: 10000 });
    if (!new RegExp(`\\b${expectedVersion.replaceAll(".", "\\.")}(?=\\s|$|[-(])`).test(version)) {
      throw new Error(`Expected FreeRDP ${expectedVersion}, received: ${version.trim()}`);
    }
    const { stdout: config } = await run(client, ["/buildconfig"], { timeout: 10000 });
    for (const feature of ["WITH_RDPEUDP", "WITH_APPLE_VIDEOTOOLBOX", "WITH_CLIPRDR_FILE_APPLE"]) {
      if (!config.includes(`${feature}=ON`)) throw new Error(`Required FreeRDP feature is disabled: ${feature}`);
    }
    console.log(`FreeRDP ${expectedVersion}: UDP, VideoToolbox and macOS file clipboard enabled.`);
  } catch (error) {
    console.error(`The bundled FreeRDP client failed verification: ${error.message}`);
    process.exitCode = 1;
  }
}

// A backend that still links against Homebrew or XQuartz works on the build
// machine and nowhere else. Everything has to resolve inside the bundle.
const bundled = ["MacOS", "Frameworks"];
const external = [];
for (const directory of bundled) {
  const base = resolve(root, directory);
  let entries = [];
  try {
    entries = await readdir(base, { withFileTypes: true, recursive: true });
  } catch {
    continue;
  }
  for (const entry of entries) {
    if (!entry.isFile()) continue;
    const file = join(entry.parentPath ?? base, entry.name);
    let stdout = "";
    try {
      ({ stdout } = await run("otool", ["-L", file]));
    } catch {
      continue; // Keine Mach-O-Datei.
    }
    for (const line of stdout.split("\n")) {
      if (!line.startsWith("\t")) continue; // Architektur-Kopfzeilen überspringen.
      const path = line.trim().split(" ")[0];
      if (/^(@rpath|@executable_path|@loader_path|\/usr\/lib\/|\/System\/)/.test(path)) continue;
      external.push(`${entry.name} -> ${path}`);
    }
  }
}

if (external.length > 0) {
  console.error(
    "The FreeRDP backend depends on libraries outside the bundle:\n  " +
      [...new Set(external)].join("\n  "),
  );
  process.exitCode = 1;
}
