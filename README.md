# RemoteDeskRDP

<p align="center">
  <img src="src-tauri/icons/128x128.png" width="128" height="128" alt="RemoteDeskRDP app icon">
</p>

[![Release](https://img.shields.io/github/v/release/nojan01/RemoteDeskRDP)](https://github.com/nojan01/RemoteDeskRDP/releases/latest)
[![MIT License](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![macOS 26+](https://img.shields.io/badge/macOS-26%2B-black.svg)](https://www.apple.com/macos/)

RemoteDeskRDP is a native, open-source connection manager for macOS. It keeps
RDP, RustDesk, VNC, SSH, SFTP and Mosh profiles in one place.

The Apple Silicon .pkg installer optionally installs RustDesk 1.5.5 as a separate application.
Create a RustDesk profile
and enter the remote device's numeric ID. Spaces are optional. Connect from
the editor, menu bar or a desktop shortcut. RustDesk handles authentication
and screen sharing. Choose remote desktop, file transfer, terminal, camera or TCP forwarding per profile.
You can force relay routing, request remote approval, confirm locally or minimize
after launch. Only the ID and selected launch options are passed to RustDesk. The DMG and update archive contain RemoteDeskRDP only. On the first launch
after an upgrade, or from Check for Updates, you can separately install RustDesk.
The app checks the latest stable Apple Silicon release on GitHub. It opens
the signed companion installer for 1.5.5 or the official RustDesk disk image
for newer releases. Declining leaves RustDesk untouched.

The interface is available in German and English. Credentials stay in the
macOS Keychain; profile files never contain passwords.

## Highlights

- Self-contained RDP client based on a patched FreeRDP build; no Homebrew or
  XQuartz runtime is required for RDP.
- Integrated VNC viewer (in its own window) and SSH terminal, plus SFTP and
  optional Mosh support.
- Microsoft Entra ID sign-in with the Microsoft login page in its own window,
  and multi-monitor sessions with monitor detection.
- Saved Linux commands over SSH without X11 or XQuartz; command output stays
  visible in the integrated terminal. Optional background launch keeps server
  processes running after SSH disconnects and can close the terminal automatically.
- RD Gateway, dynamic resolution, clipboard and file transfer, folder, printer
  and smartcard redirection, audio and H.264 video acceleration.
- Drag and drop between Finder and compatible RDP sessions.
- Profile-based connections with certificate-change warnings and automatic
  reconnect support.
- Native light/dark appearance and German/English localization.
- Always-on-top VM ping desklet with a saved IP address and polling interval.

## VM ping desklet

Click **VM ping desklet** in the sidebar to open the compact status window.
Enter an IPv4 or IPv6 address, choose an interval from 3 to 3600 seconds, and
click **Save & check**. The settings are remembered when you reopen the desklet.
Use **Add another VM** in settings to monitor multiple VMs together. Each VM
has its own name, IP address, polling interval, status and last-check time.
Checks run independently, so an unreachable VM does not delay the others.
Remove entries with **Remove VM** and apply the changes with **Save & check**.
Existing single-VM settings are retained automatically. The compact view
adapts its height to the list and scrolls when it would exceed the screen.
You can also set a VM name, displayed above the IP address. Saving switches to
a compact status view. Use the gear button to reopen settings; configured
desklets also open in compact view on subsequent starts.
Set **Transparency** from 0% to 100% to make only the compact view's background
translucent or remove it entirely; text, status indicator and controls stay opaque. The setup view
stays opaque. The chosen transparency is saved with the IP. The desklet has
no native title bar: drag its header to move it, use the gear to configure it,
and use the power button to close it and stop monitoring. The desktop icon
opens it again with the saved settings.
The desklet remembers its last position when moved and restores it before
appearing, including after an app restart. If a display was disconnected or
its work area changed, the window is moved back onto the nearest available
display. Position storage is separate from VM settings and keyed by window.
Click **Create desktop icon** in the desklet settings to create a macOS launcher
on the Desktop. Double-click it to open the desklet through
`remotedesk://desklet`, starting the installed RemoteDeskRDP app if needed.
The launcher targets the registered application by bundle ID, so it does not
retain the path of a development build that was used to create the icon.
Green means the VM answered an ICMP ping; red means no reply arrived within
two seconds. Yellow indicates the initial check or a local ping error.
An unanswered ping can also mean a firewall or network problem; it does not
prove that the VM is powered off. Monitoring runs while the desklet is open
and the Mac is awake. Closing the desklet stops monitoring.

Enable **Open VM ping desklet at startup** in Settings to open it automatically
whenever RemoteDeskRDP starts, including launch at login. This option is off by
default. With a saved IP address, monitoring starts immediately. Enable
**Open at login** as well to start the app and desklet when you log in to macOS.

## Download

Choose the signed .pkg installer and select Customize to add RustDesk, or download the DMG for RemoteDeskRDP alone from the
[latest GitHub release](https://github.com/nojan01/RemoteDeskRDP/releases/latest).
The current release targets Apple Silicon and requires macOS 26.0 or newer.

## Data and security

The app keeps connection profiles in `~/Library/Application Support/RemoteDesk`
and leaves credentials to the macOS Keychain. That directory name predates the
rename to RemoteDeskRDP and stays unchanged so existing profiles remain usable.

RemoteDeskRDP asks before accepting changed server certificates. As with any
remote access client, review the target and certificate details before
connecting and do not enable certificate bypasses without understanding the
risk.

For architecture and integration details, see the
[technical specification](docs/REMOTE_CLIENT.md). The complete bundled FreeRDP
and SDL changes are documented in [FREERDP_PATCHES.md](docs/FREERDP_PATCHES.md).

## Development

Requirements: Node.js 20 or newer, the Rust toolchain and Xcode Command Line
Tools.

```sh
npm ci
npm run tauri:dev
```

## Release backend

Release bundles include a universal, self-contained `MacFreeRDP.app`; end users
do not need Homebrew, XQuartz or any other RDP runtime. Build it once before a
release:

```sh
npm run build:rdp-backend
npm run tauri:build
```

`tauri:build` refuses to create a distributable without the bundled backend.
The development app can still use a locally built backend through
`REMOTEDESK_RDP_EXECUTABLE`.

The bundled FreeRDP is patched: upstream's SDL client presents a frame for every
update packet it receives, and every present waits for the display refresh, so a
single screen update could stall for hundreds of milliseconds. The patch
collects all pending packets and presents once.

RDP sessions use the bundled SDL client, which is the only backend that speaks
the Display Control channel and can therefore follow the window with a real
resolution change. Its Metal renderer blocks in `[CAMetalLayer nextDrawable]` on
macOS and freezes the session, so RemoteDeskRDP always starts it with the OpenGL
renderer. The bundled native Cocoa client (`MacFreeRDP`) is the fallback; it can
only scale the image. `REMOTEDESK_RDP_EXECUTABLE` wins over everything else;
after that RemoteDeskRDP falls back to the bundled `sdl-freerdp`, the bundled
`MacFreeRDP`, a Homebrew `sdl-freerdp` and finally to `xfreerdp` with XQuartz.

## Updates

RemoteDeskRDP checks GitHub for a new release three seconds after start and
offers to install it; **RemoteDeskRDP → Check for Updates…** runs the same check
on demand. The update is downloaded, its signature verified against the public
key in `src-tauri/tauri.conf.json`, the app replaced and restarted. Open
sessions end with the restart, so RemoteDeskRDP asks first.

Releasing an update:

1. Keep the private updater key at `~/.tauri/remotedesk-updater.key` (or point
   `REMOTEDESK_UPDATER_KEY` at it; a password goes into
   `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`). Back it up – without it no installed
   copy will accept another update. Never commit it.
2. Add a `## X.Y.Z – date` section to `CHANGELOG.md`; it becomes the release
   notes.
3. Run `npm run tauri:build` and `scripts/notarize.sh`. Step 6 packs the
   notarized, stapled app as `RemoteDeskRDP.app.tar.gz`, signs it and writes
   `latest.json` to `src-tauri/target/release/bundle/updater/`.
4. Run `scripts/build-installer.sh` and `scripts/test-installer.sh`. Submit both signed
   .pkg files to Apple with notarytool, staple its ticket and verify with Gatekeeper.
   The installer and matching RustDesk source archive are in
   `src-tauri/target/release/bundle/installer/`.
5. Upload both installers and source archive plus the three updater files and DMG to the GitHub release
   `vX.Y.Z` and publish it. Installed copies find it through
   `releases/latest/download/latest.json`.

## Window size and resolution

Every profile stores how its session window behaves:

| Setting | Effect |
|---|---|
| Window (Fenster) | Starts with the configured `width` × `height` (`/size:`) |
| Usable screen area (Nutzbare Bildschirmfläche) | Fills the usable screen area (`+workarea`) |
| Full screen (Vollbild) | Full screen, `⌃⌥⏎` toggles back (`+f`) |
| Follow resolution (Auflösung mitziehen) | `+dynamic-resolution`, the server follows the window size |
| Scale image (Bild skalieren) | `/smart-sizing`, the window is always resizable; not available with multiple monitors |
| Fixed resolution (Feste Auflösung) | Neither option, the window stays fixed |
| Multiple monitors | `/multimon` plus an optional `/monitors:` list; window size, display mode and scaling do not apply |

The colour depth is passed as `/bpp`. FreeRDP only accepts 32, 24, 16, 15 and 8
bits and rejects anything else, so the profile offers exactly those. Leaving it
on automatic omits the option and lets client and server negotiate.

## Folder sharing

Any number of local folders can be handed to the session. Each one is passed as
`/drive:name,path` and shows up among the redirected drives in the guest. The
name defaults to the folder name and must not contain a comma — FreeRDP uses it
to separate name and path and offers no escaping, so RemoteDeskRDP refuses such
entries instead of silently creating a wrong share.

## Clipboard

Sharing the clipboard in both directions requires `+clipboard`. macOS has no
event for pasteboard changes, so SDL compares the pasteboard's `changeCount`.
Upstream it only did so when the window gained focus, which meant anything
copied elsewhere never reached the session while the RDP window kept focus. The
bundled SDL patch also checks from the event loop, throttled to at most every
250 ms so the render path stays untouched.

### Copying files

Files copied on the Mac reach the session as long as the server advertises file
transfer. macOS stores them as `public.file-url`, one entry per file, while
FreeRDP expects `text/uri-list`. The SDL patch assembles that type from every
entry, so a multiple selection is transferred in full. The FreeRDP patch
advertises file support to the server and offers `FileGroupDescriptorW`.

Finder adds a twist: it does not put path URLs on the pasteboard but file
reference URLs of the form `file:///.file/id=6571367.121757495`. Read
literally that yields the path `/.file/id=…`, which does not exist — the
receiver then fails silently in `stat()`, and the guest offers a paste that
does nothing. The SDL patch therefore resolves every file URL to its real path
through `filePathURL`.

Both directions work now, and so does drag and drop (see below). If the server
does not advertise file support, copying stays limited to text and images. With
xrdp this happened when an older session was reused; after logging out inside
the guest the same server offered file transfer again.

### Folders: a server limit, not a client one

Individual files reach every target, folders only reach Windows. Against xrdp
they fail in **both** directions, and the cause is in xrdp itself — see
`sesman/chansrv/clipboard_file.c`:

- Mac to session (`clipboard_c2s_in_files`, line 622): every entry that has
  `CB_FILE_ATTRIBUTE_DIRECTORY` set **or** a backslash in its name is dropped
  with `continue` — "skipping directory not supported".
- Session to Mac (`clipboard_get_file`, line 171): `g_directory_exist()` leads
  to `return 1`, so the folder never enters the list — "is a directory, not
  supported".

For a folder containing a subfolder this discards the **entire** list: the
directory because of its attribute, every file inside it because of the
backslash. The guest receives zero usable entries and reports an empty file name
plus "operation not supported", which is `G_IO_ERROR_NOT_SUPPORTED` in GIO.

Measured and cross-checked: RemoteDeskRDP emits five correct descriptors for a
nested test folder (directories carrying `attr=0x10`, nested paths separated by
backslashes), exactly as MS-RDPECLIP §2.2.5.2.3.1 prescribes, and folders travel
both ways against Windows 11 without a hitch. The client is fine; the limit is
server side and cannot be fixed from here.

For folders on Linux targets use **folder sharing** (`/drive:`), which does not
take this route, or transfer an archive.

#### Special characters in folder names

The file list travels as a URI list, so it is percent-encoded: `My Folder`
becomes `My%20Folder`. FreeRDP decoded that in only one of three places, so the
directory check ran against a name that does not exist on disk. Folders with a
**space, umlaut, `%` or `#`** were therefore not recognised as directories and
travelled without their contents — plain names happened to work by chance. The
FreeRDP patch now decodes exactly once, before anything uses the path (item 10
of the patch).

Two further limits remain:

- **Large files block the paste**, because the incoming direction downloads them
  in full before handing them to Finder.
- **A drag can only start while the mouse button is held**, which is a macOS
  rule rather than a timeout.

FreeRDP rejects `/smart-sizing` together with `+dynamic-resolution`, so
RemoteDeskRDP only ever sends one of them. Dynamic resolution needs the RDP Display
Control channel. The bundled Cocoa client does not implement it, so RemoteDeskRDP
silently falls back to `/smart-sizing` on that backend and the window stays
resizable. Servers without the channel behave the same way — choose scaling
there.

## Gateway (RD Gateway)

An RD Gateway accepts the connection from outside and forwards it inside the
corporate network; RDP is tunnelled over HTTPS, hence the default port 443. The
switch **Über ein Gateway verbinden** turns this into `/gateway:`.

If user, domain and password are left empty, only `g:` is sent — deliberately.
FreeRDP then sets `GatewayUseSameCredentials = TRUE` in
`parse_gateway_host_option()` and authenticates at the gateway with the session
credentials, which is the common case. As soon as one of the fields is filled,
RemoteDeskRDP sends `u:`/`d:`/`p:` and `parse_gateway_cred_option()` flips that
same flag to FALSE. Sending an empty `u:` would therefore silently disable the
fallback; a test guards against it.

The gateway password lives under its own keychain service
(`com.nojan.remotedesk.gateway`) next to the session password. The existing
service had to stay untouched — the passwords already stored depend on it.

Deleting a profile also removes both of its keychain entries. That happens only
*after* the profile file has been written successfully: if the write fails, the
profile survives and keeps its password. A missing entry is not treated as an
error — a profile without a gateway password is the normal case, and a second
delete must not trip over it.

### Why the values are escaped

`/gateway:` is split on commas, and only afterwards does `unescape()`
(`client/common/cmdline.c`) remove the escapes. Measured against the built
binary:

| Password input | Result |
|---|---|
| `ge,heim` | `Command line parsing failed` |
| `ge\,heim` | accepted |
| `ge"heim` | **gateway silently dropped** |
| `ge\"heim` | accepted |
| `ge\heim` | accepted, but the backslash disappears |

The third case is the dangerous one: splitting aborts at the quote,
`parse_gateway_options()` bails out at `if (count == 0) return TRUE;`, and the
connection goes **directly** to the target instead of through the gateway. It
shows in the error: `CONNECT_FAILED` for the target address instead of
`DNS_NAME_NOT_FOUND` for the gateway name.

`escape_gateway_value()` therefore escapes backslash, comma and both quote
characters. A Rust test reimplements FreeRDP's `unescape()` and asserts the round
trip restores the original; on top of that, an argument produced by the app
containing all four characters was checked against the real binary.

Transport selection (`type:rpc|http|arm`) and Azure Virtual Desktop are not
exposed. `auto` covers RPC and HTTP; ARM additionally needs a token URL and
belongs to a different sign-in flow. Kerberos is not built (`WITH_KRB5=OFF`), so
gateway authentication uses NTLM.

## Printer sharing

The profile switch **Drucker freigeben** appends `/printer`. Without a further
argument FreeRDP forwards *every* queue configured in CUPS; there is
deliberately no per-device picker, because a typical workstation only has a
handful of queues anyway.

The prerequisite is already met. The bundled backend is built with
`WITH_CUPS=ON` (`CHANNEL_PRINTER_CLIENT=ON`) and `libfreerdp-client3` links
against `/usr/lib/libcups.2.dylib`, which you can check yourself:

```sh
otool -L …/MacFreeRDP.app/Contents/Frameworks/libfreerdp-client3*.dylib | grep cups
```

No build script change was needed — CMake picks CUPS up from the Xcode SDK on
its own.

Whether a job actually prints is up to the far side: it needs a driver for the
device being announced. FreeRDP passes the CUPS driver name unless one is forced
with `/printer:<name>,<driver>`. The printer list is gathered while the
connection is set up, so later changes only take effect in a new session.

## Smartcards and video playback

Two more profile switches expose channels the backend already ships:

- **Smartcard freigeben** appends `/smartcard`. The channel is built with
  `WITH_PCSC=ON` and `CHANNEL_SMARTCARD=ON`. Unlike on Linux there is no `pcscd`
  to set up: `libwinpr3` loads
  `/System/Library/Frameworks/PCSC.framework/PCSC` at run time via `dlopen`,
  which is also why the library does not show up in `otool -L` — only as a
  string inside the binary.
- **Videowiedergabe beschleunigen** appends `/video` (MS-RDPEVOR). The server
  may then send video content as an H.264 stream. Decoding is handled by the
  bundled `libopenh264.8.dylib` (`WITH_OPENH264=ON`); `WITH_FFMPEG` is off and
  is not needed for this.

### Why there is no webcam redirection

The channel for it, MS-RDPECAM, is present but only as the server half:
`CHANNEL_RDPECAM_CLIENT:BOOL=OFF`. There is a concrete reason for that — FreeRDP
ships exactly one backend under `channels/rdpecam/client/`, namely `v4l`
(Video4Linux). No AVFoundation backend exists, so on macOS the channel would
have nothing to drive.

The detour through USB redirection (`/usb:id,dev:<vid>:<pid>`) is built —
`CHANNEL_URBDRC=ON`, `libusb-1.0.dylib` sits in the bundle — but rarely works
for cameras: macOS claims USB Video Class devices exclusively through
CoreMediaIO, and libusb cannot easily take them away from the system driver.
That is why there is deliberately no switch for it.

Note that `/video` is **not** camera redirection despite the name. It only
speeds up video that is played back inside the guest.

## Appearance and language

Two small switches sit at the bottom of the sidebar.

**Theme** cycles through `Automatic` (◐), `Light` (☀︎) and `Dark` (☾).
Automatic follows the macOS system setting and reacts to a change while the
app is running, no restart needed.

**Language** cycles through `Automatic` (⚙), `Deutsch` (DE) and `English`
(EN). Automatic follows the system language; anything other than German
results in English.

Both settings apply to the whole app, not per profile, and are stored under
the keys `remotedesk:theme:v1` and `remotedesk:lang:v1` in local storage.

**The session window does not switch along.** It is drawn by FreeRDP and the
guest system – set theme and language inside the guest.

Backend errors follow the language too: the backend no longer returns a
finished sentence but a code such as `err.hostRequired`, which the UI looks
up. An unknown code is shown as-is so a message is never empty.

## Troubleshooting

**Windows reports "Logon failed" even though the credentials are correct.**
Windows rejects network logons with an empty password; the default of
`HKLM\SYSTEM\CurrentControlSet\Control\Lsa\LimitBlankPasswordUse` is `1`. An
account without a password can still sign in locally but never over RDP. Set a
password in the guest. Note that `Get-LocalUser` still reports a
`PasswordLastSet` date in this case — it comes from the installation and proves
nothing. The telling field is `PasswordRequired: False`.

The account also has to be an administrator or a member of *Remote Desktop
Users*.

**The password is requested on every connect.** That prompt comes from FreeRDP
itself and stores nothing. To put the password into the keychain, type it into
the profile's *Passwort* field and press *Speichern*.

**Sessions drop after a minute or two.** Switch on *Reconnect* in the
*Port & network* section (on by default for new and migrated profiles). It sets
FreeRDP's `+auto-reconnect`; without it a single lost beat ends the session for
good, because `AutoReconnectionEnabled` defaults to `FALSE`
(`libfreerdp/core/settings.c:1215`). It only takes effect when the server issued
a reconnect cookie at logon — otherwise it is a no-op.

The most common real cause is a virtual machine the host suspends. In Parallels
the setting is *Pause idle* (Configure ▸ Options ▸ Optimization); during an RDP
session the Parallels window is never in front, so the VM counts as idle and
freezes. Turn it off with
`sudo prlctl set "<VM name>" --pause-idle off`.

### Session logs

Each session records FreeRDP's stderr in
`~/Library/Application Support/RemoteDesk/logs/<profile-id>.log`. The file opens
with the local start time and closes with the backend's exit status — both are
needed to line a message up with `log show`, since FreeRDP's own output carries
no timestamp.

Starting a session does not overwrite the previous log; it shifts it: `…log` →
`…log.1` → … → `…log.5`. After a drop you reconnect immediately, and that used
to delete the very evidence you needed.

The client pins `/log-level:INFO`. Measured, INFO is already FreeRDP's default —
output is identical with and without the switch; pinning only guards against a
later release lowering it. Two INFO lines matter: `Network disconnect!` and
`Attempting reconnect (n of 20)` (`client/common/client.c`). If neither appears,
there was no network drop and no reconnect attempt — half the answer already.

The bracketed prefix is `[PID:thread]`, and it tells you **where** a drop came
from. A line sharing the thread of the connection messages came from the RDP
thread — that is the network. A line sharing the thread of `[handleShow]` came
from the SDL main thread — that is the window being closed.

## License

RemoteDeskRDP's own source code is distributed under the [MIT License](LICENSE).
The app shows the same license under **§ License** in the sidebar below Help.

The bundled third-party components and their licences are listed in
[THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md). Those components remain
subject to their respective licenses.

The full licence texts ship inside the app bundle under
`Contents/Resources/resources/freerdp/` (FreeRDP and its libraries) and
`Contents/Resources/resources/licenses/` (noVNC, xterm.js, portable-pty).
## VirtualBox

RustDesk, RDP und VNC können vor dem Verbinden eine VirtualBox-VM über ein gespeichertes SSH-Profil starten. VM-Namen oder UUID und Wartezeit einstellen. Bereits laufende VMs bleiben unverändert.

Voraussetzung ist SSH mit bekanntem Hostschlüssel und Schlüssel oder Agent. Das SSH-Profil liefert nur Benutzer, Host und Port. Auf dem Host muss VBoxManage verfügbar sein. Nach Sitzungsende kann RemoteDeskRDP für selbst gestartete VMs eine ACPI-Anfrage zur Bestätigung anbieten. Bei RustDesk ist das Prozessende maßgeblich, das vom Sitzungsende abweichen kann.

RustDesk, RDP and VNC can now start a VirtualBox VM over SSH before connecting. Select a saved SSH profile, enter a VM name or UUID and set the boot delay. Requires a trusted host, SSH key or agent and VBoxManage. Optional confirmed ACPI shutdown applies only to VMs started here. RustDesk process exit may differ from session end.

### Verschlüsselte Gäste mit RustDesk und VRDE

1. Im VirtualBox-Host eine abgesicherte VRDE-Konsole für die VM einrichten. Ein eigenes RDP-Profil für Host und Konsolenport speichern und den Zugriff vorab testen.
2. Im RustDesk-Profil SSH-Host, VM und dieses RDP-Profil unter VirtualBox auswählen. Die Konsole verwendet den mitgelieferten RDP-Client ohne Zwischenablage und Ordnerfreigaben. Die Festplattenpassphrase direkt im Gast eingeben.
3. Für automatischen Wechsel ein separates SSH-Profil des Gasts auswählen. Dessen TCP-Port muss vom Mac erreichbar sein und erst nach Entsperrung öffnen. RemoteDeskRDP prüft nur die Erreichbarkeit, ohne Anmeldung. Ein offener Port ist kein Nachweis, dass RustDesk schon bereit ist. Die Wartezeit nach Konsolenende entsprechend einstellen.
4. Bei bereits offenem Gastport startet RustDesk direkt. Vorzeitiges Schließen im Automatikmodus bricht ab. Ohne Gastprofil startet RustDesk nach regulärem Schließen der Konsole und der Wartezeit. Nach 15 Minuten endet der Konsolenversuch. Die VM läuft bei Abbruch weiter.

### RDP-Zielsystem und Linux-Druckerfreigabe

Im RDP-Profil das Zielsystem auswählen. „Sonstige“ erhält die bisherigen FreeRDP-Optionen. Bei Linux unter „Arbeitsumgebung“ ein SSH-Profil mit identischem Host und Benutzernamen sowie einen Mac-Drucker wählen. Profil sichern und neu verbinden. Die Anmeldung benötigt einen bekannten Hostschlüssel und einen SSH-Schlüssel oder Agenten.

Auf Debian 13 werden Python 3, CUPS, der generische PDF-Treiber unter `/usr/share/ppd/cupsfilters/Generic-PDF_Printer-PDF.ppd` und Rechte für `lpadmin` benötigt. Andere Distributionen können abweichende Treiberpfade verwenden. Die temporäre Warteschlange `RemoteDeskMAC_…` nimmt Aufträge für das Linux-Konto entgegen. Der lokale Socket auf dem Linux-Rechner ist nur an Loopback gebunden. Auch andere lokale Prozesse können Daten dorthin schicken. Nur vertrauenswürdige Systeme verwenden und ausschließlich selbst ausgelöste Aufträge bestätigen.

PDF-Aufträge bis 64 MiB gelangen über SSH zum Mac. Die Bestätigung erfolgt pro Auftrag. Debian kann den Auftrag bereits vor der Bestätigung als abgeschlossen anzeigen. Beim Trennen wird die Warteschlange gelöscht. Nach einem harten Abbruch gegebenenfalls eine verwaiste Warteschlange in den Linux-Druckereinstellungen entfernen.

### Linux-Audio bei RDP

Im RDP-Profil unter „Arbeitsumgebung“ die Audioübertragung aktivieren. Für die automatische Prüfung ein gespeichertes SSH-Profil mit demselben Host und Benutzernamen auswählen und das RDP-Profil sichern. Die Prüfung benötigt eine vertrauenswürdige SSH-Verbindung mit Schlüssel oder Agent sowie Linux mit PipeWire, pw-cli und timeout. Profilbefehle werden übersprungen.

Beim Verbindungsstart und beim Test wird nur bei fehlendem Ausgang ein virtueller Stereoausgang angelegt. Er bleibt bis zum Ende des PipeWire-Prozesses erhalten. „Testton abspielen“ verwendet pw-play und Python 3 für einen 2,5 Sekunden langen PCM-Ton. Ohne Python 3 wird das freedesktop-Klangpaket verwendet. Bei aktiver RDP-Sitzung am Mac prüfen, ob der Ton zu hören ist.

„Dauerhaft einrichten“ legt nach Bestätigung im PipeWire-Konfigurationsverzeichnis des Linux-Benutzers die Datei `pipewire.conf.d/90-remotedesk-fallback.conf` an. Das Modul libpipewire-module-fallback-sink wird beim nächsten PipeWire-Start geladen. Zum Rückgängigmachen die SSH-Prüfung ausschalten und nur diese Datei entfernen. Änderungen greifen beim nächsten PipeWire-Start.

### Mac-Ordner über SSHFS für RDP und VNC

1. Auf dem Linux-Ziel OpenSSH-Server und SSHFS installieren. Ein SSH-Profil für das Konto der grafischen Sitzung speichern. Der Mac muss den Hostschlüssel kennen und sich per Schlüssel oder Agent anmelden können. Mit `ssh -o BatchMode=yes benutzer@ziel 'sshfs --version'` prüfen.
2. Im RDP- oder VNC-Profil unter **Arbeitsumgebung → Ordnerfreigabe → SSHFS** das SSH-Profil auswählen, Mac-Ordner hinzufügen und das Profil sichern. Das ausgewählte SSH-Ziel erhält Zugriff. Schreibzugriff erlaubt auch das Löschen der Originaldateien.
3. Neu verbinden und unter Linux `~/RemoteDeskRDP/` öffnen. Die Freigaben sind zunächst schreibgeschützt und werden beim Sitzungsende getrennt.

„Aus“ deaktiviert die Freigabe. Bei RDP bleiben native Laufwerke und SSHFS-Ordner getrennt gespeichert. Nur die ausgewählte Variante ist aktiv.

### VirtualBox-Konsole (VRDE)

Bei einem vorhandenen RDP-Konsolenprofil den Verbindungstyp auf „VirtualBox-Konsole (VRDE)“ ändern und speichern. Die Profilkennung und damit der Bezug zum Schlüsselbund bleiben erhalten. Server und Port bezeichnen die VRDE-Schnittstelle des Hosts. 5001 ist ein editierbarer Vorschlag. Für den optionalen Start ein gespeichertes SSH-Profil des Hosts, die VM-UUID und die Wartezeit auswählen. Die Konsole bleibt während der Entschlüsselung, Anmeldung und Desktoparbeit geöffnet.

#### Mac-Ordner in der VRDE-Konsole

Im Linux-Gast werden OpenSSH und SSHFS mit der Option `passive` benötigt. Unter Pop!_OS kann SSHFS mit `sudo apt install sshfs` installiert werden. Prüfe den SSH-Hostschlüssel über die Konsole und richte eine Schlüsselanmeldung für das Gastkonto ein. Teste auf dem Mac mit `ssh -o BatchMode=yes benutzer@gast 'sshfs --version'`.

1. Im Profil „VirtualBox-Konsole (VRDE)“ unter „SSHFS-Ordnerfreigabe · SSH-Profil des Gasts“ das SSH-Profil **des Gasts** wählen. Das SSH-Profil für den VM-Start verweist weiterhin auf den VirtualBox-Host.
2. Mac-Ordner hinzufügen, eindeutige Namen vergeben und speichern. Die SSHFS-Liste ist getrennt von den RDP-Laufwerken. Standard ist Lesezugriff. Schreibzugriff erlaubt auch das Löschen von Originaldateien.
3. Die Konsole direkt starten. Nach dem Entsperren wartet die App bis zu 15 Minuten auf den SSH-Port. Unter `~/RemoteDeskRDP/<Freigabename>` erscheinen die Freigaben. Bestehende Zielordner müssen leer sein. Nur vertrauenswürdige Gäste verwenden.
4. Vor dem Schließen Dateien speichern und Kopiervorgänge abschließen. Beim Sitzungsende werden die SSH-Kanäle beendet. FUSE nutzt `auto_unmount`. Bei einem Abbruch ggf. mit `findmnt` prüfen, ob eine alte Einbindung zurückblieb.

Pro Ordner verbindet ein ausgehender SSH-Kanal den passiven SSHFS-Client im Gast mit einem separat eingeschränkten macOS-SFTP-Prozess. Es gibt keinen lauschenden Port auf dem Mac. Die Funktion benötigt die macOS-Werkzeuge sandbox-exec und sftp-server. Es gibt keinen unbeschränkten Ersatz bei Fehlern. Die temporäre Entsperrkonsole vor RustDesk startet keine Freigaben.


### RustDesk auf einem physischen Linux-PC

1. SSH-Schlüsselanmeldung am laufenden Linux einrichten und als SSH-Profil sichern. Für LUKS zusätzlich einen SSH-Server im initramfs mit `cryptroot-unlock` einrichten und ein eigenes SSH-Profil mit anderem Port oder anderer Adresse anlegen. Beide Hostschlüssel vorab unabhängig prüfen und in known_hosts hinterlegen. Standard-Schlüssel oder SSH-Agent verwenden.
2. Im RustDesk-Profil den VirtualBox-Start deaktivieren. Unter „PC starten · Wake-on-LAN und LUKS“ das Systemprofil und optional das Bootprofil wählen. Für Wake-on-LAN die MAC-Adresse der physischen Netzwerkkarte und die Broadcast-Adresse des lokalen Netzes eintragen. Wake-on-LAN muss in Firmware und Betriebssystem aktiviert sein.
3. Beim Verbinden die LUKS-Passphrase auf Aufforderung einmalig eingeben. Die App übergibt sie über die SSH-Standardeingabe an `cryptroot-unlock`. Der Ablauf unterstützt ein Volume und einen Versuch. Nach erfolgreicher SSH-Prüfung des laufenden Systems und der Startverzögerung öffnet sich RustDesk. Die Desktop-Anmeldung bleibt separat.
4. Für Ordnerfreigaben das SSH-Profil des laufenden Systems auswählen, auf Linux sshfs installieren und Mac-Ordner hinzufügen. Die Freigaben erscheinen unter `~/RemoteDeskRDP/` und sind zunächst schreibgeschützt. Nur vertrauenswürdige Rechner verwenden. Die Freigaben sind an den gestarteten RustDesk-Prozess gebunden. Beim Schließen eines einzelnen Tabs bei Bedarf „Freigaben trennen“ wählen.

### Wayland-Auflösung über SSH

Im RustDesk-Desktopprofil unter „Wayland-Auflösung über SSH anpassen“ das SSH-Profil des am Ziel angemeldeten Benutzers auswählen. Der Hostschlüssel muss bekannt sein und die Schlüsselanmeldung funktionieren. Das Ziel benötigt Python 3 und ein passendes Anzeigewerkzeug. Unterstützt werden GNOME mit Mutter und PyGObject, Plasma mit kscreen-doctor, Sway mit swaymsg, weitere kompatible Desktops mit wlr-randr und die Standardumgebung von Pop!_OS mit ihrem eigenen Anzeigeprogramm. Das Skript läuft über SSH ohne Installation.

Bei mehreren aktiven Bildschirmen den Ausgang angeben, etwa DP-1. GNOME erfordert einen einzelnen aktiven Bildschirm. Bei mehreren Wayland-Sockets erfolgt keine automatische Änderung. Die Auswahl des nächsten verfügbaren Modus verändert auch den lokalen Bildschirm und andere Sitzungen auf diesem Bildschirm. Die Funktion ist an den gestarteten RustDesk-Prozess gebunden. Bei dessen Ende versucht sie, den ursprünglichen Modus wiederherzustellen. Ein manuell gewechselter Modus bleibt erhalten. Bei einem Verbindungsabbruch kann die Wiederherstellung ausbleiben.

Bei der VirtualBox-Konsole bleibt die bisherige Option unter „Bild auf Fenstergröße skalieren“ für Virtual-1 erhalten. Der letzte Modus bleibt hier nach dem Trennen aktiv.

### Keyboard remapping and FreeRDP parameters

In an RDP or VirtualBox console (VRDE) profile, open **Keyboard, time zone and FreeRDP parameters**. Enter `41=86,86=41` in **Keyboard remapping** to swap two decimal RDP scan codes while keeping your selected layout. In **Additional FreeRDP parameters**, enter one supported option per line, for example:

```text
+fonts
-wallpaper
/timeout:15000
```

See the in-app Help for the full list and limits. Save and reconnect to apply changes. Clear both fields to restore defaults.
