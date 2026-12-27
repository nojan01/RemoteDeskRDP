# TODO

## RDP-Optionen, die das Profil noch nicht hat

- [x] **Mikrofon** (`/microphone`): Es gibt bisher nur Tonausgabe.
- [x] **Mehrere Monitore** (`/multimon`, `/monitors`).
- [x] **HiDPI-Skalierung** (`/scale`, `/scale-desktop`): wichtig auf Retina-Displays.
- [x] **Admin-/Konsolensitzung** (`/admin`).
- [x] **Tastaturlayout** (`/kbd`) und **Zeitzone**.
- [ ] **RemoteApp** (`/app`): einzelne Programme statt des ganzen Desktops.
  Zurückgestellt: Der SDL-Client kann keine RAIL-Fensteraufträge darstellen,
  das Programm erscheint nicht (eingefrorenes Anmeldebild bzw. Schwarzbild).
- [ ] **Hyper-V-Konsole** (`/pcb`) und **Load-Balancing-Info** für RDS-Farmen.
- [x] **Entra-ID-Anmeldung** (`/sec:aad`).

## Wayland-Linux

- [ ] **GNOME 42+:** gnome-remote-desktop ist ein eingebauter RDP-Server. Er
  teilt entweder die laufende Sitzung oder bietet ab GNOME 46 „Remote Login“
  mit eigener Sitzung über GDM. Für Remote Login muss der Client die
  Server-Umleitung beherrschen, das kann FreeRDP 3. Gegen einen echten
  GNOME-Wayland-Server testen.
- [ ] **[KRdp](https://github.com/KDE/krdp)** mit KDE Plasma unter Wayland über den vorhandenen FreeRDP-Client testen.
- [ ] **[WayVNC](https://github.com/any1/wayvnc)** mit Sway und weiteren kompatiblen wlroots-Desktops testen.
- [ ] **[TigerVNC – w0vncserver](https://tigervnc.org/doc/w0vncserver.html)** für die Freigabe einer laufenden Sitzung über das RemoteDesktop-Portal oder wlroots prüfen.
- [ ] **[RustDesk](https://github.com/rustdesk/rustdesk)** als Rückfalllösung auf weiteren Wayland-Desktops testen. Die Auflösungsanpassung über SSH wurde bereits auf Pop!_OS erprobt.
- [ ] **[xRDP](https://github.com/neutrinolabs/xrdp)** mit separater Xorg-Sitzung als Alternative prüfen, wenn der lokale Wayland-Desktop nicht benötigt wird.

### Gemeinsame Prüfpunkte

- [ ] Je Server dokumentieren, ob Desktopfreigabe, Anmeldung nach einem Neustart und Entsperren ohne Bestätigung vor Ort funktionieren.
- [ ] Beim Vergrößern und Verkleinern die tatsächliche Arbeitsfläche, sichtbare Bildränder und Mausposition prüfen. Festhalten, ob die Auflösung stufenlos, in festen Stufen oder nur über SSH angepasst werden kann.
- [ ] Audio, Zwischenablage, Dateiübertragung, Ordnerfreigabe über RDP oder SSHFS und mehrere Monitore testen.
- [ ] Lizenz und Bedingungen für eine mögliche Mitlieferung je Server prüfen.
- [ ] Anhand der Testergebnisse passende freie Server für die erkannte Desktopumgebung vorschlagen und eine manuelle Auswahl anbieten.
