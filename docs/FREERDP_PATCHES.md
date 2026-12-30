# Änderungen an FreeRDP und SDL

RemoteDeskRDP liefert FreeRDP mit, baut es aber nicht unverändert. Zwei Patches
greifen ein, beide liegen in `scripts/patches/`:

| Patch | Ziel | Dateien |
|---|---|---|
| `freerdp-3.35.0-macos-client.patch` | FreeRDP, Tag `3.35.0` | 15 |
| `sdl-3.2.28-clipboard-poll.patch` | SDL, Tag `release-3.2.28` | 2 |

`scripts/build-freerdp-backend.sh` setzt die betroffenen Dateien zuerst per
`git checkout --` zurück und wendet dann den FreeRDP-Patch an — ein
halb zurückgenommener Baum kann so kein stillschweigend ungepatchtes Ergebnis
liefern. Den SDL-Patch reicht das Skript über die Umgebungsvariable
`REMOTEDESK_SDL_PATCH` an FreeRDPs `scripts/bundle-mac-os.sh` weiter, das ihn
nach dem Klonen anwendet.

Die Patchköpfe selbst gliedern nach Thema. Dieses Dokument gliedert nach
**Datei** und beantwortet je Datei: was wurde geändert und warum.

---

## Teil A — FreeRDP 3.35.0

### `channels/rdpsnd/client/rdpsnd_main.c`

Ton bei älteren xrdp-Servern korrigiert. Ein nicht unterstützter MP3-Eintrag verhindert die Wiedergabe über PCM nicht mehr. Der Client prüft die Länge vor dem Überspringen und behält die Reihenfolge der gültigen Formate bei.

### `scripts/bundle-mac-os.sh` (18 Zeilen)

**Was:** Ergänzt `-DWITH_CLIENT_MAC=ON` und `-DWITH_RDPEUDP=ON` in den
CMake-Argumenten, linkt OpenSSL mit `-headerpad_max_install_names` und wendet
nach dem Klonen der Abhängigkeiten den SDL-Patch
aus `REMOTEDESK_SDL_PATCH` an.

**Warum:** Das Bundling-Skript baut den nativen Cocoa-Client nicht mit. Ohne
diese Zeile entsteht nur `sdl-freerdp`, und `MacFreeRDP` stünde nicht als
Rückfall zur Verfügung. Der SDL-Patch muss nach dem Klonen greifen, damit auch
ein frischer Quellbaum ihn erhält; ein vorhandener SDL-Checkout wird vorher
zurückgesetzt.

`WITH_RDPEUDP` schaltet die UDP-Übertragung ein. FreeRDP 3.33 führt sie als
experimentell und lehnt das UDP-Angebot des Servers ohne die Option ab
(„declining UDP, built without -DWITH_RDPEUDP=ON“). Geprüft gegen Windows 11:
Der Tunnel steht, die Grafik läuft über UDP. Im Profil lässt sich UDP
weiterhin abschalten (`-multitransport`).

Seit 3.33 legt das Skript Quellen, Bau und Ergebnis unter `build-macos/` ab.

### `client/Mac/cli/MainMenu.xib` (3 Zeilen)

**Was:** Entfernt die Obergrenze der Fenstergröße und senkt die Untergrenze auf
640×480.

**Warum:** Das Fenster war auf 1024×768 festgenagelt — `minSize` war gleich
`maxSize`. Ein Vergrößern war schlicht unmöglich.

### `client/Mac/cli/AppDelegate.h` (+1 Zeile)

**Was:** Deklariert `mac_set_view_size(rdpContext*, MRDPView*)`.

**Warum:** Die Funktion wird jetzt aus `AppDelegate.m` heraus verwendet und
braucht eine sichtbare Deklaration.

### `client/Mac/cli/AppDelegate.m` (40 Zeilen)

**Was:** Hängt die Sitzungsansicht mit Autoresizing-Maske ein und hält in
`sessionViewDidResize:` `client_width`/`client_height` nach.

**Warum:** Die Ansicht wuchs nie mit dem Fenster mit. Zusätzlich ruft der
Kommandozeilen-Client `setScrollOffset:y:w:h:` nie auf, weshalb Skalierung und
Mauskoordinaten ohne diese Nachführung toter Code blieben.

### `client/Mac/CMakeLists.txt` (4 Zeilen)

**Was:** Übersetzt `client/common/client.c` nicht mehr ein zweites Mal in
`MacFreeRDP-library`, sondern verwendet die öffentlichen Funktionen aus
`freerdp-client`.

**Warum:** Die doppelte Übersetzung verweist auf versteckte interne
OAuth-/RAIL-Helfer. Seit 3.34 genügt es deshalb nicht mehr, nur `oauth2.c`
hinzuzufügen; die gemeinsamen Funktionen sollen aus derselben Bibliothek stammen.

### Renderpfad aus Upstream (kein eigener Patch mehr)

FreeRDP 3.35.0 sammelt im Ereignis `SDL_EVENT_USER_UPDATE` alle ausstehenden
Rechtecke und ruft danach einmal `drawToWindows()` auf. Unser früherer
`presentWindows()`-/`present`-Schalter entfällt vollständig. Dadurch bleiben
das neue Diagnose-Overlay und die Renderer-Ereignisse unverändert erhalten.
`client/SDL/SDL3/sdl_freerdp.cpp` wird nicht mehr gepatcht.

### `client/SDL/SDL3/sdl_context.cpp` (+220 Zeilen)

**Was:** Zwei Bereiche.

1. `handleEvent(SDL_DropEvent)` sammelt abgelegte Dateien, statt sie zu
   verwerfen, und übergibt sie beim Loslassen an den Zwischenablage-Pfad
   (`finishDrop`).
2. Die Maus-Ereignisse erkennen das Herausziehen aus dem Fenster
   (`startDragOut`): gedrückte linke Maustaste, gedrückte Wahltaste und ein
   Zeiger außerhalb des Fensters. Bei RemoteApp-Sitzungen bleibt das aus.

**Warum:** RDP hat keinen Kanal für Ziehen und Fallenlassen — die Kanalliste
kennt nur `cliprdr` und `rdpdr`. Der einzige Weg führt über die Zwischenablage.
Die Koordinatenumrechnung muss dieselbe Kette nehmen wie echte Mausereignisse
(`screenToRdp`), sonst
zeigt der Gastzeiger bei skalierten Fenstern woandershin. Die Wahltaste ist
bewusst verlangt, sonst löste jedes Herausfahren mit gedrückter Taste — etwa
beim Markieren von Text — den Vorgang aus.

### `client/SDL/SDL3/sdl_context.hpp` (+16 Zeilen)

**Was:** Deklarationen zu den obigen Änderungen in `class SdlContext`.

**Warum:** Neue Methoden und Zustandsfelder für den Ziehvorgang.

### `client/SDL/SDL3/sdl_window.cpp` (+15 Zeilen)

**Was:** Unter macOS vermessen `query()` und `rect()` die Monitore über
`queryDisplay` ohne Fenster; `createDummy` entfällt dort.

**Warum:** Zum Vermessen öffnet der SDL-Client je Display ein kleines Fenster,
schaltet es in den Vollbildmodus und liest Lage, Pixelgröße und Skalierung ab.
Unter macOS zieht dieses Fenster in einen eigenen Vollbild-Space — der ganze
Bildschirm wurde bei jedem Sitzungsstart kurz schwarz. Unter Wayland und X11
fragt FreeRDP bereits ohne Fenster ab.

### `client/SDL/SDL3/sdl_clip.cpp` (rund 190 Zeilen)

Zwei Richtungen für Ziehen und Fallenlassen. Das gewöhnliche Kopieren von
Dateien über die Zwischenablage erledigt FreeRDP seit 3.33 selbst
(`client_cliprdr_file_apple.m`).

**1. Mac → Sitzung.** `offerDroppedFiles()` kündigt dem Gast
`FileGroupDescriptorW` an, ohne die Mac-Zwischenablage anzutasten: Die Pfade
liegen prozentkodiert in `_drop_uri_list` und werden in
`ReceiveFormatDataRequestHandle` vor der Zwischenablage des Macs bedient.
`waitForDropAck()` wartet auf das Ereignis aus `ReceiveFormatListResponse`, denn
erst nach der Bestätigung liegen die Dateien in der Zwischenablage des Gasts —
ein sofortiges Strg+V ginge ins Leere.

**2. Sitzung → Mac.** `armServerFileWait()` und `fetchServerFiles()` warten nach
dem Strg+C im Gast auf dessen Formatliste, holen `FileGroupDescriptorW` und
laden die Dateien über `cliprdr_file_context_download_server_files()` sofort
herunter. Warten darf nur der SDL-Thread — ein wartender Kanal-Thread könnte die
Antworten des Servers nicht mehr annehmen.

### `client/SDL/SDL3/sdl_clip.hpp` (31 Zeilen)

**Was:** Deklarationen zu den obigen Punkten in `class sdlClip`.

**Warum:** Neue Methoden und die Felder `_drop_uri_list`, `_drop_ack` und
`_server_files`.

### `client/common/client_cliprdr_file.c` (+41 Zeilen)

**Was:** Neue Funktion `cliprdr_file_context_download_server_files()`.

**Warum:** macOS braucht zu Beginn eines Ziehvorgangs fertige Dateien. Der
Helfer erfasst die Clipboard-Generation vor der Dateiliste und verwendet das
neue `AppleOffer` aus Upstream. Download und Pfadprüfung bleiben unverändert
bei den Upstream-Helfern. Ein Wechsel der Clipboard-Generation, ein Abbruch
oder ein unvollständiger Download liefert keine Dateiliste; die temporären
Dateien werden entfernt. Zeilenumbrüche in zurückgegebenen Pfaden werden
abgewiesen, weil das Rückgabeformat einen Pfad je Zeile verwendet.

### `client/common/client_cliprdr_file_apple.h` und `.m` (+24 Zeilen)

**Was:** Ein synchroner Helfer führt den sofortigen Download auf derselben
seriellen `NSOperationQueue` wie Finder-Lesezugriffe aus.

**Warum:** Der Dateikontext hat genau eine ausstehende FILECONTENTS-Anfrage.
Ohne Serialisierung könnten ein Dateiziehvorgang und ein Finder-Lesezugriff
ihre Antworten vertauschen. Die bestehende Abbruchlogik wartet ebenfalls auf
diese Warteschlange, bevor sie den Kanal freigibt.

### `include/freerdp/client/client_cliprdr_file.h` (+17 Zeilen)

**Was:** Deklaration samt Dokumentationskommentar.

**Warum:** Der Kommentar hält fest, dass die Funktion blockiert und nur aus dem
SDL-Thread gerufen werden darf, nicht aus dem Kanal-Thread.

### Entfallen gegenüber 3.26.0

FreeRDP löst inzwischen selbst: den Baufehler in `client/Mac/Keyboard.m`, die
leere Formatliste beim Aushandeln der Zwischenablage, das Kopieren von Dateien
in beide Richtungen ohne FUSE (`WITH_CLIPRDR_FILE_APPLE`), den Fehler bei der
Prozentkodierung ([#13130](https://github.com/FreeRDP/FreeRDP/issues/13130)),
das Alpha-Blenden der Bildtexturen und den RAIL-Handshake.

---

## Teil B — SDL 3.2.28

FreeRDPs Bundling-Skript klont SDL selbst. Der Patch greift ausschließlich im
Cocoa-Treiber.

### `src/video/cocoa/SDL_cocoaevents.m` (33 Zeilen)

**Was:** Zwei Eingriffe.

1. `Cocoa_PumpEvents` gleicht die Zwischenablage zusätzlich gedrosselt ab
   (höchstens alle 250 ms) über `Cocoa_CheckClipboardUpdate`.
2. `LoadMainMenuNibIfAvailable` blendet Fenster aus dem geladenen Nib mit
   `orderOut:` aus.

**Warum:**

Zu 1: macOS meldet Änderungen der Zwischenablage nicht als Ereignis. SDL glich
sie deshalb nur in `windowDidBecomeKey` ab — solange das RDP-Fenster den
Tastaturfokus behielt, bemerkte SDL nie, dass in einem anderen Programm etwas
kopiert wurde. Der Client meldete dem Server dauerhaft
`ClientFormatList: numFormats: 0`, Einfügen in der Sitzung blieb leer. Der
Abgleich kostet nur einen Vergleich von `[NSPasteboard changeCount]` und belastet
den Renderpfad nicht.

Zu 2: Enthält das Bundle ein Main-Nib, lädt SDL es für das Menü. Cocoa zeigt
dabei jedes Fenster an, das im Nib als „Visible At Launch" markiert ist. Der
SDL-Client liegt im Bundle des Cocoa-Clients und erbte dessen `MainMenu.nib` mit
einem Sitzungsfenster von 1024×768 — bei jeder Sitzung stand ein zweites, leeres
Fenster mit dem Titel „FreeRDP" daneben. Nachgemessen mit
`CGWindowListCopyWindowInfo`: ein Prozess, zwei Fenster. Das Menü bleibt
erhalten; da SDL seine Fenster ausschließlich über `SDL_CreateWindow` anlegt,
kann ein Fenster aus dem Nib nie ein SDL-Fenster sein.

### `src/video/cocoa/SDL_cocoawindow.m` (+95 Zeilen)

**Was:** Neu hinzu kommen die Klasse `RemoteDeskDragSource` (implementiert
`NSDraggingSource`) und die exportierte Funktion `RemoteDesk_StartFileDrag()`.

**Warum:** SDL kann Ablegen nur empfangen (`performDragOperation`), aber selbst
keinen Ziehvorgang beginnen — eine öffentliche Schnittstelle dafür gibt es
nicht. Der FreeRDP-Client holt die Dateien aus dem Gast über die Zwischenablage
ab und übergibt die fertigen Pfade hier.

Zwei Feinheiten, die nicht offensichtlich sind:

- Das Ereignis wird **frisch erzeugt**, statt `currentEvent` zu benutzen —
  zwischen dem Herausziehen und dem Ende des Downloads können Sekunden liegen,
  das zuletzt verarbeitete Ereignis taugt dann nicht mehr.
- Die Quelle liegt in einer **statischen Variablen**
  (`s_remotedesk_drag_source`), weil der Ziehvorgang sie nur schwach hält; ohne
  diese Referenz würde sie vorzeitig freigegeben.

Der Vorgang meldet `NSDragOperationCopy` (Kopieren, nicht Verschieben), da die
Dateien in einem temporären Ordner liegen.

---

## Übersicht

Umfang laut `git diff --stat` in beiden Quellbäumen:

| Datei | Umfang | Grund in einem Satz |
|---|---|---|
| **FreeRDP** | **+666 / −13** | |
| `channels/rdpsnd/client/rdpsnd_main.c` | +17 / −2 | PCM trotz inkompatiblem MP3-Angebot von xrdp erhalten |
| `scripts/bundle-mac-os.sh` | 18 | Cocoa-Client, UDP und portable OpenSSL-Pfade; SDL-Patch |
| `client/Mac/cli/MainMenu.xib` | 3 | Fenster war auf 1024×768 festgenagelt |
| `client/Mac/cli/AppDelegate.h` | +1 | Deklaration zu `mac_set_view_size` |
| `client/Mac/cli/AppDelegate.m` | 40 | Ansicht wuchs nicht mit dem Fenster mit |
| `client/Mac/CMakeLists.txt` | 4 | Cocoa-Client ließ sich nicht linken |
| `client/SDL/SDL3/sdl_context.cpp` | +214 | Ablegen und Herausziehen |
| `client/SDL/SDL3/sdl_context.hpp` | +16 | Deklarationen dazu |
| `client/SDL/SDL3/sdl_window.cpp` | +15 | Monitore ohne Vollbild-Probefenster vermessen |
| `client/SDL/SDL3/sdl_clip.cpp` | 180 | Ziehen und Fallenlassen in beide Richtungen |
| `client/SDL/SDL3/sdl_clip.hpp` | +31 | Deklarationen dazu |
| `client/common/client_cliprdr_file.c` | +95 | Serverdateien sofort herunterladen |
| `client/common/client_cliprdr_file_apple.h` und `.m` | +24 | Sofortige Downloads mit Finder serialisieren |
| `include/freerdp/client/client_cliprdr_file.h` | +19 | Deklaration dazu |
| **SDL** | **+127 / −1** | |
| `src/video/cocoa/SDL_cocoaevents.m` | 33 | Zwischenablage abgleichen; Geisterfenster ausblenden |
| `src/video/cocoa/SDL_cocoawindow.m` | +95 | Ziehvorgang starten (SDL kann das nicht) |

## Einordnung

Bis auf den Linkfehler in `client/Mac/CMakeLists.txt` sind alle verbliebenen
Änderungen **Anpassungen für RemoteDesk**: Funktionen, die FreeRDP und SDL auf
macOS nicht anbieten (Ziehen und Fallenlassen), oder Verhalten, das für diesen
Anwendungsfall nicht taugt (Fenstergröße, Monitorvermessung,
Abgleich der Zwischenablage). Die früheren Fehlerbehebungen sind mit 3.33
upstream erledigt.

### Entfallen gegenüber 3.33.1

Der eigene Renderpatch ist durch den Upstream-Pfad ersetzt. Die übrigen
Anpassungen wurden gegen den unveränderten Tag 3.35.0 neu erzeugt. Insbesondere
bleiben die neuen Prüfungen bei Clipboard-Formaten, die Änderungen an der
Monitoranordnung sowie die Dialog- und UDP-Korrekturen von FreeRDP erhalten.

### Portierung auf 3.35.0

Der Patch basiert auf Commit `61927fa6a2a2176434cf9135bb70a0081da05e48`.
Bei einer lokalen Dateiauswahl per Drag-and-drop hat die eigene URI-Liste
Vorrang. Sonst prüft SDL die Herkunft der Zwischenablage über
`ownsClipboard()`. Die native Windows-Schnittstelle bleibt erhalten.
Für macOS wird die Monitorgröße weiterhin ohne Vollbildfenster ermittelt.

## Pflege

Native Regressionstests nach dem Backend-Bau:

```bash
bash scripts/test-freerdp-backend.sh
```

Sie prüfen die Upstream-Tests für Eingabe, Monitoranordnung und Clipboard-Formate
sowie den eigenen macOS-Downloadpfad mit einem simulierten Clipboard-Kanal:
Dateien und Verzeichnisse, Unicode, geänderte Clipboard-Generationen,
fehlgeschlagene Downloads und unsichere Dateinamen. Die Benutzer-Zwischenablage
wird dabei nicht gelesen oder verändert.

Die **Patchdateien sind die maßgebliche Quelle**, nicht die Arbeitskopien in
`.build/`. Jeder Bau setzt die betroffenen Dateien per `git checkout --` zurück
und wendet den Patch neu an — unaufbewahrte Änderungen im Quellbaum gehen dabei
verloren.

Patch nach einer Änderung neu erzeugen (Prosakopf erhalten, Diff neu):

```bash
cd .build/freerdp/FreeRDP
sed '/^diff --git/,$d' ../../../scripts/patches/freerdp-3.35.0-macos-client.patch > /tmp/head.txt
git diff -- $(git diff --name-only) > /tmp/diff.patch
cat /tmp/head.txt /tmp/diff.patch \
  > ../../../scripts/patches/freerdp-3.35.0-macos-client.patch
```

Vor dem Bau immer `git apply --check` laufen lassen — ein Patch, der nicht mehr
passt, würde sonst stillschweigend einen ungepatchten Bau erzeugen.
