// Deutsche Texte. Schlüssel müssen zu en.ts passen –
// scripts/verify-locales.mjs hält das fest.

export const de: Record<string, string> = {
  "desklet.open": "◉ VM-Ping-Desklet",
  "desklet.addVm": "＋ Weitere VM hinzufügen",
  "desklet.removeVm": "VM entfernen",
  "desklet.vmNumber": "VM {number}",
  "desklet.vmCount": "{count} virtuelle Maschinen",
  "desklet.every": "Alle {seconds} s",
  "desklet.idle": "Nicht eingerichtet",
  "desklet.checking": "Prüfung läuft …",
  "desklet.online": "Erreichbar",
  "desklet.offline": "Keine Antwort",
  "desklet.error": "Prüfung fehlgeschlagen",
  "desklet.enterIp": "IP-Adresse der VM eintragen",
  "desklet.lastCheck": "Zuletzt geprüft: {time}",
  "desklet.ip": "IP-Adresse der VM (IPv4 / IPv6)",
  "desklet.name": "VM-Name (optional)",
  "desklet.transparency": "Durchsichtigkeit: {percent} %",
  "desklet.transparencyHint": "Nur der Hintergrund der kompakten Ansicht wird durchsichtig. Schrift und Bedienelemente bleiben klar. 0 % = undurchsichtig, 100 % = ohne Hintergrund.",
  "desklet.powerOff": "Desklet ausschalten",
  "desklet.createShortcut": "Icon auf dem Schreibtisch anlegen",
  "desklet.shortcutCreated": "Verknüpfung angelegt: {path}",
  "desklet.namePlaceholder": "z. B. Büro-VM",
  "desklet.settings": "Desklet einrichten",
  "desklet.closeSettings": "Zur kompakten Ansicht",
  "desklet.interval": "Prüfintervall in Sekunden (3–3600)",
  "desklet.apply": "Speichern & prüfen",
  "desklet.invalidIp": "Bitte eine gültige IPv4- oder IPv6-Adresse eingeben.",
  "desklet.invalidInterval": "Bitte eine ganze Zahl zwischen 3 und 3600 eingeben.",
  "desklet.saveError": "Einstellungen konnten nicht gespeichert werden.",
  "desklet.pingError": "Ping konnte nicht ausgeführt werden. Netzwerkzugriff und lokale Berechtigungen prüfen.",
  "desklet.note": "Grün: Ping-Antwort. Rot: keine Antwort innerhalb von 2 Sekunden. Auch Firewall oder Netzwerk können die Ursache sein. Die Überwachung läuft, solange dieses Fenster geöffnet und der Mac wach ist.",
  // ─── Seitenleiste ───────────────────────────────────────────────
  "brand.subtitle": "RDP · VNC · SSH · SFTP · Mosh",
  "side.connections": "VERBINDUNGEN",
  "side.notConfigured": "nicht konfiguriert",
  "side.empty": "Noch keine gespeicherten Verbindungen.",
  "side.newProfile": "＋ Neue Verbindung",
  "side.help": "ⓘ Hilfe & Kompatibilität",
  "side.themeTitle": "Erscheinungsbild: {label}",
  "side.langTitle": "Sprache: {label}",
  "theme.auto": "Auto (folgt macOS)",
  "theme.light": "Hell",
  "theme.dark": "Dunkel",
  "lang.auto": "Auto (folgt macOS)",
  "lang.de": "Deutsch",
  "lang.en": "Englisch",

  // ─── Kopfzeile ──────────────────────────────────────────────────
  "top.eyebrow": "VERBINDUNGSPROFIL",
  "top.untitled": "Neue Verbindung",

  // ─── Zustandsmeldungen ──────────────────────────────────────────
  "state.ready": "Bereit für eine sichere Verbindung",
  "state.loadFailed": "Profile konnten nicht geladen werden: {error}",
  "state.profileLoaded": "Profil geladen",
  "state.newProfile": "Neue Verbindung anlegen",
  "state.passwordCleared": "Sitzungskennwort aus dem Schlüsselbund entfernt.",
  "state.passwordClearFailed": "Sitzungskennwort konnte nicht entfernt werden: {error}",
  "state.gatewayPasswordCleared": "Gateway-Kennwort aus dem Schlüsselbund entfernt.",
  "state.gatewayPasswordClearFailed": "Gateway-Kennwort konnte nicht entfernt werden: {error}",
  "state.saved": "Profil sicher gespeichert",
  "state.saveFailed": "Speichern fehlgeschlagen: {error}",
  "state.deleted": "Profil gelöscht",
  "state.deleteFailed": "Löschen fehlgeschlagen: {error}",
  "state.shortcutCreated": "Verknüpfung „{name}“ liegt auf dem Schreibtisch.",
  "state.shortcutFailed": "Verknüpfung konnte nicht angelegt werden: {error}",
  "state.connecting": "Verbindung wird vorbereitet …",
  "state.linkUnknown": "Die angeforderte Verbindung ist hier nicht bekannt.",
  "state.connected": "{name} wurde in einem eigenen Sitzungsfenster gestartet.",
  "state.vncConnected": "{name} ist in dieser VNC-Sitzung verbunden.",
  "state.vncWindowOpened": "VNC-Sitzung für {name} wurde in einem eigenen Fenster geöffnet.",
  "state.vncClosed": "VNC-Sitzung wurde geschlossen.",
  "state.connectFailed": "Verbindung fehlgeschlagen: {error}",
  "state.folderTwice": "Ordner ist bereits freigegeben",
  "localNetwork.denied": "RemoteDeskRDP hat keinen Zugriff auf das lokale Netzwerk. Verbindungen zu Rechnern im eigenen Netz schlagen dann ohne klare Meldung fehl. Erlaube den Zugriff unter Systemeinstellungen ▸ Datenschutz & Sicherheit ▸ Lokales Netzwerk und prüfe anschließend erneut.",
  "localNetwork.openSettings": "Systemeinstellungen öffnen",
  "localNetwork.recheck": "Erneut prüfen",
  "localNetwork.dismiss": "Ausblenden",
  "confirm.delete": "Dieses Verbindungsprofil wirklich löschen?",
  "confirm.deepLink": "Eine andere App möchte die Verbindung „{name}“ öffnen. Jetzt verbinden?",
  "confirm.deepLinkTrust": "Diesem Profil künftig vertrauen und solche Aufrufe ohne Rückfrage verbinden ({name})?",
  "state.linkDeclined": "Die angeforderte Verbindung wurde nicht geöffnet.",

  // ─── Identität ──────────────────────────────────────────────────
  "field.name": "Anzeigename",
  "field.namePlaceholder": "z. B. Büro-PC",
  "field.protocol": "Protokoll",
  "field.host": "Host oder IP-Adresse",
  "field.hostPlaceholder": "server.example.net oder 192.168.1.20",
  "field.username": "Benutzername",
  "field.domain": "Domäne",
  "field.optional": "optional",
  "field.password": "Passwort",
  "field.passwordPlaceholder": "Im macOS-Schlüsselbund speichern",
  "field.passwordNote": "Wird niemals im Profil oder als Prozessargument gespeichert.",
  "protocol.rustdesk": "RustDesk (externe App)",
  "field.rustdeskId": "RustDesk-ID",
  "rustdesk.note": "RustDesk ist im macOS-Installationspaket optional verfügbar. Passwort und Freigabe verwaltest du in RustDesk.",
  "state.rustdeskStarted": "Verbindungsanfrage für {name} an RustDesk übergeben.",
  "err.rustdeskId": "Bitte eine numerische RustDesk-ID eingeben.",
  "err.rustdeskStart": "RustDesk konnte nicht gestartet werden. Wähle im Installationspaket unter „Anpassen“ RustDesk aus.",
  "protocol.rdp": "RDP (Remotedesktop)",
  "protocol.vnc": "VNC (integrierte Sitzung)",
  "protocol.ssh": "SSH (Konsole)",
  "protocol.sftp": "SFTP/SCP (Dateikonsole)",
  "protocol.mosh": "Mosh (Konsole)",
  "action.reveal": "Anzeigen",
  "action.hide": "Verbergen",
  "action.remove": "Entfernen",

  // ─── Transport ──────────────────────────────────────────────────
  "transport.eyebrow": "TRANSPORT",
  "transport.title": "Port & Netzwerk",
  "transport.fallback": "↯ TCP-Fallback aktiv",
  "transport.udpPreferred": "UDP bevorzugen",
  "transport.autoReconnect": "Wiederverbinden",
  "transport.note": "UDP wird automatisch genutzt, wenn der Zielserver und die Firewall es erlauben. Direkte FreeRDP-Verbindungen verwenden dabei denselben Zielport wie RDP TCP; bei abweichenden Portwerten gilt der TCP-Port. Andernfalls bleibt die Sitzung über TCP aktiv.",
  "vnc.note": "Die VNC-Sitzung öffnet sich in einem eigenen Fenster von RemoteDeskRDP. Das Kennwort wird beim Verbinden abgefragt und nicht im Profil gespeichert.",
  "vnc.disconnect": "VNC-Sitzung schließen",
  "vnc.passwordRequired": "VNC-Kennwort erforderlich",
  "vnc.passwordHelp": "Kennwort für {name} eingeben.",
  "vnc.cancel": "Abbrechen",
  "vnc.savePassword": "Passwort im macOS-Schlüsselbund speichern",
  "ssh.terminal": "Terminaltyp",
  "ssh.terminalNote": "Wird als TERM an den SSH-Server übergeben. Standard: xterm-256color.",
  "ssh.terminal.xterm256": "xterm-256color — Standard",
  "ssh.terminal.xterm": "xterm — hohe Kompatibilität",
  "ssh.terminal.screen": "screen-256color — GNU-Screen-Modus",
  "ssh.terminal.tmux": "tmux-256color — tmux-Terminalmultiplexer",
  "ssh.terminal.vt100": "vt100 — sehr alte Systeme",
  "ssh.terminal.linux": "linux — lokale Linux-Konsole",
  "ssh.disconnect": "SSH-Sitzung schließen",
  "ssh.commandDetached": "Befehl im Hintergrund starten und SSH-Verbindung schließen",
  "ssh.closeAfterLaunch": "SSH-Fenster nach dem Start automatisch schließen",
  "ssh.commandDetachedNote": "Für dauerhafte Prozesse wie VBoxHeadless. Der Befehl läuft nach Ende der SSH-Verbindung weiter. Ausgabe und Fehler werden auf dem Linux-Rechner an ~/.remotedeskrdp-command.log angehängt. Anmeldeabfragen bleiben im SSH-Fenster sichtbar. Automatisches Schließen erfolgt nach erfolgreicher Übergabe; dies bestätigt noch nicht den vollständigen Start der Anwendung.",
  "ssh.commandDetachedEnded": "Befehl an den Hintergrund übergeben; SSH-Verbindung beendet. Ausgabe und Fehler stehen auf dem Linux-Rechner in ~/.remotedeskrdp-command.log.",
  "ssh.commandEnded": "SSH-Sitzung beendet. Zum erneuten Ausführen das Fenster schließen und neu verbinden.",
  "ssh.command": "Linux-Befehl automatisch ausführen (ohne X11)",
  "ssh.commandPlaceholder": "z. B. uptime oder htop",
  "ssh.commandNote": "Optionaler Befehl nach der SSH-Anmeldung. Leer lassen für eine interaktive Shell. XQuartz wird nicht benötigt. Nach Befehlsende bleibt die Ausgabe im Terminal sichtbar; für einen erneuten Start das Sitzungsfenster schließen und neu verbinden.",
  "ssh.x11.enable": "X11-Weiterleitung aktivieren (-X)",
  "ssh.x11.command": "Linux-Anwendung automatisch starten",
  "ssh.x11.commandPlaceholder": "z. B. gedit oder xterm -e htop",
  "ssh.x11.commandNote": "Optionaler Befehl auf dem Linux-Rechner. Er wird nach erfolgreicher Anmeldung ausgeführt; beim Schließen der Anwendung endet die SSH-Sitzung.",
  "ssh.x11.closeXquartz": "XQuartz nach Ende der Anwendung schließen",
  "ssh.x11.note": "Gilt nur für grafische Linux-/Unix-Anwendungen, nicht für Windows-Programme. Benötigt XQuartz auf dem Mac. Falls es fehlt, zuerst von xquartz.org installieren; RemoteDeskRDP startet XQuartz beim Verbinden automatisch. Die optionale Beendigung schließt XQuartz erst, wenn keine weitere X11-Sitzung von RemoteDeskRDP aktiv ist; andere XQuartz-Anwendungen werden dabei ebenfalls beendet.",
  "terminal.port": "SSH-Port",
  "terminal.error": "Terminalfehler",
  "terminal.ended": "[Sitzung beendet]",
  "sftp.note": "Öffnet die integrierte SFTP-Dateikonsole über SSH. Mit get und put werden Dateien sicher herunter- bzw. hochgeladen; Schlüssel- und Kennwortabfragen erscheinen direkt im Fenster.",
  "mosh.note": "Mosh baut die Anmeldung über SSH auf und nutzt danach UDP (standardmäßig 60000–61000). Mosh muss lokal installiert sein; etwa mit Homebrew: brew install mosh.",
  "unit.port": "PORT",
  "unit.px": "PX",

  // ─── Gateway ────────────────────────────────────────────────────
  "gateway.eyebrow": "GATEWAY",
  "gateway.title": "RD-Gateway",
  "gateway.enable": "Über ein Gateway verbinden",
  "gateway.host": "Gateway-Host",
  "gateway.hostNote": "Ohne Port und ohne Protokoll – nur der Name.",
  "gateway.port": "Gateway-Port",
  "gateway.username": "Gateway-Benutzer",
  "gateway.domain": "Gateway-Domäne",
  "gateway.password": "Gateway-Passwort",
  "gateway.sameAsSession": "wie die Sitzung",
  "gateway.passwordNote": "Eigener Eintrag im macOS-Schlüsselbund, getrennt vom Sitzungskennwort.",
  "gateway.note": "Bleiben Benutzer, Domäne und Passwort leer, meldet sich RemoteDeskRDP am Gateway mit den Anmeldedaten der Sitzung an. Das ist der übliche Fall; eigene Angaben braucht es nur, wenn das Gateway ein anderes Konto verlangt.",

  // ─── Anzeige ────────────────────────────────────────────────────
  "display.eyebrow": "ANZEIGE",
  "display.title": "Fenster & Auflösung",
  "display.mode": "Fenstermodus",
  "display.mode.window": "Fenster mit fester Startauflösung",
  "display.mode.workarea": "Nutzbare Bildschirmfläche füllen",
  "display.mode.fullscreen": "Vollbild (⌃⌥⏎ wechselt)",
  "display.width": "Breite",
  "display.height": "Höhe",
  "display.resize": "Verhalten beim Vergrößern",
  "display.resize.dynamic": "Auflösung mitziehen (Server muss es unterstützen)",
  "display.resize.scale": "Bild auf Fenstergröße skalieren (immer möglich)",
  "display.resize.fixed": "Feste Auflösung, Fenster nicht änderbar",
  "display.depth": "Farbtiefe",
  "display.depth.auto": "Automatisch aushandeln",
  "display.depth.32": "32 Bit – True Color mit Alphakanal",
  "display.depth.24": "24 Bit – True Color",
  "display.depth.16": "16 Bit – High Color, spürbar weniger Daten",
  "display.depth.15": "15 Bit – High Color",
  "display.depth.8": "8 Bit – 256 Farben, für sehr langsame Leitungen",
  "display.depthNote": "Eine geringere Farbtiefe überträgt weniger Daten und hilft auf schmalen Leitungen. Im lokalen Netz ist „Automatisch“ die richtige Wahl.",
  "display.resizeNote": "„Auflösung mitziehen“ ändert beim Vergrößern die Serverauflösung und benötigt den Display-Control-Kanal. Bietet der Server ihn nicht an, liefert „Bild auf Fenstergröße skalieren“ ein frei veränderbares Fenster.",

  // ─── Sitzung ────────────────────────────────────────────────────
  "session.eyebrow": "SITZUNG",
  "session.title": "Arbeitsumgebung",
  "session.keychain": "⌘ Schlüsselbund",
  "session.clipboard": "Zwischenablage freigeben",
  "session.audio": "Audio weiterleiten",
  "session.printer": "Drucker freigeben",
  "session.smartcard": "Smartcard freigeben",
  "session.video": "Videowiedergabe beschleunigen",
  "session.shares": "Freigegebene Ordner",
  "session.addFolder": "Ordner hinzufügen",
  "session.pickFolder": "Ordner für die Sitzung freigeben",
  "session.shareFallbackName": "Freigabe",
  "session.noShares": "Kein Ordner freigegeben. Freigaben erscheinen im Gastsystem unter den umgeleiteten Laufwerken.",
  "session.shareName": "Freigabename",
  "session.removeShare": "Freigabe entfernen",
  "session.remove": "Entfernen",
  "session.certificates": "Zertifikate",
  "session.cert.prompt": "Unbekannte Zertifikate ablehnen",
  "session.cert.tofu": "Beim ersten Kontakt vertrauen",
  "session.cert.ignore": "Immer ignorieren (unsicher)",

  // ─── Fußleiste ──────────────────────────────────────────────────
  "action.deleteProfile": "Profil löschen",
  "action.desktopShortcut": "Auf Schreibtisch legen",
  "action.saveProfile": "Profil sichern",
  "action.connect": "Verbinden",

  // ─── Hilfe ──────────────────────────────────────────────────────
  "help.eyebrow": "REMOTEDESKRDP",
  "help.title": "Hilfe & Kompatibilität",
  "help.close": "Schließen",

  "help.targets.h": "Unterstützte Ziele",
  "help.targets.body": "<p><b>Windows</b> über RDP oder VNC; <b>Linux</b> über RDP mit xrdp oder VNC; <b>macOS</b> über die Bildschirmfreigabe per VNC. RemoteDeskRDP öffnet VNC-Sitzungen in einem eigenen Fenster.</p>",

  "help.ports.h": "Ports",
  "help.ports.body": "<p>RDP TCP und UDP: 3389. Beide Werte sind pro Profil anpassbar.</p>",
  "help.vnc.h": "VNC-Sitzung",
  "help.vnc.body": "<p>VNC öffnet sich in einem eigenen Fenster von RemoteDeskRDP; das Hauptfenster bleibt zum Verwalten der Profile frei. Der integrierte Viewer spricht Standard-RFB und funktioniert damit mit gängigen VNC-Servern, einschließlich TightVNC, ohne serverspezifischen Pfad. Der Standardport ist 5900. Das Kennwort wird nur beim Verbinden abgefragt und nicht im Profil gespeichert. Für die lokale Verbindung zwischen Anzeige und App wird ausschließlich eine kurzlebige Loopback-Verbindung verwendet. RDP-Optionen wie Gateway, Laufwerke oder dynamische Auflösung gelten nur für RDP und bleiben bei VNC bewusst ausgeblendet.</p>",
  "help.ssh.h": "SSH-Konsole",
  "help.ssh.body": "<p>SSH öffnet eine interaktive Konsole in einem eigenen RemoteDeskRDP-Fenster. Die App nutzt den macOS-Systemclient <code>/usr/bin/ssh</code> mit einem Pseudo-Terminal; Passwort-, Schlüssel- und Hostschlüsselabfragen erscheinen daher direkt in der Konsole. Standardport ist 22. Benutzername, Port und Terminaltyp gehören ins Profil. Der Terminaltyp wird als <code>TERM</code> an den Server übergeben; <code>xterm-256color</code> ist die passende Vorgabe für die integrierte Konsole.</p><p>Optional schaltet das Profil X11-Weiterleitung mit <code>-X</code> ein. Das gilt nur für grafische Linux-/Unix-Anwendungen, nicht für Windows-Programme. Dafür muss <b>XQuartz</b> auf dem Mac installiert sein; RemoteDeskRDP startet es beim Verbinden und übergibt dessen Anzeige an SSH. Ein hinterlegter Linux-Befehl wie <code>gedit</code> oder <code>xterm -e htop</code> startet die Anwendung automatisch. Sie erscheint in einem XQuartz-Fenster auf dem Mac.</p><p>Ohne X11 kann ein Linux-Befehl wie <code>uptime</code> oder <code>htop</code> automatisch nach der Anmeldung ausgeführt werden. Dafür den Befehl im SSH-Profil eintragen und X11 ausgeschaltet lassen; XQuartz wird nicht benötigt. Ein leeres Befehlsfeld öffnet eine interaktive Shell. Nach Befehlsende bleibt die Ausgabe sichtbar. Zum erneuten Ausführen das Sitzungsfenster schließen und neu verbinden.</p><p>Für dauerhafte Prozesse wie <code>VBoxHeadless</code> kann „Befehl im Hintergrund starten und SSH-Verbindung schließen“ aktiviert werden. Der Befehl läuft dann unabhängig von der SSH-Verbindung weiter; Ausgabe und Fehler stehen auf dem Linux-Rechner in <code>~/.remotedeskrdp-command.log</code>. Zusätzlich lässt sich das SSH-Fenster nach der Übergabe automatisch schließen. Passwort- und Hostschlüsselabfragen bleiben sichtbar; bei einem SSH-Fehler bleibt das Fenster geöffnet. Die erfolgreiche Übergabe bestätigt den Hintergrundstart, nicht den vollständigen Start der VM. Bei deaktivierter Hintergrundoption bleibt der Befehl an die Sitzung gebunden und kann beim Schließen beendet werden.</p>",
  "help.sftp.h": "SFTP/SCP-Dateikonsole",
  "help.sftp.body": "<p>SFTP öffnet eine sichere, interaktive Dateikonsole im eigenen Fenster und nutzt den im Profil hinterlegten SSH-Benutzer, Port sowie Schlüssel oder Kennwortabfrage. <code>ls</code> listet Dateien, <code>cd</code> wechselt Ordner, <code>get</code> lädt herunter und <code>put</code> lädt hoch. SFTP und SCP nutzen dieselbe SSH-Absicherung; die Sitzung verwendet den macOS-Systemclient <code>/usr/bin/sftp</code>.</p>",
  "help.mosh.h": "Mosh-Konsole",
  "help.mosh.body": "<p>Mosh ist eine robuste Terminalverbindung für wechselnde oder instabile Netze. Die Anmeldung läuft über SSH; anschließend fließt die Sitzung über UDP, standardmäßig im Bereich 60000–61000. Das Ziel benötigt <code>mosh-server</code>. RemoteDeskRDP bindet Mosh nicht mit ein, sondern verwendet eine vorhandene lokale Installation unter <code>/opt/homebrew/bin/mosh</code>, <code>/usr/local/bin/mosh</code> oder <code>/usr/bin/mosh</code>. So bleibt die App bei Weitergabe frei von einer Mosh-Lizenzbindung.</p>",
  "help.gateway.h": "Über ein Gateway verbinden",
  "help.gateway.body": "<p>Ein RD-Gateway (auch RDS-Gatewayserver) nimmt die Verbindung von außen entgegen und reicht sie im Firmennetz an den eigentlichen Rechner weiter. Es tunnelt RDP dabei über HTTPS, weshalb der Port üblicherweise 443 lautet. Tragen Sie unter GATEWAY nur den Namen ein – Port, Protokoll und Schrägstriche gehören nicht in das Feld, der Port hat ein eigenes.</p><p>Bleiben Benutzer, Domäne und Passwort des Gateways leer, wird die Anmeldung der Sitzung mitbenutzt. Das ist der Normalfall. Nur wenn das Gateway ein eigenes Konto verlangt, füllen Sie die drei Felder; das Passwort landet dann als getrennter Eintrag im Schlüsselbund.</p><p>Sonderzeichen im Gateway-Passwort sind zulässig. RemoteDeskRDP maskiert Komma, Backslash und Anführungszeichen selbsttätig, bevor es die Angaben an FreeRDP übergibt – ohne diese Maskierung würde ein Anführungszeichen das Gateway stillschweigend übergehen und die Verbindung direkt zum Ziel versuchen.</p>",

  "help.udp.h": "UDP und Video",
  "help.udp.body": "<p>RDP versucht UDP-Multitransport und fällt bei nicht verfügbarem UDP auf TCP zurück. Video ist kein zugesagtes Feature; falls Server, Netzwerk und Codecs es ermöglichen, wird es bestmöglich weitergegeben.</p>",
  "help.reconnect.h": "Wiederverbinden nach einem Aussetzer",
  "help.reconnect.body": "<p>Ohne diesen Schalter beendet FreeRDP die Sitzung beim ersten verlorenen Takt endgültig – die Wiederverbindung ist dort standardmäßig ausgeschaltet. Ist sie an, versucht der Client bis zu zwanzigmal, die bestehende Sitzung fortzusetzen; Fenster, angemeldete Programme und Zwischenablage bleiben erhalten.</p><p>Wirksam wird das nur, wenn der Server beim Anmelden eine Wiederverbindungs-Kennung ausgegeben hat. Tut er das nicht, bleibt der Schalter folgenlos – schaden kann er nicht.</p><p>Häufige Ursache für Aussetzer sind virtuelle Maschinen, die der Wirt anhält, weil sie untätig wirken. Bei Parallels heisst die Einstellung „Bei Untätigkeit anhalten“ unter Konfigurieren ▸ Optionen ▸ Optimierung; ist sie an, friert die Maschine während einer RDP-Sitzung regelmässig ein.</p>",

  "help.display.h": "Fenstergröße und Auflösung",
  "help.display.body": "<p>Der Fenstermodus legt die Startgröße fest: feste Auflösung, nutzbare Bildschirmfläche oder Vollbild. „Auflösung mitziehen“ ändert beim Vergrößern die Serverauflösung und benötigt den Display-Control-Kanal des Servers. Fehlt er, liefert „Bild auf Fenstergröße skalieren“ ein frei veränderbares Fenster, dessen Bild mitwächst. Im Vollbild wechselt ⌃⌥⏎ zurück.</p>",

  "help.files.h": "Dateien austauschen",
  "help.files.body": "<p>Kopieren und Einfügen funktioniert in beide Richtungen, für Text wie für Dateien. Dateien aus der Sitzung werden erst beim Einfügen auf dem Mac heruntergeladen; bei großen Dateien dauert das entsprechend.</p><p><b>Vom Mac in die Sitzung ziehen:</b> Dateien aus dem Finder einfach ins Sitzungsfenster ziehen und dort fallen lassen. Sie landen an der Stelle des Loslassens.</p><p><b>Aus der Sitzung auf den Mac ziehen:</b> Datei im Gastsystem anklicken, dann <b>die Wahltaste ⌥ gedrückt halten</b> und mit gedrückter Maustaste aus dem Fenster ziehen. Die Wahltaste ist nötig, weil RDP kein Ziehen und Fallenlassen kennt: Der Client kann nicht sehen, was im Gastsystem gezogen wird, und wertet erst die Wahltaste als Auftrag, die Auswahl zu kopieren und den Ziehvorgang auf dem Mac fortzusetzen. Ohne sie würde jedes Herausfahren mit gedrückter Maustaste – etwa beim Markieren von Text – den Vorgang auslösen.</p>",

  "help.folders.h": "Ordner statt einzelner Dateien",
  "help.folders.body": "<p>Ob ganze Ordner übertragen werden, entscheidet das Gastsystem – nicht RemoteDeskRDP.</p><ul><li><b>Windows:</b> Ordner kommen samt Unterordnern in beide Richtungen an.</li><li><b>Linux mit xrdp:</b> Ordner werden in beiden Richtungen abgelehnt. Einzelne Dateien funktionieren, auch mehrere auf einmal.</li></ul><p>Die Grenze liegt in xrdp selbst: Dessen Dienst <i>chansrv</i> verwirft beim Empfang jeden Eintrag, der ein Verzeichnis ist oder in einem Unterordner liegt, und bietet in der Gegenrichtung Ordner gar nicht erst an. Weil dadurch die gesamte Liste leer ankommt, meldet das Gastsystem einen leeren Dateinamen und „Vorgang wird nicht unterstützt“. Ein Client kann daran nichts ändern – RemoteDeskRDP sendet eine vollständige, protokollkonforme Liste, wie der Gegentest mit Windows zeigt.</p><p>Für Ordner auf Linux-Zielen daher entweder die <b>Ordnerfreigabe</b> nutzen – sie erscheint im Gast als Laufwerk und kennt diese Einschränkung nicht – oder den Ordner vorher in ein Archiv packen und dieses übertragen.</p>",

  "help.limits.h": "Zeitliche Grenzen beim Dateiaustausch",
  "help.limits.body": "<p>RDP überträgt Dateien nicht in einem Rutsch, sondern stückweise auf Anfrage. Daraus ergeben sich mehrere Fristen; wird eine überschritten, bricht der jeweilige Vorgang still ab.</p><ul><li><b>Ablegen in der Sitzung:</b> 3 Sekunden, bis das Gastsystem die angebotene Dateiliste bestätigt. Danach vergehen 150 Millisekunden, bevor das Einfügen ausgelöst wird.</li><li><b>Herausziehen aus der Sitzung:</b> 10 Sekunden, bis das Gastsystem nach dem Kopieren meldet, welche Dateien es hat.</li><li><b>Dateinamen abrufen:</b> 10 Sekunden.</li><li><b>Inhalte herunterladen:</b> 30 Sekunden je Teilstück, insgesamt höchstens 10 Minuten. Eine Größenbegrenzung gibt es nicht.</li></ul><p>Beim Herausziehen gilt zusätzlich eine Grenze, die nicht von einer Uhr kommt: macOS kann einen Ziehvorgang nur beginnen, solange die Maustaste gedrückt ist. Dauert das Herunterladen länger, als Sie halten, unterbleibt der Ziehvorgang – die Dateien liegen dann aber in der Zwischenablage und lassen sich einfügen.</p>",

  "help.printer.h": "Drucker freigeben",
  "help.printer.body": "<p>Der Schalter reicht alle auf dem Mac eingerichteten Drucker an die Sitzung weiter – RemoteDeskRDP übergibt dafür <i>/printer</i> an FreeRDP, das die Warteschlangen über CUPS ausliest. Im Gastsystem erscheinen sie als eigene Drucker; ein Ausdruck von dort landet auf dem Mac.</p><p>Ob das gelingt, entscheidet die Gegenstelle: Sie muss zum gemeldeten Gerät einen Treiber besitzen. Windows bringt dafür in der Regel etwas Passendes mit. Fehlt der Treiber, taucht der Drucker zwar auf, nimmt aber keine Aufträge an. Ändert sich die Druckerliste auf dem Mac, wirkt das erst in einer neu aufgebauten Sitzung.</p>",

  "help.smartcard.h": "Smartcard freigeben",
  "help.smartcard.body": "<p>Reicht angeschlossene Kartenleser an die Sitzung weiter – etwa zur Anmeldung per Karte, für digitale Signaturen oder VPN-Zugänge im Gastsystem. macOS bringt den nötigen Unterbau (PCSC) selbst mit; ein zusätzlicher Dienst ist nicht einzurichten.</p>",

  "help.video.h": "Videowiedergabe beschleunigen",
  "help.video.body": "<p>Spielt das Gastsystem Video ab, kann es den Bildstrom als H.264 gesondert übertragen, statt ihn über den gewöhnlichen Bildschirmweg zu schicken. Das spart Bandbreite und macht Bewegtbild flüssiger. Der Server muss den Kanal anbieten; tut er es nicht, bleibt der Schalter folgenlos.</p><p><b>Nicht enthalten: Webcams.</b> Eine Kamera vom Mac in die Sitzung durchzureichen ist mit FreeRDP unter macOS nicht möglich – der dafür vorgesehene Kanal besitzt nur ein Linux-Backend. Dieser Schalter betrifft ausschließlich Video, das <i>in</i> der Sitzung abgespielt wird.</p>",

  "help.security.h": "Sicherheit",
  "help.security.body": "<p>Zugangsdaten gehören in den macOS-Schlüsselbund. Zertifikatsänderungen werden standardmäßig angezeigt. Nie Zertifikate blind ignorieren.</p><p>Wird ein Profil gelöscht, entfernt RemoteDeskRDP auch dessen Kennwörter aus dem Schlüsselbund – sowohl das der Sitzung als auch das des Gateways. Es bleibt also nichts Verwaistes zurück.</p>",

  "help.localNetwork.h": "Lokales Netzwerk (macOS-Freigabe)",
  "help.localNetwork.body": "<p>macOS fragt beim ersten Verbindungsaufbau, ob RemoteDeskRDP auf Geräte im lokalen Netzwerk zugreifen darf. Ohne diese Freigabe scheitern Verbindungen zu Rechnern im eigenen Netz nur mit <code>CONNECT_FAILED</code> oder „No route to host“, während Rechner im Internet oder über ein Gateway weiter erreichbar sind. Die App prüft die Freigabe beim Start gegen das Standard-Gateway und nach einem solchen Fehler gegen den betroffenen Zielrechner; fehlt sie, erscheint oben im Editor ein Hinweis mit Sprung in die Systemeinstellungen.</p><p>macOS ordnet die Freigabe über den Fingerabdruck der ausführbaren Datei zu. Liegt dieselbe Programmdatei noch an einem zweiten Ort (etwa ein geöffnetes Disk-Image oder ein Entwicklungsbuild), kann die Freigabe dessen Regel treffen und ohne Nachfrage abgewiesen werden. Dasselbe passiert nach einem Update, solange macOS noch den Fingerabdruck der vorherigen Version kennt; deshalb meldet sich RemoteDeskRDP nach jedem Update beim ersten Start einmalig selbst neu beim System an. Hilft das nicht: Disk-Image auswerfen, weitere Kopien löschen, den Schalter unter Systemeinstellungen ▸ Datenschutz & Sicherheit ▸ Lokales Netzwerk aus- und wieder einschalten und RemoteDeskRDP neu starten. Ältere Einträge gelöschter Testversionen in dieser Liste sind harmlos und lassen sich nicht einzeln entfernen.</p>",

  "help.appearance.h": "Erscheinungsbild und Sprache",
  "help.appearance.body": "<p>Unten in der Seitenleiste stehen zwei kleine Schalter. Der linke wechselt das Erscheinungsbild zwischen <b>Auto</b>, <b>Hell</b> und <b>Dunkel</b>, der rechte die Sprache zwischen <b>Auto</b>, <b>Deutsch</b> und <b>Englisch</b>. In der Stellung Auto folgt die App der Einstellung von macOS.</p><p>Beides gilt für das Programm als Ganzes, nicht je Verbindung, und bleibt über einen Neustart hinaus erhalten. Das Sitzungsfenster selbst wird vom Gastsystem gezeichnet und daher nicht mitgeschaltet.</p>",

  "help.dualbeam.h": "DualBeam",
  "help.dualbeam.body": "<p>RemoteDeskRDP ist eine Standalone-App und akzeptiert versionierte Profil-Aufrufe von DualBeam. Damit bleibt die Integration ohne feste Plugin-API möglich.</p><p>Updates holt sich die App wie DualBeam selbst: Beim Start prüft sie auf eine neue Fassung, über das Menü <b>RemoteDeskRDP ▸ Nach Updates suchen…</b> lässt sich die Prüfung jederzeit anstoßen. Laufende Sitzungen werden vor einem Neustart abgefragt.</p>",

  // ─── Lizenz ─────────────────────────────────────────────────────
  "side.license": "§ Lizenz",
  "license.eyebrow": "RECHTLICHES",
  "license.title": "Lizenz",
  "license.close": "Schließen",

  "license.mit.h": "RemoteDeskRDP – MIT-Lizenz",
  "license.mit.body":
    "<p>RemoteDeskRDP ist freie Open-Source-Software. Der Quellcode darf unter den Bedingungen der MIT-Lizenz verwendet, kopiert, verändert, zusammengeführt, veröffentlicht, verbreitet, unterlizenziert und verkauft werden.</p>" +
    "<p><b>Copyright © 2026 Norbert Jander</b></p>" +
    "<p>Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated documentation files (the “Software”), to deal in the Software without restriction, including without limitation the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is furnished to do so, subject to the following conditions:</p>" +
    "<p>The above copyright notice and this permission notice shall be included in all copies or substantial portions of the Software.</p>" +
    "<p>THE SOFTWARE IS PROVIDED “AS IS”, WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.</p>",

  "license.rustdesk.h": "RustDesk 1.5.5 – Lizenz AGPL-3.0",
  "license.rustdesk.body": "<p>© RustDesk contributors. Optionale, eigenständige, unveränderte Anwendung. Lizenztext im App-Paket unter Resources/resources/licenses/RustDesk-AGPL.txt. Quellcode</p><p style='overflow-wrap:anywhere;user-select:text'>https://github.com/nojan01/RemoteDeskRDP/releases/download/v0.7.26/rustdesk-1.5.5-source.tar.gz</p>",
  "license.modules.h": "Verwendete Module und deren Lizenzen",
  "license.modules.body":
    "<p>RemoteDeskRDP liefert die folgenden Fremdkomponenten mit. Maßgeblich ist jeweils der vollständige Lizenztext des Projekts.</p>" +
    "<p><b>Apache-2.0</b></p>" +
    "<ul><li><b>FreeRDP 3.34.2</b> – RDP-Protokoll (<code>libfreerdp3</code>, <code>libfreerdp-client3</code>, <code>libwinpr3</code>, <code>libwinpr-tools3</code>, <code>libfreerdp-server3</code>, <code>libfreerdp-server-proxy3</code>, <code>libMacFreeRDP-library</code>)</li>" +
    "<li><b>OpenSSL 3</b> – Verschlüsselung (<code>libssl</code>, <code>libcrypto</code>)</li></ul>" +
    "<p><b>GNU LGPL 2.1 oder später</b></p>" +
    "<ul><li><b>FFmpeg 8.0.1</b> – Bildskalierung (<code>libavutil</code>, <code>libswscale</code>). Gebaut ohne <code>--enable-gpl</code> und ohne <code>--enable-nonfree</code>, es gilt daher die LGPL.</li>" +
    "<li><b>libusb 1.0.29</b> – USB-Weiterleitung</li></ul>" +
    "<p><b>zlib-Lizenz</b></p>" +
    "<ul><li><b>SDL 3.2.28</b> – Fenster, Eingabe, Darstellung (<code>libSDL3</code>), dazu <code>libSDL3_image</code> und <code>libSDL3_ttf</code></li>" +
    "<li><b>zlib 1.3.1.2</b> – Datenkomprimierung</li></ul>" +
    "<p><b>BSD-2-Clause</b></p>" +
    "<ul><li><b>OpenH264</b> (Cisco Systems) – H.264-Videokodierung</li></ul>" +
    "<p><b>BSD-3-Clause</b></p>" +
    "<ul><li><b>Opus</b> (Xiph.Org u. a.) – Audiokodierung</li>" +
    "<li><b>uriparser</b> – URI-Auswertung</li></ul>" +
    "<p><b>MIT</b></p>" +
    "<ul><li><b>json-c</b> – JSON-Auswertung</li>" +
    "<li><b>xterm.js 5</b> und <b>portable-pty 0.9</b> – eingebettete SSH-Konsole und Pseudo-Terminal</li></ul>" +
    "<p><b>Fraunhofer FDK AAC Codec Library</b></p>" +
    "<ul><li><b>fdk-aac 2.0.3</b> – Tonübertragung einer laufenden Sitzung. Eigene Lizenz der Fraunhofer-Gesellschaft; sie erteilt <b>keine Patentlizenz</b>. Für den Einsatz in einem Produkt kann eine gesonderte Patentlizenz erforderlich sein; die Lizenz nennt dafür Via Licensing oder die Patentinhaber unmittelbar. Verwendet wird AAC allein für den Tonkanal (<code>rdpsnd</code>), nicht zum Erzeugen oder Weitergeben von Audiodateien: Windows-Gegenstellen handeln damit rund 160 kbit/s aus, ohne AAC wären es über PCM rund 1 400 kbit/s.</li></ul>" +
    "<p><b>Programmgerüst der Anwendung</b></p>" +
    "<ul><li><b>Tauri 2</b> sowie <code>tauri-plugin-dialog</code> und <code>tauri-plugin-deep-link</code> – MIT oder Apache-2.0</li>" +
    "<li><b>serde</b>, <b>serde_json</b>, <b>dirs</b>, <b>security-framework</b>, <b>reqwest</b>, <b>chrono</b>, <b>hmac</b>, <b>sha2</b>, <b>hex</b> und <b>quick-xml</b> – MIT oder Apache-2.0</li>" +
    "<li><b>SolidJS</b>, <b>Vite</b> – MIT</li>" +
    "<li><b>TypeScript</b> – Apache-2.0</li></ul>",

  "license.novnc.h": "noVNC – Lizenzhinweis (MPL-2.0)",
  "license.novnc.body":
    "<p>RemoteDeskRDP enthält <b>noVNC 1.7.0</b> als integrierte, browserbasierte Standard-RFB/VNC-Anzeige. noVNC steht unter der <b>Mozilla Public License 2.0 (MPL-2.0)</b>.</p>" +
    "<p>Der vollständige Lizenztext liegt dem Programm bei unter <code>RemoteDeskRDP.app/Contents/Resources/resources/licenses/noVNC-LICENSE.txt</code>. Der Quelltext ist beim Projekt <a href=\"https://github.com/novnc/noVNC\">github.com/novnc/noVNC</a> verfügbar.</p>",

  "license.source.h": "Quelltext der Fremdkomponenten",
  "license.source.body":
    "<p>Für die unter der <b>GNU LGPL 2.1</b> stehenden Bibliotheken (FFmpeg, libusb) sowie für <b>fdk-aac</b> besteht die Pflicht, den zugehörigen Quelltext bereitzustellen. Alle genannten Bibliotheken sind als eigenständige, dynamisch geladene Dateien im Programmpaket abgelegt und können dort ausgetauscht werden.</p>" +
    "<p>Der Quelltext aller Fremdkomponenten ist unverändert bei den jeweiligen Projekten erhältlich; die verwendeten Fassungen sind oben mit Versionsnummer benannt. Auf Anfrage stellt der Urheber die verwendeten Quellen kostenfrei bereit.</p>" +
    "<p>Die vollständigen Lizenztexte liegen dem Programm bei. Sie finden sie im Programmpaket unter <code>RemoteDeskRDP.app/Contents/Resources/resources/freerdp/</code> – die Apache-2.0-Lizenz von FreeRDP als <code>FREERDP-LICENSE.txt</code>, die der mitgelieferten Bibliotheken im Unterordner <code>licenses/</code>. Die MPL-2.0-Lizenz von noVNC sowie die MIT-Lizenztexte von xterm.js und portable-pty liegen daneben unter <code>resources/licenses/</code>.</p>",

  "license.freerdp.h": "Geänderte Dateien in FreeRDP und SDL",
  "license.freerdp.body":
    "<p>Die Apache-2.0-Lizenz verlangt, geänderte Dateien kenntlich zu machen. RemoteDeskRDP verändert FreeRDP 3.34.2 in <b>15 Dateien</b> und SDL 3.2.28 in <b>2 Dateien</b>:</p>" +
    "<p><b>FreeRDP 3.34.2</b></p>" +
    "<ul><li><code>channels/rdpsnd/client/rdpsnd_main.c</code> – überspringt nicht unterstützte MP3-Einträge von xrdp.</li><li><code>scripts/bundle-mac-os.sh</code> – baut zusätzlich den Cocoa-Client und die UDP-Übertragung mit und wendet den SDL-Patch an.</li>" +
    "<li><code>client/Mac/cli/MainMenu.xib</code> – hebt die feste Fenstergröße von 1024 × 768 auf.</li>" +
    "<li><code>client/Mac/cli/AppDelegate.h</code> – Deklaration zu <code>mac_set_view_size</code>.</li>" +
    "<li><code>client/Mac/cli/AppDelegate.m</code> – lässt die Sitzungsansicht mit dem Fenster mitwachsen.</li>" +
    "<li><code>client/Mac/CMakeLists.txt</code> – verwendet gemeinsame Clientfunktionen ohne doppelte Übersetzung.</li>" +
    "<li><code>client/SDL/SDL3/sdl_context.cpp</code> und <code>.hpp</code> – nimmt abgelegte Dateien entgegen und erkennt das Herausziehen.</li>" +
    "<li><code>client/SDL/SDL3/sdl_window.cpp</code> – vermisst die Monitore ohne Vollbild-Probefenster und verhindert so den kurz schwarzen Bildschirm beim Start.</li>" +
    "<li><code>client/SDL/SDL3/sdl_clip.cpp</code> und <code>.hpp</code> – bedient Ziehen und Fallenlassen in beide Richtungen über die Zwischenablage.</li>" +
    "<li><code>client/common/client_cliprdr_file.c</code> – ergänzt <code>cliprdr_file_context_download_server_files</code>, das Dateien aus der Sitzung sofort herunterlädt.</li>" +
    "<li><code>client/common/client_cliprdr_file_apple.m</code> und <code>.h</code> – serialisiert sofortige Downloads mit Finder-Lesezugriffen.</li>" +
    "<li><code>include/freerdp/client/client_cliprdr_file.h</code> – Deklaration dazu.</li></ul>" +
    "<p><b>SDL 3.2.28</b></p>" +
    "<ul><li><code>src/video/cocoa/SDL_cocoaevents.m</code> – gleicht die Zwischenablage gedrosselt ab und blendet ein leeres Fenster aus dem Main-Nib aus.</li>" +
    "<li><code>src/video/cocoa/SDL_cocoawindow.m</code> – erlaubt es, einen macOS-Ziehvorgang zu starten.</li></ul>" +
    "<p>Bis auf den Linkfehler sind alle Änderungen Anpassungen für RemoteDeskRDP. Die vollständigen Änderungen liegen als Patchdateien bei.</p>",

  // ─── Fehlermeldungen des Backends ───────────────────────────────
  "err.profileNeedsIdAndName": "Ein Profil benötigt eine ID und einen Namen.",
  "err.hostRequired": "Bitte einen gültigen Hostnamen oder eine IP-Adresse angeben.",
  "err.hostColon": "Den Port bitte im Feld „Port“ eintragen, nicht hinter dem Hostnamen.",
  "err.portRange": "Ports müssen zwischen 1 und 65535 liegen.",
  "err.windowTooSmall": "Die Fenstergröße muss mindestens 640 × 480 Pixel betragen.",
  "err.oddDimensions": "Breite und Höhe müssen gerade Werte sein.",
  "err.gatewayHostRequired": "Bitte einen gültigen Gateway-Hostnamen angeben.",
  "err.gatewayHostSpace": "Der Gateway-Hostname darf keine Leerzeichen enthalten.",
  "err.gatewayHostColon": "Der Gateway-Hostname darf keinen Doppelpunkt enthalten – der Port gehört in das eigene Feld.",
  "err.gatewayPortRange": "Der Gateway-Port muss zwischen 1 und 65535 liegen.",
  "err.shareNeedsNameAndPath": "Eine Ordnerfreigabe braucht Name und Pfad.",
  "err.shareNoComma": "Die Ordnerfreigabe „{0}“ darf kein Komma enthalten – FreeRDP trennt damit Name und Pfad.",
  "err.badProfileId": "Ungültige Profil-ID für den Schlüsselbund.",
  "err.emptyPassword": "Das Kennwort darf nicht leer sein oder Zeilenumbrüche enthalten.",
  "err.keychain": "Schlüsselbund: {0}",
  "err.keychainOnlyMacos": "Der macOS-Schlüsselbund ist nur unter macOS verfügbar.",
  "err.profileDirectory": "Profilordner: {0}",
  "err.profileFileUnreadable": "Profildatei konnte nicht gelesen werden: {0}",
  "err.profileFileInvalid": "Ungültige Profildatei: {0}",
  "err.profileWrite": "Profildatei konnte nicht geschrieben werden: {0}",
  "err.profileWriteNoTempFile": "Profildatei konnte nicht geschrieben werden: keine freie temporäre Datei im Profilordner.",
  "err.profileLock": "Profildatei ist gerade gesperrt.",
  "err.argumentLineBreak": "Dieses Feld darf keinen Zeilenumbruch enthalten.",
  "err.xquartz": "XQuartz konnte nicht gestartet werden: {0}",
  "err.freerdpStart": "FreeRDP konnte nicht gestartet werden: {0}",
  "err.freerdpInput": "FreeRDP-Eingabe: {0}",
  "err.freerdpExited": "FreeRDP wurde beendet: {0}",
  "err.freerdpExitedUnexpectedly": "FreeRDP wurde unerwartet beendet ({0}).",
  "err.rdpProfileRequired": "Diese Einstellung ist nur für RDP-Profile verfügbar.",
  "err.vncProfileRequired": "Diese Funktion ist nur für VNC-Profile verfügbar.",
  "err.vncAlreadyRunning": "Für dieses Profil läuft bereits eine VNC-Sitzung.",
  "err.vncProxyStart": "Der lokale VNC-Proxy konnte nicht gestartet werden: {0}",
  "err.vncEmbeddedOnly": "VNC-Sitzungen werden in RemoteDeskRDP geöffnet.",
  "err.vncDisconnected": "Die VNC-Verbindung wurde getrennt.",
  "err.sshStart": "Die SSH-Sitzung konnte nicht gestartet werden: {0}",
  "err.sshNotRunning": "Für dieses Profil läuft keine SSH-Sitzung.",
  "err.sshAlreadyRunning": "Für dieses Profil läuft bereits eine SSH-Sitzung.",
  "err.sshWrite": "SSH-Eingabe: {0}",
  "err.sshResize": "SSH-Terminalgröße: {0}",
  "err.sshStop": "SSH-Sitzung beenden: {0}",
  "err.sshTerminalInvalid": "Der SSH-Terminaltyp darf nur Buchstaben, Ziffern, Punkt, Unterstrich, Plus und Bindestrich enthalten.",
  "err.sshCommandInvalid": "Der SSH-Startbefehl darf höchstens 1024 Bytes lang sein.",
  "err.x11CommandInvalid": "Der X11-Startbefehl darf höchstens 1024 Zeichen lang sein.",
  "err.xquartzNotInstalled": "XQuartz ist für X11-Weiterleitung erforderlich. Bitte zuerst von xquartz.org installieren.",
  "err.xquartzStart": "XQuartz konnte nicht gestartet werden: {0}",
  "err.xquartzNotReady": "XQuartz wurde gestartet, war aber noch nicht bereit. Bitte kurz warten und erneut verbinden.",
  "err.sshEmbeddedOnly": "SSH-Sitzungen werden in RemoteDeskRDP geöffnet.",
  "err.terminalProfileRequired": "Diese Funktion ist nur für SSH-, SFTP- oder Mosh-Profile verfügbar.",
  "err.sftpEmbeddedOnly": "SFTP-Sitzungen werden in RemoteDeskRDP geöffnet.",
  "err.moshEmbeddedOnly": "Mosh-Sitzungen werden in RemoteDeskRDP geöffnet.",
  "err.moshNotInstalled": "Mosh ist nicht installiert. Installieren Sie es beispielsweise mit: brew install mosh",
  "err.terminalClose": "Terminalfenster konnte nicht geschlossen werden: {0}",
  "err.nameAndHostRequired": "Bitte Name und Host angeben.",
  "err.leadingDash": "Host, Benutzername und Gateway dürfen nicht mit „-“ beginnen.",
  "err.configDirMissing": "Der Konfigurationsordner des Benutzers wurde nicht gefunden.",
  "err.keychainInvalidUtf8": "Der gespeicherte Schlüsselbundeintrag ist kein gültiger Text.",
  "err.backendOverrideMissing": "Das über {0} angegebene RDP-Backend existiert nicht.",
  "err.backendMissing": "Das eingebettete RDP-Backend fehlt. Bitte die App neu installieren oder das Backend mit scripts/build-freerdp-backend.sh bauen.",
  "err.freerdpStdin": "Die Eingabe des RDP-Backends konnte nicht geöffnet werden.",
  "err.objectStorageMoved": "S3- und Swift-Profile werden hier nicht mehr unterstützt; bitte DualBeam verwenden.",
  "err.objectEmbeddedOnly": "S3- und Swift-Profile lassen sich hier nicht öffnen; bitte DualBeam verwenden.",
  "err.shortcutProfileMissing": "Das Profil ist nicht gespeichert.",
  "err.desktopMissing": "Der Schreibtisch-Ordner wurde nicht gefunden.",
  "err.shortcutNameTaken": "Auf dem Schreibtisch ist kein freier Name für die Verknüpfung mehr.",
  "err.shortcutUnsupported": "Schreibtisch-Verknüpfungen gibt es nur unter macOS.",
  "menu.checkUpdates": "Nach Updates suchen …",
  "update.checking": "Suche nach Updates …",
  "update.upToDate": "RemoteDeskRDP {version} ist aktuell.",
  "update.available": "RemoteDeskRDP {version} ist verfügbar (installiert: {current}).",
  "update.question": "Jetzt herunterladen und installieren? RemoteDeskRDP startet danach neu.",
  "update.sessionsOpen": "Es sind noch {count} Sitzung(en) offen. Sie werden beim Neustart beendet. Trotzdem fortfahren?",
  "update.preparing": "Update wird vorbereitet …",
  "update.downloading": "Update wird geladen: {percent} %",
  "update.installing": "Update wird installiert …",
  "update.done": "RemoteDeskRDP {version} wurde installiert und startet jetzt neu.",
  "err.update.failed": "Die Update-Prüfung ist fehlgeschlagen: {error}",
  "display.scale": "Skalierung (Gerät)",
  "display.scaleDesktop": "Skalierung (Desktop)",
  "display.scale.auto": "Vorgabe des Servers",
  "display.scaleNote": "Auf Retina-Displays wirkt der entfernte Desktop sonst winzig. „Desktop“ vergrößert Schrift und Bedienelemente in Windows, „Gerät“ teilt dem Server die Pixeldichte mit.",
  "locale.eyebrow": "Region",
  "locale.title": "Tastatur und Zeitzone",
  "locale.keyboard": "Tastaturlayout",
  "locale.timezone": "Zeitzone",
  "locale.automatic": "Automatisch",
  "locale.note": "Das Layout als Kennung wie 0x00000407 (Deutsch) oder als Name. Die Zeitzone braucht den genauen Windows-Namen, etwa „W. Europe Standard Time“; ein unbekannter Name verhindert die Verbindung.",
  "session.microphone": "Mikrofon umleiten",
  "state.monitorsFailed": "Monitore konnten nicht ermittelt werden: {error}",
  "session.entraId": "Anmeldung mit Microsoft Entra ID",
  "session.entraIdNote": "Benutzername als name@firma.de; Domäne und Kennwort werden nicht verwendet. Die Anmeldung im Browserfenster muss innerhalb von fünf Minuten abgeschlossen sein.",
  "field.entraIdUser": "name@firma.de",
  "field.entraIdPasswordNote": "Bei Entra ID wird kein Kennwort übertragen – die Anmeldung erfolgt im Microsoft-Fenster.",
  "display.multimon": "Mehrere Monitore verwenden",
  "display.monitors": "Monitore",
  "display.monitorsAll": "Alle Monitore",
  "display.detectMonitors": "Monitore ermitteln",
  "display.multimonNote": "Die Sitzung erstreckt sich über die gewählten Monitore, je Monitor ein randloses Vollbildfenster. Leer lassen für alle Monitore, sonst Kennungen kommagetrennt angeben (z. B. 1,3). Fenstergröße, Anzeigemodus und Skalierung entfallen dabei.",
  "help.signin.h": "Anmeldung an Windows: Kennwort statt PIN",
  "help.signin.body": "<p>Windows lässt die PIN von Windows Hello nur am Rechner selbst zu, nicht über Remotedesktop. Ins Feld Passwort gehört deshalb immer das <b>Kennwort</b> des Kontos.</p><ul><li><b>Microsoft-Konto:</b> Als Benutzername die E-Mail-Adresse angeben, notfalls in der Form <code>MicrosoftAccount\\name@outlook.com</code>, als Passwort das Kennwort des Microsoft-Kontos.</li><li><b>Konto ohne Kennwort-Anmeldung:</b> In Windows unter Einstellungen ▸ Konten ▸ Anmeldeoptionen „Für mehr Sicherheit nur Windows Hello-Anmeldung für Microsoft-Konten auf diesem Gerät zulassen“ ausschalten und sich einmal am Rechner selbst mit dem Kennwort statt der PIN anmelden. Danach nimmt Windows das Kennwort auch über Remotedesktop an.</li><li><b>Entra-ID-Konten</b> (Firma oder Schule) können stattdessen „Anmeldung mit Microsoft Entra ID“ nutzen; dort sind auch Passkeys und MFA möglich.</li></ul>",
  "help.entra.h": "Anmeldung mit Microsoft Entra ID",
  "help.entra.body": "<p>Meldet sich mit einem Entra-ID-Konto (ehemals Azure AD) an, etwa an Entra-verknüpften Windows-Rechnern oder Azure Virtual Desktop. RemoteDeskRDP öffnet die Microsoft-Anmeldeseite in einem eigenen Fenster; dort gelten MFA, Passkeys und Richtlinien für bedingten Zugriff. Nach der Anmeldung schließt sich das Fenster und die Sitzung startet.</p><ul><li>Benutzername als <b>name@firma.de</b> angeben (Pflichtfeld); Domäne und Kennwort werden ignoriert – das Kennwort wird nicht an den Client übergeben.</li><li>Für die Anmeldung bleiben fünf Minuten Zeit; danach bricht der Verbindungsaufbau ab.</li><li>Auf dem Zielrechner muss <i>Remotedesktopverbindungen mit Webkontoanmeldung</i> erlaubt sein.</li><li>Wer das Anmeldefenster schließt, bricht die Verbindung ab.</li><li>Nicht mit dem Backend MacFreeRDP verfügbar.</li></ul>",
  "help.multimon.h": "Mehrere Monitore",
  "help.multimon.body": "<p>Verteilt die Sitzung auf mehrere Monitore; Windows sieht dann jeden Monitor einzeln. <b>Monitore ermitteln</b> zeigt die verfügbaren Kennungen an, ein Klick wählt sie aus oder ab. Ohne Auswahl werden alle Monitore verwendet; ohne diesen Schalter wird die Liste nicht übergeben.</p><p>Fenstergröße, Anzeigemodus und „Bild skalieren“ entfallen im Mehrmonitorbetrieb; die Auflösung richtet sich nach den Monitoren.</p><p>Die Kennungen stammen von macOS und sind nicht fortlaufend ab 0 nummeriert. Ändert sich die Monitoranordnung, die Auswahl neu ermitteln. Nicht mit dem Backend MacFreeRDP verfügbar.</p>",
  "err.monitorsInvalid": "Monitore bitte als kommagetrennte Kennungen angeben, z. B. 1,3.",
  "err.multimonScale": "„Bild skalieren“ ist im Mehrmonitorbetrieb nicht möglich.",
  "err.entraIdUsername": "Für Entra ID bitte den Benutzernamen als name@firma.de angeben.",
  "err.multimonBackend": "Das Backend MacFreeRDP unterstützt keine mehreren Monitore.",
  "err.entraIdBackend": "Das Backend MacFreeRDP unterstützt keine Anmeldung mit Entra ID.",
  "err.entraIdChannel": "Der Kanal für die Entra-ID-Anmeldung konnte nicht eingerichtet werden: {0}",
  "err.monitorList": "Das RDP-Backend hat keine Monitore gemeldet.",
  "session.admin": "Administrator-/Konsolensitzung",
  "help.microphone.h": "Mikrofon",
  "help.microphone.body": "<p>Leitet das Mac-Mikrofon in die Sitzung um, etwa für Telefonie oder Diktat. Beim ersten Mal fragt macOS nach der Erlaubnis; sie lässt sich unter Systemeinstellungen → Datenschutz &amp; Sicherheit → Mikrofon wieder entziehen.</p>",
  "help.admin.h": "Administrator-/Konsolensitzung",
  "help.admin.body": "<p>Verbindet zur Konsolensitzung des Servers statt eine neue Sitzung zu öffnen. Auf Terminalservern belegt sie keine RDS-Lizenz und dient der Verwaltung.</p>",
  "help.scaling.h": "Skalierung",
  "help.scaling.body": "<p>„Desktop“ (100–500 %) entspricht der Windows-Einstellung „Skalierung und Anordnung“. „Gerät“ (100, 140, 180 %) meldet die Pixeldichte. Ältere Server ignorieren beides.</p>",
  "help.keyboard.h": "Tastatur und Zeitzone",
  "help.keyboard.body": "<p>Ohne Angabe übernimmt FreeRDP Layout und Zeitzone des Macs. Ein eigenes Layout hilft, wenn Sonderzeichen falsch ankommen. Das Layout wird als Windows-Kennung (KLID, z. B. <code>0x407</code> für Deutsch) oder als Name angegeben, die Zeitzone als Windows-Zeitzonenname wie <code>W. Europe Standard Time</code>. Die Listen gibt <code>sdl-freerdp /list:kbd</code> bzw. <code>/list:timezones</code> aus.</p>",
  "err.listValueInvalid": "Das Tastaturlayout darf keine Kommas oder Anführungszeichen enthalten.",
  "err.scaleInvalid": "Die Geräteskalierung muss 100, 140 oder 180 % betragen.",
  "err.scaleDesktopInvalid": "Die Desktop-Skalierung muss zwischen 100 und 500 % liegen.",
  "err.timezoneInvalid": "Die Zeitzone ist ungültig.",
  // ─── Einstellungen und Menüleiste ───────────────────────────────
  "side.settings": "⚙ Einstellungen",
  "settings.eyebrow": "Allgemein",
  "settings.title": "Einstellungen",
  "settings.menuBar": "In der Menüleiste weiterlaufen",
  "settings.menuBarHint": "Das Schließen des Fensters beendet die App dann nicht; sie bleibt als Symbol in der Menüleiste aktiv, laufende Sitzungen bleiben offen. Über das Symbol lassen sich gespeicherte Verbindungen direkt starten. Das Dock-Symbol erscheint nur, solange ein Fenster offen ist. Beenden über das Symbol oder ⌘Q.",
  "settings.launchAtLogin": "Bei der Anmeldung starten",
  "settings.deskletAtStartup": "VM-Ping-Desklet beim Programmstart öffnen",
  "settings.deskletAtStartupHint": "Öffnet das Desklet bei jedem Start von RemoteDeskRDP, auch beim automatischen Start nach der Anmeldung. Mit gespeicherter IP-Adresse beginnt die Überwachung sofort. Ohne diese Option öffnest du das Desklet über die Seitenleiste.",
  "settings.launchAtLoginHint": "Startet RemoteDeskRDP nach der Anmeldung am Mac – mit Menüleisten-Betrieb ohne Fenster, nur als Symbol. macOS meldet dazu einmal ein neues Hintergrundobjekt; abschalten lässt es sich hier oder unter Systemeinstellungen ▸ Allgemein ▸ Anmeldeobjekte.",
  "tray.open": "RemoteDeskRDP öffnen",
  "tray.quit": "RemoteDeskRDP beenden",
  "tray.empty": "Keine gespeicherten Verbindungen",
  "err.settingsWrite": "Die Einstellungen konnten nicht gespeichert werden: {0}",
  "err.loginItemNoBundle": "Der Start bei der Anmeldung ist nur mit der installierten App möglich.",
  "err.loginItemWrite": "Der Start bei der Anmeldung konnte nicht eingerichtet werden: {0}",
  "err.loginItemUnsupported": "Der Start bei der Anmeldung wird auf diesem System nicht unterstützt.",
  "help.menubar.h": "Menüleiste und Start bei der Anmeldung",
  "help.menubar.body": "<p>Unter <b>⚙ Einstellungen</b> unten links lassen sich zwei Optionen einschalten; beide sind anfangs aus.</p><ul><li><b>In der Menüleiste weiterlaufen:</b> Das Schließen des Fensters beendet die App nicht mehr, sie bleibt als Symbol in der Menüleiste. Das Symbolmenü listet alle gespeicherten Verbindungen zum direkten Start, dazu „RemoteDeskRDP öffnen“ für die Verwaltung. Ohne offenes Fenster verschwindet das Dock-Symbol. Beendet wird die App über „RemoteDeskRDP beenden“ im Symbolmenü oder mit ⌘Q.</li><li><b>Bei der Anmeldung starten:</b> RemoteDeskRDP startet nach der Anmeldung am Mac. Mit Menüleisten-Betrieb startet die App ohne Fenster. macOS führt den Eintrag unter Systemeinstellungen ▸ Allgemein ▸ Anmeldeobjekte als Hintergrundobjekt von RemoteDeskRDP.</li></ul><p>Ein echter Systemdienst ohne Anmeldung ist nicht möglich: Remotesitzungen brauchen Fenster und damit einen angemeldeten Benutzer.</p>",
};
