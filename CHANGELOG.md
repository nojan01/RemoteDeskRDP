# Changelog

All notable changes to RemoteDeskRDP are documented here.

## 0.7.44 – 2027-01-01

- KDE KRDP aktiviert den GFX-Kanal mit H.264 AVC420 auch bei festen 32 Bit. Die Hilfe erklärt dynamische Auflösung, SSHFS und CUPS. Optional überträgt SSH den Ton der Plasma-Sitzung zum Mac.
- KDE KRDP now enables GFX with H.264 AVC420 even at fixed 32-bit colour depth. Help covers dynamic resolution, SSHFS and CUPS. An optional SSH stream plays Plasma audio on the Mac.

## 0.7.43 – 2026-12-28

- FreeRDP 3.35.0 bringt Korrekturen bei Grafik, Fensterdarstellung und Eingabe. Die macOS-Anpassungen für Zwischenablage und Dateitransfer sowie die GNOME-Farbtiefenkorrektur bleiben erhalten.
- Updated to FreeRDP 3.35.0 with graphics, window and input fixes. Includes the macOS clipboard and file transfer patches and the GNOME 32-bit colour fix.

## 0.7.42 – 2026-12-28

- Für das RDP-Ziel „Linux · GNOME Remote Desktop“ aktiviert die feste Farbtiefe 32 Bit jetzt den erforderlichen Grafikkanal GFX. Ältere Profile mit geringerer Farbtiefe verwenden die automatische Aushandlung.
- For the Linux · GNOME Remote Desktop target, selecting 32-bit colour now enables the required GFX channel. Profiles with lower colour depths use automatic negotiation.

## 0.7.41 – 2026-12-28

- Tasten pro RDP- oder VRDE-Profil neu zuordnen. Mit 41=86,86=41 lassen sich zwei Tasten tauschen.
- Zusätzliche FreeRDP-Parameter zeilenweise konfigurieren. Die Hilfe erklärt alle unterstützten Optionen und Werte.
- Remap keys and set supported FreeRDP parameters per RDP or VRDE profile. See Help for examples and valid ranges.

## 0.7.40 – 2026-12-27

- Zielsystem für RDP auswählen. Windows, GNOME Remote Desktop, xRDP und KDE KRdp zeigen passende Geräteoptionen. Bestehende Profile behalten die bisherige Auswahl unter „Sonstige“.
- Linux-Druckaufträge über SSH und CUPS an einen ausgewählten Mac-Drucker senden. Jeder Auftrag benötigt eine Bestätigung am Mac.
- Der Linux-Audiotest spielt mit Python 3 einen längeren PCM-Ton.
- Choose an RDP target system, print from Linux via SSH and CUPS with per-job confirmation on the Mac, and hear a longer PCM test tone with Python 3.

## 0.7.39 – 2026-12-27

- Linux-Audio über SSH für RDP-Profile. Bei fehlendem PipeWire-Ausgang kann RemoteDeskRDP automatisch einen virtuellen Stereoausgang bereitstellen. Testton und dauerhafte Einrichtung sind optional.
- Unter „Arbeitsumgebung → Audio weiterleiten“ ein SSH-Profil mit demselben Host und Benutzernamen auswählen. Bestehende Profile bleiben unverändert.
- Optional Linux audio setup for RDP via SSH. Choose a matching SSH profile under Working environment → Forward audio to create a virtual stereo output when PipeWire has none. Includes a test sound and optional persistent fallback.

## 0.7.38 – 2026-12-27

- Beim Umbenennen von RDP- und SSHFS-Freigaben bleibt der Cursor im Eingabefeld.
- „SSH-Schlüssel einrichten“ ist in SSH-Profilen und bei ausgewähltem SSHFS-Ziel verfügbar. Der Assistent prüft die Anmeldung und unterstützt Linux, macOS, BSD und Windows-Standardkonten mit OpenSSH.
- Folder names retain keyboard focus while editing. Set up SSH keys directly in SSH profiles or SSHFS settings for Linux, macOS, BSD and Windows standard accounts with OpenSSH.

## 0.7.37 – 2026-12-27

- RDP und VNC können Mac-Ordner per SSHFS unter `~/RemoteDeskRDP/` auf Linux bereitstellen. Unter „Arbeitsumgebung → Ordnerfreigabe“ SSHFS und das passende SSH-Profil auswählen. Erforderlich sind SSHFS auf Linux und eine SSH-Schlüsselanmeldung.
- Die Freigabe endet mit der Sitzung. Schreibzugriff lässt sich ausdrücklich aktivieren. Vorhandene RDP-Laufwerke bleiben separat gespeichert.
- RDP and VNC now support SSHFS folder sharing with Linux. Select Working environment → Folder sharing → SSHFS. Shares are read-only by default and disconnect when the session ends.

## 0.7.36 – 2026-12-24

- RustDesk-Desktopprofile können die Wayland-Auflösung über SSH an die Fenstergröße anpassen. Die App wählt den nächsten verfügbaren Modus und versucht beim Beenden des gestarteten RustDesk-Prozesses, die ursprüngliche Auflösung wiederherzustellen.
- Wähle unter „Wayland-Auflösung über SSH anpassen“ das SSH-Profil des angemeldeten Linux-Benutzers. Das Ziel benötigt Python 3, SSH-Schlüsselanmeldung und ein passendes Anzeigewerkzeug. Bei mehreren Bildschirmen den Ausgang angeben. GNOME erfordert einen aktiven Einzelbildschirm.
- Die Funktion ist standardmäßig aus. Auf Pop!_OS mit RustDesk live getestet, für GNOME, Plasma, Sway und wlr-randr mit Testdaten geprüft. Die deutsche und englische Hilfe wurde aktualisiert.

## 0.7.35 – 2026-12-24

- Beim Sprachwechsel aktualisiert sich der vorgegebene Name einer neuen Verbindung in der Überschrift und im Feld für den Anzeigenamen.
- Selbst vergebene und gespeicherte Profilnamen bleiben unverändert.

## 0.7.34 – 2026-12-24

- Direkte RDP- und VNC-Profile können den Zielrechner bei Bedarf per Wake-on-LAN wecken. Sobald der konfigurierte TCP-Port erreichbar ist, startet die Verbindung. SSH ist dafür nicht erforderlich.
- Aktiviere „Vor dem Verbinden per Wake-on-LAN wecken“ und trage MAC- und Broadcast-Adresse ein. Für Macs mit aktivierter Netzwerkaktivierung ist das Aufwecken aus dem Ruhezustand vorgesehen.
- Die deutsche und englische Hilfe erklärt die Einrichtung für Windows, Linux und macOS sowie RustDesk, LUKS, VirtualBox, COSMIC und SSHFS.

## 0.7.33 – 2026-12-24

- Die VirtualBox-Konsole kann die Auflösung von Pop!_OS mit COSMIC über Gast-SSH an die Fenstergröße anpassen. Beim Vergrößern erhältst du mehr Arbeitsfläche.
- Wähle unter „Fenster & Auflösung“ die Bildskalierung und anschließend unter „COSMIC-Auflösung anpassen über Gast-SSH“ das SSH-Profil der VM. Die Funktion ist standardmäßig aus.
- Voraussetzung sind Schlüsselanmeldung, cosmic-randr und ein aktiver virtueller Bildschirm Virtual-1. Die Auflösung wechselt in den vom Gast unterstützten Stufen.

## 0.7.32 – 2026-12-24

- RustDesk kann einen PC per Wake-on-LAN wecken und vor dem Verbindungsaufbau eine verschlüsselte Linux-Systempartition per SSH entsperren.
- Mac-Ordner lassen sich auch mit RustDesk über SSHFS freigeben. Leere Zielordner können erneut verwendet werden.
- Wake-on-LAN und SSH im Bootsystem müssen am PC separat eingerichtet sein. Die App speichert die LUKS-Passphrase nicht.

## 0.7.31 – 2026-12-24

- Eigener Verbindungstyp VirtualBox-Konsole (VRDE) mit optionalem VM-Start und SSHFS-Ordnerfreigabe über das Gastprofil.
- Freigaben starten schreibgeschützt und werden beim Schließen der Konsole getrennt.
- Geänderte Ports werden auch ohne Fokuswechsel gespeichert.

## 0.7.30 – 2026-12-23

- RustDesk-Profile können die VirtualBox-Konsole zum Entsperren öffnen und nach Erreichbarkeit des Gastports oder Schließen der Konsole zu RustDesk wechseln.

## 0.7.29 – 2026-12-23

- Optionaler VirtualBox-Start per SSH für RustDesk, RDP und VNC mit Wartezeit und bestätigtem ACPI-Herunterfahren.

## 0.7.28 – 2026-12-23

- RustDesk-Profile unterstützen Fernsteuerung, Dateiübertragung, Terminal, Kamera und TCP-Portweiterleitung. Pro Profil kannst du Relay erzwingen, Freigabe am Zielgerät anfragen, den Start lokal bestätigen und RemoteDeskRDP minimieren.

## 0.7.27 – 2026-12-23

- Der macOS-Installer unterstützt Deutsch und Englisch. Nach dem Update kannst du RustDesk optional installieren oder aktualisieren. Über „Nach Updates suchen“ lässt sich die Prüfung jederzeit wiederholen.

## 0.7.26 – 2026-12-23

- Das signierte macOS-Installationspaket (.pkg) bietet unter „Anpassen“ RustDesk 1.5.5 als optionale Anwendung an. Standardmäßig wird nur RemoteDeskRDP installiert. DMG und automatische Updates enthalten ausschließlich RemoteDeskRDP und lassen eine bestehende RustDesk-Installation unverändert.

## 0.7.25 – 2026-12-23

- RustDesk als neuer Verbindungstyp. Die numerische Geräte-ID kann mit oder ohne Leerzeichen gespeichert werden.
- Verbindungen lassen sich aus dem Profil, der Menüleiste und über eine Schreibtisch-Verknüpfung starten.
- Der separat zu installierende RustDesk-Client für macOS übernimmt die Anmeldung und die Bildschirmfreigabe. RemoteDeskRDP übergibt nur die ID.

## 0.7.24 – 2026-12-16

- Ton bei älteren xrdp-Servern korrigiert. Ein nicht unterstützter MP3-Eintrag verhindert die Wiedergabe über PCM nicht mehr.

## 0.7.23 – 2026-12-15

- Die untere Bedienleiste bleibt auch bei vielen Profilen sichtbar. Die Profilliste scrollt separat. Bei schmalen Fenstern wechseln die Schaltflächen bei Bedarf in die nächste Zeile.

## 0.7.22 – 2026-12-15

- FreeRDP auf 3.34.2 aktualisiert: Korrekturen für Anmeldedialoge auf macOS,
  Monitoranordnung und Wiederverbindungen, Zwischenablage sowie UDP und RD Gateway.
- Der eigene Renderpatch entfällt zugunsten des Upstream-Renderpfads. Die
  Anpassungen für Dateiziehen, Monitorvermessung und den Cocoa-Client bleiben
  erhalten und wurden gegen den neuen Quellstand neu erzeugt.
- Begrenzter Speicherverbrauch bei fehlerhaften UDP-Paketfolgen sowie weitere
  Prüfungen beim Verarbeiten von RDP-Daten.

## 0.7.21 – 2026-11-12

- FreeRDP auf 3.33.1 aktualisiert. Bilddekodierung über VideoToolbox (Hardware), echte UDP-Übertragung (bei „UDP bevorzugen“ läuft die Grafik jetzt tatsächlich über UDP; in FreeRDP noch als experimentell geführt), sicherere TLS-Vorgaben und zahlreiche Fehlerbehebungen. Das Kopieren von Dateien über die Zwischenablage übernimmt jetzt FreeRDP selbst; RemoteDeskRDP muss deutlich weniger Code anpassen (rund halb so viele Zeilen).

## 0.7.20 – 2026-10-25

- Desklet-Verknüpfungen öffnen die registrierte App über ihre Bundle-ID statt
  einen beim Erstellen gespeicherten Build-Pfad. Eine frühere Testfassung wird
  dadurch nicht zusätzlich zur installierten App gestartet.

## 0.7.19 – 2026-10-25

- Neu: VM-Ping-Desklet zur gleichzeitigen Überwachung mehrerer IPv4-/IPv6-Ziele
  mit eigenem Namen, Prüfintervall, Status und Zeitstempel je VM.
- Kompakte, rahmenlose Desktop-Anzeige mit einstellbarem Hintergrund bis hin
  zu vollständiger Transparenz. Schrift, Status und Bedienelemente bleiben klar.
  Die Kopfzeile dient zum Verschieben; ein Ausschaltknopf beendet die Überwachung.
- Das Desklet merkt sich seine Position und kehrt beim nächsten Öffnen dorthin
  zurück. Bei geänderter Bildschirmanordnung bleibt das Fenster erreichbar.
- Optionaler Start des Desklets beim Programmstart, auch nach der macOS-Anmeldung,
  sowie eine Schreibtisch-Verknüpfung zum direkten Öffnen.
- Einstellungen bleiben beim Wechsel von einer einzelnen VM zu mehreren Zielen
  erhalten. Ausbleibende Antworten und lokale Ping-Fehler werden unterschieden.
- Der Start über die Schreibtisch-Verknüpfung öffnet das Fenster außerhalb des
  Deep-Link-Ereignisses und vermeidet dadurch eine interne Sperre.

## 0.7.18 – 2026-10-24

- SSH-Befehle optional im Hintergrund starten und die SSH-Verbindung nach der
  Übergabe schließen. Dauerhafte Prozesse wie VBoxHeadless laufen unabhängig
  vom Terminal weiter; Ausgabe und Fehler werden auf dem Server protokolliert.
- Das SSH-Fenster kann nach erfolgreicher Übergabe automatisch geschlossen
  werden. SSH-Fehler bleiben sichtbar.

## 0.7.17 – 2026-10-24

- Neu: Linux-Befehle in SSH-Profilen automatisch ohne X11 und XQuartz ausführen.
  Die Ausgabe bleibt nach Befehlsende in der integrierten Konsole sichtbar.

## 0.7.16 – 2026-10-20

- Behoben: Im Menüleisten-Betrieb erschien nach dem Start über eine Schreibtisch-Verknüpfung ein Dock-Symbol, beim Start aus der Menüleiste aber nicht. Ursache ist macOS: Öffnet ein Link die laufende App, macht macOS sie ungefragt zur Dock-App. RemoteDeskRDP prüft jetzt den tatsächlichen Zustand und entfernt das Dock-Symbol sofort wieder.

## 0.7.15 – 2026-10-20

- Startet eine Schreibtisch-Verknüpfung (oder DualBeam) RemoteDeskRDP, bleibt das Programmfenster jetzt verborgen – wie beim Start aus der Menüleiste. Bisher erschien es kurz und klappte dann weg. Das Fenster kommt nur noch für eine Rückfrage oder eine Fehlermeldung hervor. Ohne Menüleisten-Betrieb holt ein Klick aufs Dock-Symbol es zurück.

## 0.7.14 – 2026-10-20

- Behoben: Die erste RDP-Verbindung nach einem Update scheiterte mit CONNECT_FAILED, und das Fenster öffnete sich – auch beim Start aus der Menüleiste. Ursache ist macOS: Nach jedem Update hält der Dienst für die Freigabe „Lokales Netzwerk“ noch die Kennung der alten Programmversion und weist den ersten Zugriff einmal ab. Scheitert eine Verbindung innerhalb weniger Sekunden so, wartet RemoteDeskRDP jetzt, bis macOS die Freigabe erneuert hat, und versucht es einmal still erneut.

## 0.7.13 – 2026-10-20

- Neu: **⚙ Einstellungen** unten links mit zwei Optionen, beide standardmäßig aus:
  - „In der Menüleiste weiterlaufen“: Das Schließen des Fensters beendet die App nicht mehr, sie bleibt als Symbol in der Menüleiste. Laufende Sitzungen bleiben dabei offen. Das Symbolmenü startet gespeicherte Verbindungen direkt und öffnet die Verwaltung. Ohne offenes Fenster verschwindet das Dock-Symbol.
  - „Bei der Anmeldung starten“: Ein Anmeldeobjekt startet RemoteDeskRDP nach der Anmeldung am Mac. Im Menüleisten-Betrieb startet die App dabei ohne Fenster.
- Hilfe: neuer Abschnitt „Menüleiste und Start bei der Anmeldung“.

## 0.7.12 – 2026-10-18

- Behoben: Beim Start einer RDP-Sitzung wurde der ganze Mac-Bildschirm kurz schwarz. Der SDL-Client vermaß die Monitore über ein kurz im Vollbild geöffnetes Fenster, das unter macOS in einen eigenen Space wechselte. Die Werte kommen jetzt direkt vom Display.
- Hilfe: neuer Abschnitt „Anmeldung an Windows: Kennwort statt PIN“. Windows Hello lässt die PIN über Remotedesktop nicht zu; der Abschnitt erklärt, wie die Anmeldung mit einem Microsoft-Konto per Kennwort gelingt, auch wenn das Konto bisher nur mit PIN genutzt wurde.

## 0.7.11 – 2026-10-09

- Neu: „Auf Schreibtisch legen“ erstellt für das gewählte Profil ein kleines Startsymbol (`<Name>.app`) auf dem Schreibtisch. Ein Doppelklick öffnet die Verbindung direkt über `remotedesk://connect?id=…` – für RDP, VNC, SSH, SFTP und Mosh. Erneutes Anlegen ersetzt die eigene Verknüpfung; fremde Dateien gleichen Namens bleiben unangetastet.

## 0.7.10 – 2026-10-09

- Der Neustart nach einem Update (und der einmalige Selbst-Neustart nach der LaunchServices-Registrierung) erfolgt auf macOS jetzt über LaunchServices (`open -n`) statt durch direktes Starten des neuen Prozesses aus dem alten heraus. Ein direkt gestarteter Prozess erbt den alten als „verantwortlichen Prozess“, sodass macOS die Freigabe „Lokales Netzwerk“ weiter gegen die alte Build-Kennung prüfte – deshalb scheiterte die erste RDP-Verbindung auch mit 0.7.9 noch, bis die App manuell neu gestartet wurde.

## 0.7.9 – 2026-10-09

- Die Neuregistrierung bei LaunchServices läuft jetzt direkt nach der Installation eines Updates, noch vor dem Neustart. Der mit 0.7.8 eingeführte Lauf beim ersten Start kam zu spät: Der bereits laufende Prozess war beim Systemdienst schon mit der alten Build-Kennung eingestuft, sodass die erste RDP-Verbindung nach dem Update dennoch scheiterte und erst ein manueller Neustart half. Muss die Registrierung ausnahmsweise doch erst beim Start nachgeholt werden (z. B. nach einer Installation per DMG), startet die App sich einmalig selbst neu.

## 0.7.8 – 2026-10-09

- Nach einem Update registriert sich die App beim ersten Start einmalig selbst neu bei LaunchServices (`lsregister -f -R`). macOS bindet die Freigabe „Lokales Netzwerk“ an die Build-Kennung der Programmdatei; nach einem In-Place-Update kannte der Systemdienst noch die alte Kennung und verweigerte dem neuen Build den Zugriff still, ohne erneut nachzufragen. Die Neuregistrierung löst die Aktualisierung dieses Caches aus.

- Die Prüfung der macOS-Freigabe „Lokales Netzwerk“ sendet jetzt ein Unicast-Datagramm an das Standard-Gateway bzw. nach einem Verbindungsfehler an den Zielrechner. Die bisherige mDNS-Multicast-Probe meldete die Freigabe auch dann als erteilt, wenn macOS den Zugriff still verwarf – der Hinweis blieb deshalb aus.
- `scripts/notarize.sh` trägt das frisch gebaute Bundle nach dem Verpacken aus LaunchServices aus. Eine registrierte Entwicklungskopie derselben Programmdatei ließ die installierte App die unentschiedene Regel dieses Pfads treffen; RDP-Verbindungen scheiterten dann ohne Nachfrage.
- Hilfe zur Freigabe „Lokales Netzwerk“ beschreibt die tatsächliche Zuordnung über den Fingerabdruck der Programmdatei.

## 0.7.7 – 2026-10-09

- New: RemoteDeskRDP checks the macOS "Local Network" permission at start-up
  and after a `CONNECT_FAILED` error. If access is denied, a notice with a
  shortcut to System Settings and a re-check button appears in the editor.
  The probe also nudges macOS to refresh its permission cache after an app
  update, which previously made the first connection fail silently.
- Help: new section "Local network (macOS permission)".

## 0.7.6 – 2026-10-09

- Fix: RDP connection failures that occur after the initial start-up check
  (e.g. TCP timeouts or a denied macOS "Local Network" permission) are now
  reported in the UI as "Connection failed: FreeRDP exited: …" instead of
  silently leaving the status at "Connected". Sessions closed by the user
  are not reported.

## 0.7.5 – 2026-10-09

- Fix: profiles with a saved monitor list but "Multiple monitors" switched off
  failed to connect after 0.7.4 (`err.monitorsNeedMultimon`). The list is now
  simply ignored without the switch and cleared when the switch is turned off.

## 0.7.4 – 2026-10-09

- Microsoft Entra ID sign-in (`/sec:aad`): the Microsoft login page opens in
  its own window and the authorization code is passed to FreeRDP. SDL backend
  only.
- Multiple monitors (`/multimon`, `/monitors`) with monitor detection in the
  profile editor. SDL backend only; not yet tested on real multi-monitor
  setups.
- Code review follow-up: stricter profile validation (host with port suffix,
  Entra ID user name, monitor list and scaling in multi-monitor mode), safer
  session bookkeeping and log files, launcher plist fixes, typed noVNC
  bindings, updater resources released on decline, and refreshed help texts
  for Entra ID, multiple monitors, keyboard layout and the updater.

## 0.7.3 – 2026-10-09

- Update Tauri CLI and plugins: updater 2.13, dialog 2.8, deep-link 2.6,
  fs 2.6.
- New RDP options: microphone redirection, device and desktop scaling for
  Retina displays, administrator/console session, keyboard layout and time
  zone. RemoteApp is deferred: the SDL client cannot render RAIL windows yet.
- The app and the FreeRDP clients now carry the microphone entitlement and
  usage description, so macOS asks for permission.

## 0.7.2 – 2026-10-09

- Fix the updater never installing anything: WKWebView ignores `alert()` and
  `confirm()`, so the update prompt silently answered "no". Update, deep-link
  and delete confirmations now use native dialogs. Installations of 0.7.0 and
  0.7.1 need a one-time manual update from the DMG.

## 0.7.1 – 2026-10-09

- Fix RDP connections aborting at launch (SIGABRT, "Library missing"): the
  bundled FreeRDP libraries no longer use symlinks, which the app bundle turned
  into copies with mismatching install names.

## 0.7.0 – 2026-10-08

- Add an in-app updater: RemoteDeskRDP checks for new releases at start and via
  **RemoteDeskRDP → Check for Updates…**, verifies the signed update and
  restarts into the new version.
- `scripts/notarize.sh` now produces the signed updater archive and
  `latest.json` for each release.

## 0.6.3 – 2026-08-29

- Publish RemoteDeskRDP as an independent open-source project.
- License the application's own source code under the MIT License.
- Replace the former end-user license agreement in the application with the
  MIT License text.
- Remove obsolete S3 and OpenStack Swift references from the application help
  and public project description.
- Add repository, contribution and security documentation.
- Bundle the patched FreeRDP backend in the signed and notarized macOS release.
