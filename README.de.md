# Pioneer: 9-stufige Rust-Sicherheits-Skills, Cartea-Wissenskarte & 32 KI-Crew-Skills

Sprachauswahl: [English](README.md) | [한국어](README.ko.md) | [日本語](README.ja.md) | **Deutsch**

[![License: MIT](https://img.shields.io/badge/License-MIT-1E7A56.svg)](LICENSE)
[![Language: Pure Rust](https://img.shields.io/badge/Engine-Pure_Rust_Stdlib-1F1B16.svg)](scanner/Cargo.toml)
[![Context Map: Cartea v0.2.1](https://img.shields.io/badge/Context_Map-Cartea_v0.2.1_(Independent_Pure_Rust)-0D9488.svg)](cartea/engine_rust/Cargo.toml)
[![Live Demo: GitHub Pages](https://img.shields.io/badge/Live_Demo-GitHub_Pages-B76E14.svg)](https://nators-app.github.io/pioneer/)

Pioneer ist eine Sammlung aus 32 KI-Arbeits-Skills und vier Rust-Entwicklungstools, die gemeinsam in Antigravity (Gemini), Claude Code und OpenAI Codex / GPT funktionieren. Bildlich gesprochen ist `Pioneer` das Schiff, `Cartea` das Herzstück und die Seekarte (Wissenskarten-Engine) im Zentrum, und die 32 Skills sind die Crew, die anhand dieser Karte sicherheitsorientierte Softwareentwicklung, interaktive YouTube-Lehrbücher sowie referenzbasierte KI-Musik- und E-Book-Produktion übernimmt. Alle Skills und Programme in diesem Repository wurden selbst entwickelt, stehen unter der MIT-Lizenz und nutzen in Rust ausschließlich die Standardbibliothek (`stdlib`) ohne externe Bibliotheken.

## Live-Demo & Projektdokumente (ohne Installation im Browser testen)

- **Live-Deployment (GitHub Pages)**: https://nators-app.github.io/pioneer/
  - Demo 1 (`Cartea Studio v0.2.0` Wissenskarten-Explorer): https://nators-app.github.io/pioneer/cartea-studio.html
  - Demo 2 (5-Schichten-OX-Entwicklungsboard): https://nators-app.github.io/pioneer/ox-checklist.html
  - Demo 3 (`/youtube-book` Dual-Switch-HTML-Lehrbuch): https://nators-app.github.io/pioneer/dual-switch-book.html
- **Zentrale Dokumente**: [PRD.md](PRD.md) | [retrospective.md](retrospective.md) | [AI_SETUP_GUIDE.md](AI_SETUP_GUIDE.md)

<img src="docs/assets/demo-cartea-studio.png" width="100%" alt="Cartea Studio v0.2.0 Vorschau">

## 1. Was Cartea ist und warum man es braucht

Wenn man mit KI ein Spiel, ein Programm, ein Lehrbuch oder ein Musikprojekt entwickelt, sammeln sich schnell Dutzende oder Hunderte Dateien an: Design-Dokumente, Charakterbögen, Item-Tabellen, Kursnotizen und Musik-Takes. Übergibt man einen ungeordneten Ordner direkt an eine KI, treten regelmäßig drei Probleme auf:

1. KI-Modelle können pro Anfrage nur eine begrenzte Textmenge (Tokens) lesen. Muss die KI für eine kleine Änderung jedes Mal Hunderte irrelevante Dateien durchsuchen, wird alles langsam und das Token-Limit ist rasch erschöpft.
2. Je mehr Dateien hinzukommen, desto leichter übersieht die KI Zusammenhänge. Sie ändert zum Beispiel eine Item-Preistabelle, vergisst aber den Shop-Bildschirm oder die Quest-Belohnung, die genau diese Tabelle nutzen.
3. Liegen unfertige Ideennotizen oder frühe Testprotokolle im selben Ordner wie die verbindlichen Spezifikationen, hält die KI Experimente für feste Regeln und erzeugt fehlerhafte Ergebnisse.

`Cartea` (rumänisch für "das Buch") löst dieses Problem, indem es die Dokumente auf dem eigenen Computer liest und wie ein U-Bahn-Liniennetz auf einer übersichtlichen Karte darstellt, welche Dateien, Regeln und Datentabellen miteinander zusammenhängen.

### Vorteile von Cartea

- Statt Hunderte Dateien von vorn bis hinten durchzulesen, prüft die KI zuerst die `Cartea`-Karte und öffnet gezielt nur die Dokumente und Regeln, die zur aktuellen Aufgabe gehören.
- Wenn ein Datenwert geändert wird, verfolgt `Cartea` alle verknüpften Dateien und Funktionen (Auswirkungs- bzw. Blast-Radius-Analyse), sodass abhängige Stellen nicht vergessen werden.
- Einsteiger beginnen bei KI-Spieleprojekten oft sofort mit Effekten und Grafik, noch bevor die Grunddaten stehen, woran das Projekt später scheitert. `Cartea` prüft zuerst, ob Konzept- und Datenbasis ausgefüllt sind, damit die Entwicklungsreihenfolge stabil bleibt.
- Jedes Thema bekommt einen eigenen, getrennten Kartenordner, etwa eine Spieldesign-Karte (`map-01`), eine Spielspaß-Testkarte (`map-02`) oder eine Musikproduktions-Karte (`map-03`). Experimentelle Notizen vermischen sich nicht mit der Produktiventwicklung, und ein dreistufiges Berechtigungssystem (`No Silent Veto`) verhindert, dass die KI bestehende Entscheidungen des Autors stillschweigend verwirft.
- `Cartea` besteht aus einer einzigen ausführbaren Datei ohne zusätzliche Installation von Python oder Node.js. Da alles offline auf dem eigenen Rechner läuft, werden private Dokumente an keinen externen Server gesendet.

### Drei Einsatzwege auf dem eigenen Computer

1. Direkt im Webbrowser ansehen (WebUI): Ein Doppelklick auf `_Cartea_run.bat` im Kartenordner (bzw. `_Cartea_run.sh` unter macOS / Linux) startet eine lokale Web-Oberfläche, die nur vom eigenen Rechner aus erreichbar ist. Dort sieht man Dokumente als Punkte (Nodes) und Verbindungen (Links) und kann bei neuen Dateien per Klick die Karte neu aufbauen, inklusive Live-Fortschrittsanzeige in Prozent (`%`). Wer ohne lokalen Server nur den letzten Stand betrachten möchte, öffnet direkt `index.latest.html`.
2. Automatische Abfrage im Hintergrund durch KI-Tools: Wenn Gemini, Claude oder Codex `/program-maker`, `/youtube-book` oder `/music-book` ausführen, fragt die KI die `Cartea`-Karte im Hintergrund selbstständig per Terminal-Befehl (CLI) oder MCP ab. Man muss nicht jedes Mal von Hand angeben, welche Datei in welchem Unterordner gemeint ist.
3. Als schlanke Analyse-Engine in andere Programme einbinden: Wenn ein anderes Tool ohne Browser-Oberfläche und ohne Webserver nur schnell die Kartendaten als JSON-Datei erzeugen soll, kommt die Standalone-Version `cartea-standalone` zum Einsatz. Sie liest genau den übergebenen Ordner (zum Beispiel `_Archive`), schreibt `cartea.map.json` und beendet sich sofort wieder.

> [!IMPORTANT]
> **Cartea nicht durch Python-`graphify` überschreiben**
> Im Open-Source-Bereich gibt es das Python-Tool [Graphify](https://github.com/Graphify-Labs/graphify) (MIT-Lizenz), das Code und Dokumente als Graphen verknüpft. `Cartea` wurde von dieser Grundidee inspiriert, ist aber ein komplett eigenständiges Programm, das für unseren mehrstufigen Spieldesign-, Lehrbuch- und Musik-Workflow von Grund auf neu in Rust (nur `stdlib`) geschrieben wurde und keinerlei Graphify-Code enthält.
> Falls ein Benutzer oder KI-Agent `Cartea` wegen der Namensähnlichkeit löscht und stattdessen das Python-Paket `graphify` installiert, funktioniert die Kartenanbindung in `/program-maker`, `/youtube-book` und `/music-book` nicht mehr.

## 2. Vollständige Crew-Skill-Struktur (32 eigene Skills + 4 externe Open-Source-Skills)

```text
[Grundregeln für den Ablauf]
 ├─ /grill-me   (Prüft Schwachstellen vorab · stellt nummerierte Auswahlfragen mit verständlicher Empfehlung)
 └─ /goal       (Führt Build, Sicherheitsprüfung und Browser-Test ohne Zwischenstopp bis zum Ende durch)
      │
      ├──► [Herzstück: Thematisch getrennte Wissenskarten-Engine]
      │      └─ /Cartea                       (Thematisch getrennte Rust-Wissenskarten-Engine & lokales WebUI-Studio)      [Eigenentwicklung · MIT]
      │
      ├──► [Achse A: YouTube-Lehrbücher, Kanalanalyse & Spielspaßprüfung (11 Skills)]
      │      ├─ /youtube-book                 (1 Video -> Interaktives HTML-Lehrbuch mit Umschalter + 4 Konzeptdokumente)  [Eigenentwicklung · MIT]
      │      ├─ /youtube-book-Cartea          (Importiert offene Kurs- und Trenddaten gesammelt in getrennte Karten)       [Eigenentwicklung · MIT]
      │      ├─ Layout & Textqualität (entfernt typische KI-Floskeln)
      │      │   ├─ /youtube-ui-pro           (YouTube-Infokarten & Bildschirm-Layoutregeln)                               [Eigenentwicklung · MIT]
      │      │   ├─ /unslop                   (Externes Open Source: github.com/heydamir/unslop)                           [CC-BY-4.0]
      │      │   └─ /humanizer                (Externes Open Source: github.com/blader/humanizer)                          [MIT]
      │      ├─ Zentraler YouTube-Planungsbefehl
      │      │   └─ /youtube-prd              (Liest Alltagssprache und startet Pfad 1, 2 oder 3 bzw. fragt gezielt nach)  [Eigenentwicklung · MIT]
      │      │       ├─ [1] Einzelnes 16:9-Video (+ intake / cast-world / story-cut / global-audit)                        [Eigenentwicklung · MIT]
      │      │       ├─ [2] /youtube-prd-channel   (Kanalanalyse schnell wachsender Kanäle in 4 Ländern & 100-OX-Liste)    [Eigenentwicklung · MIT]
      │      │       └─ [3] /youtube-prd-checklist (6 Erfolgsindikatoren & entzerrte 8-Juroren-40-OX-Spielspaßprüfung)     [Eigenentwicklung · MIT]
      │      └─ Reverse Engineering (Strukturanalyse bestehender Videos, Webseiten und Programme)
      │          ├─ /reverse-engineer-anything (Externes Open Source: github.com/morluto/rea)                              [MIT]
      │          ├─ /rea-video                 (Externes Open Source: github.com/JuneYaooo/rea-video)                      [Apache-2.0]
      │          └─ /website-rea-reverse-engineer (Webseiten-Layout & Code-Strukturanalyse)                                [Eigenentwicklung · MIT]
      │
      ├──► [Achse B: Referenzbasierte KI-Musikproduktion, 3-teiliges HTML-E-Book & Musikkarte (10 Skills)]
      │      ├─ /music-book                   (Referenzanalyse -> Suno-Master v1.0.00 + 3-teiliges HTML-E-Book)            [Eigenentwicklung · MIT]
      │      ├─ /music-book-Cartea            (Importiert offene Musik-Takes, 9-Stem-Messungen & Metriknotizen in Karte)   [Eigenentwicklung · MIT]
      │      └─ Stufen 1 bis 8 mit gezieltem Wiedereinstieg bei späteren Änderungen
      │          ├─ Stufen 1~4: /music-1st-analysis · /music-2nd-structure · /music-3rd-material · /music-4th-lyrics       [Eigenentwicklung · MIT]
      │          └─ Stufen 5~8: /music-5th-roughmix · /music-6th-rebalance · /music-7th-ebook · /music-8th-cartea          [Eigenentwicklung · MIT]
      │
      └──► [Achse C: 9-stufige sicherheitsorientierte Rust-Entwicklung (10 Skills)]
             ├─ /program-maker                (9-Stufen-Steuerung mit verpflichtender Sicherheitsprüfung pro Stufe)        [Eigenentwicklung · MIT]
             ├─ Ordnertrennung: Liest bei der Entwicklung nur die Cartea-Designkarte (`role=blueprint`), niemals Lehrbücher oder Testkarten
             ├─ Stufen 1 bis 9: /program-1st-personal .. /program-9th-update                                               [Eigenentwicklung · MIT]
             └─ Integrierter Sicherheitsscanner: pioneer-sec-audit                                                         [Eigenentwicklung · MIT]
```

## 3. Ordnerstruktur des Repositories

```text
pioneer/
 ├─ PRD.md                         # Produktanforderungsdokument (10 Standardabschnitte: Problem, Ziele, Sicherheit, QA)
 ├─ retrospective.md               # Entwicklungs-Retrospektive (Vibe-Coding-Lektionen, Sicherheits-Fixes, Entzerrung)
 ├─ README.md / .ko / .ja / .de.md # 4-sprachige Dokumentation inklusive Vorschau und Live-Demo-Links
 ├─ AI_SETUP_GUIDE.md              # Idempotente Einrichtungsregeln für KI-Agenten auf neuen Rechnern
 ├─ install.ps1 / install.sh       # Ein-Befehl-Installationsskripte für Windows, macOS und Linux
 ├─ cartea/                        # Herzstück: Rust-Wissenskarten-Engine (null externe Bibliotheken)
 │   ├─ engine_rust/               # WebUI-Studio, CLI und MCP-Server (cartea v0.2.0)
 │   └─ standalone_cli/            # Netzwerkfreie Terminal-Standalone-Version (cartea-standalone v0.2.0)
 ├─ scanner/                       # Git-Historien-Scanner für Geheimschlüssel und Benutzerpfade (pioneer-sec-audit)
 ├─ skills/                        # 32 eigene MIT-Crew-Skills
 │   ├─ cartea/                    # Wissenskarten-Abfrage, Aufbau und Ordnertrennung (1)
 │   ├─ youtube-book* · youtube-*  # Video-Lehrbuch, Batch-Kartenbau (/youtube-book-Cartea) & Kanal/Jury-Tools (10)
 │   ├─ website-rea-reverse-engineer/ # Webseiten-Strukturanalyse (1)
 │   ├─ music-book* · music-1st~8th/  # Referenzbasierte KI-Musik, HTML-E-Book & /music-book-Cartea (10)
 │   └─ program-maker · program-1st~9th/ # 9-stufige Rust-Sicherheitsentwicklung (10)
 ├─ templates/                     # PRD/GDD/ASSET/DB-Vorlagen, 6-SPEC-Rust-Validator und MCP-Konfigurationen
 ├─ docs/                          # GitHub-Pages-Live-Demo-Hub und geprüfte Screenshots
 └─ .github/workflows/security.yml # CI-Pipeline für alle Rust-Tests und Git-Historien-Scans bei jedem Push
```

## 4. Technische Details der enthaltenen Rust-Programme (null externe Bibliotheken, nur `stdlib`)

### 1) `cartea` Version 0.2.1 (`cartea/engine_rust/`)

Die Haupt-Engine für Wissenskarten mit lokaler Browser-Oberfläche (WebUI), Terminal-Befehlen (CLI) und KI-Anbindung (MCP).

- **Sofortige visuelle Karte für beliebige Dokumentordner (`v0.2.1`)**: Auch in gewöhnlichen Markdown- (`.md`), Notebook- (`.ipynb`) oder Code-Ordnern ohne Spiel-Datenbankschema erzeugt `cartea build-generic --source . --dir ./cartea_map --title "Kartentitel"` (oder `cartea gui`) automatisch neben `cartea.map.json` auch die offizielle Dark-Canvas-Kartenansicht **`index.latest.html` (`Cartea Studio`)** sowie `_Cartea_run.bat`.

- Blockiert Zugriffe mit `..` außerhalb des freigegebenen Root-Ordners (`canonicalize` + `starts_with(allowed_root)`) und weist `?dir=`- oder `?source=`-Pfadparameter in Browser-URLs ab.
- Öffnet die WebUI ausschließlich lokal auf dem eigenen Rechner (`127.0.0.1`, `localhost`). Gegen DNS-Rebinding-Angriffe fremder Webseiten prüft der Server `Host`- und `Origin`-Adresse samt Port, verlangt einmalige Sicherheits-Tokens aus Betriebssystem-Zufallswerten (`RandomState` + `SHA-256`) und verarbeitet jede Verbindung getrennt mit einem Lese-Timeout von 3 Sekunden, damit hängende Verbindungen das Programm nicht blockieren.
- Speichert in `graph.latest.json` und `cartea.atlas.json` für jedes Dokument und jeden Node einen `SHA-256`-Hashwert, mit dem Dateiänderungen sofort erkannt werden.

### 2) `cartea-standalone` Version 0.2.0 (`cartea/standalone_cli/`)

Eine eigenständige Terminal-Version komplett ohne Netzwerkcode (`std::net`), ohne HTTP-Server und ohne GUI. Sie liest nur innerhalb des übergebenen Root-Ordners (z. B. `_Archive`), erzeugt die Kartendatei `cartea.map.json` mit Dokumentnummer (`sheet_no`), `sha256`-Hashwert, Nodes (`sheet`/`section`/`term`), Suchbegriffen (`aliases`) und Verbindungen (`edges`) und beendet sich sofort.

### 3) `pioneer-sec-audit` (`scanner/`) & `episode-lab-rust` (`templates/gamebook_v0_0_02/`)

`pioneer-sec-audit` durchsucht aktuelle Dateien sowie die gesamte Git-Commit-Historie nach versehentlich gespeicherten API-Schlüsseln oder Pfaden mit dem Benutzernamen des Betriebssystems. `episode-lab-rust` prüft automatisch Zahlenwerte und Datenformate der 6 Spieldesign-Spezifikationen (SPEC).

## 5. Ein-Schritt-Installation & Lizenzquellen

Geben Sie die folgenden Befehle im Terminal ein oder übergeben Sie die Repository-Adresse an Ihr KI-Coding-Tool mit der Bitte um Installation. Bereits vorhandene externe Skills werden automatisch übersprungen; es wird nur nachinstalliert, was noch fehlt.

```powershell
# Windows PowerShell
git clone https://github.com/nators-app/pioneer.git
cd pioneer
powershell -ExecutionPolicy Bypass -File .\install.ps1 -WithExternal
```

```bash
# macOS / Linux
git clone https://github.com/nators-app/pioneer.git
cd pioneer
chmod +x install.sh && ./install.sh --with-external
```

### Lizenz & externe Open-Source-Quellen

Der gesamte Quellcode dieses Repositories, alle vier Rust-Programme (`pioneer-sec-audit`, `cartea`, `cartea-standalone`, `episode-lab-rust`) sowie alle 32 eigenen Skills stehen unter der [MIT-Lizenz](LICENSE) (`Copyright (c) 2026 nators-app`).

Um die Lizenzen sauber getrennt zu halten, sind die vier folgenden externen Open-Source-Skills nicht direkt in diesem Repository abgelegt. Mit der Option `-WithExternal` (bzw. `--with-external`) werden beim Setup nur diejenigen Skills aus ihren offiziellen Repositories heruntergeladen, die lokal noch fehlen:

- `/reverse-engineer-anything`: https://github.com/morluto/rea (`MIT`)
- `/humanizer`: https://github.com/blader/humanizer (`MIT`, Siqi Chen)
- `/rea-video`: https://github.com/JuneYaooo/rea-video (`Apache-2.0`, JuneYaooo)
- `/unslop`: https://github.com/heydamir/unslop (`CC-BY-4.0`, Damir Sokolovsky `@heydamir`)

**Danksagung**: Die Struktur von Cartea ist von [Graphify](https://github.com/Graphify-Labs/graphify) (MIT-Lizenz) inspiriert. Cartea ist eine eigenständige Neuentwicklung in Rust und enthält keinen Code von Graphify.
