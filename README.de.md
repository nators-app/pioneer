# Pioneer: 9-stufige Rust-Sicherheits-Skills & Cartea-Wissenskarten-Tools

Sprachauswahl: [English](README.md) | [한국어](README.ko.md) | [日本語](README.ja.md) | **Deutsch**

[![License: MIT](https://img.shields.io/badge/License-MIT-1E7A56.svg)](LICENSE)
[![Language: Pure Rust](https://img.shields.io/badge/Engine-Pure_Rust_Stdlib-1F1B16.svg)](scanner/Cargo.toml)
[![Context Map: Cartea v0.2.0](https://img.shields.io/badge/Context_Map-Cartea_v0.2.0_(Independent_Pure_Rust)-0D9488.svg)](cartea/engine_rust/Cargo.toml)

Pioneer ist eine Sammlung aus 31 KI-Arbeits-Skills und vier Rust-Entwicklungstools, die gemeinsam in Antigravity (Gemini), Claude Code und OpenAI Codex / GPT funktionieren. Bildlich gesprochen ist `Pioneer` das Schiff, `Cartea` das Herzstück und die Seekarte (Wissenskarten-Engine) im Zentrum, und die 31 Skills sind die Crew, die anhand dieser Karte Planung, Sicherheitsprüfungen, Programmierung, Musikproduktion und Lehrbuchbau übernimmt. Alle Skills und Programme in diesem Repository wurden selbst entwickelt, stehen unter der MIT-Lizenz und nutzen in Rust ausschließlich die Standardbibliothek (`stdlib`) ohne externe Bibliotheken.

## 1. Was Cartea ist und warum man es braucht

Wenn man mit KI ein Spiel oder ein größeres Programm entwickelt, sammeln sich schnell Dutzende oder Hunderte Dateien an: Design-Dokumente, Charakterbögen, Item-Tabellen, Kursnotizen und lose Ideen. Übergibt man einen ungeordneten Ordner direkt an eine KI, treten regelmäßig drei Probleme auf:

1. KI-Modelle können pro Anfrage nur eine begrenzte Textmenge (Tokens) lesen. Muss die KI für einen kleinen Inventar-Fix jedes Mal Hunderte irrelevante Dateien durchsuchen, wird alles langsam und das Token-Limit ist rasch erschöpft.
2. Je mehr Dateien hinzukommen, desto leichter übersieht die KI Zusammenhänge. Sie ändert zum Beispiel eine Item-Preistabelle, vergisst aber den Shop-Bildschirm oder die Quest-Belohnung, die genau diese Tabelle nutzen.
3. Liegen unfertige Ideennotizen oder YouTube-Mitschriften im selben Ordner wie die verbindlichen Spieldesign-Dokumente, hält die KI Experimente für feste Regeln und schreibt falschen Code.

`Cartea` (rumänisch für "das Buch") löst dieses Problem, indem es die Dokumente auf dem eigenen Computer liest und wie ein U-Bahn-Liniennetz auf einer übersichtlichen Karte darstellt, welche Dateien, Regeln und Datentabellen miteinander zusammenhängen.

### Vorteile von Cartea

- Statt Hunderte Dateien von vorn bis hinten durchzulesen, prüft die KI zuerst die `Cartea`-Karte und öffnet gezielt nur die Dokumente und Regeln, die zur aktuellen Aufgabe gehören.
- Wenn ein Datenwert geändert wird, verfolgt `Cartea` alle verknüpften Dateien und Funktionen (Auswirkungs- bzw. Blast-Radius-Analyse), sodass abhängige Stellen nicht vergessen werden.
- Einsteiger beginnen bei KI-Spieleprojekten oft sofort mit Effekten und Grafik, noch bevor die Grunddaten stehen, woran das Projekt später scheitert. `Cartea` prüft zuerst, ob Konzept- und Datenbasis ausgefüllt sind, damit die Entwicklungsreihenfolge stabil bleibt.
- Jedes Thema bekommt einen eigenen, getrennten Kartenordner, etwa eine echte Spieldesign-Karte (`blueprint`), eine Testkarte für Spielspaß-Bewertungen (`judge_lab`) oder eine Lernnotiz-Karte. Experimentelle Notizen vermischen sich nicht mit der Produktiventwicklung, und ein dreistufiges Berechtigungssystem (`No Silent Veto`) verhindert, dass die KI bestehende Entscheidungen des Autors stillschweigend verwirft.
- `Cartea` besteht aus einer einzigen ausführbaren Datei ohne zusätzliche Installation von Python oder Node.js. Da alles offline auf dem eigenen Rechner läuft, werden private Konzeptdokumente an keinen externen Server gesendet.

### Drei Einsatzwege auf dem eigenen Computer

1. Direkt im Webbrowser ansehen (WebUI): Ein Doppelklick auf `_Cartea_run.bat` im Kartenordner (bzw. `_Cartea_run.sh` unter macOS / Linux) startet eine lokale Web-Oberfläche, die nur vom eigenen Rechner aus erreichbar ist. Dort sieht man Dokumente als Punkte (Nodes) und Verbindungen (Links) und kann bei neuen Dateien per Klick die Karte neu aufbauen, inklusive Live-Fortschrittsanzeige in Prozent (`%`). Wer ohne lokalen Server nur den letzten Stand betrachten möchte, öffnet direkt `index.latest.html`.
2. Automatische Abfrage im Hintergrund durch KI-Tools: Wenn Gemini, Claude oder Codex mit `/program-maker` ein Programm entwickeln oder mit `/youtube-book` ein Video-Lehrbuch aufbauen, fragt die KI die `Cartea`-Karte im Hintergrund selbstständig per Terminal-Befehl (CLI) oder MCP ab. Man muss nicht jedes Mal von Hand angeben, welche Datei in welchem Unterordner gemeint ist.
3. Als schlanke Analyse-Engine in andere Programme einbinden: Wenn ein anderes Tool ohne Browser-Oberfläche und ohne Webserver nur schnell die Kartendaten als JSON-Datei erzeugen soll, kommt die Standalone-Version `cartea-standalone` zum Einsatz. Sie liest genau den übergebenen Ordner (zum Beispiel `_Archive`), schreibt `cartea.map.json` und beendet sich sofort wieder.

> [!IMPORTANT]
> **Cartea nicht durch Python-`graphify` überschreiben**
> Im Open-Source-Bereich gibt es das Python-Tool [Graphify](https://github.com/Graphify-Labs/graphify) (MIT-Lizenz), das Code und Dokumente als Graphen verknüpft. `Cartea` wurde von dieser Grundidee inspiriert, ist aber ein komplett eigenständiges Programm, das für unseren mehrstufigen Spieldesign- und Lehrbuch-Workflow von Grund auf neu in Rust (nur `stdlib`) geschrieben wurde und keinerlei Graphify-Code enthält.
> Falls ein Benutzer oder KI-Agent `Cartea` wegen der Namensähnlichkeit löscht und stattdessen das Python-Paket `graphify` installiert, funktioniert die Kartenanbindung in `/program-maker` und `/youtube-book` nicht mehr.

## 2. Vollständige Skill-Struktur (31 eigene Skills + 4 externe Open-Source-Skills)

```text
[Grundregeln für den Ablauf]
 ├─ /grill-me   (Prüft Schwachstellen vorab · stellt nummerierte Auswahlfragen mit verständlicher Empfehlung)
 └─ /goal       (Führt Build, Sicherheitsprüfung und Browser-Test ohne Zwischenstopp bis zum Ende durch)
      │
      ├──► [Achse A: YouTube-Lehrbücher & thematisch getrennte Wissenskarten]
      │      ├─ /youtube-book                 (1 Video -> Interaktives HTML-Lehrbuch mit Umschalter + 4 Konzeptdokumente) [Eigenentwicklung · MIT]
      │      ├─ /youtube-book-Cartea          (Importiert offene Analysedateien gesammelt in getrennte Cartea-Karten)     [Eigenentwicklung · MIT]
      │      ├─ /Cartea                       (Thematisch getrennte Rust-Wissenskarten-Engine & lokales WebUI-Studio)     [Eigenentwicklung · MIT]
      │      ├─ Layout & Textqualität (entfernt typische KI-Floskeln)
      │      │   ├─ /youtube-ui-pro           (YouTube-Infokarten & Bildschirm-Layoutregeln)                              [Eigenentwicklung · MIT]
      │      │   ├─ /unslop                   (Externes Open Source: github.com/heydamir/unslop)                          [CC-BY-4.0]
      │      │   └─ /humanizer                (Externes Open Source: github.com/blader/humanizer)                         [MIT]
      │      ├─ Zentraler YouTube-Planungsbefehl
      │      │   └─ /youtube-prd              (Liest Alltagssprache und startet Pfad 1, 2 oder 3 bzw. fragt gezielt nach) [Eigenentwicklung · MIT]
      │      │       ├─ [1] Einzelnes 16:9-Video (+ intake / cast-world / story-cut / global-audit)                       [Eigenentwicklung · MIT]
      │      │       ├─ [2] /youtube-prd-channel   (Kanalanalyse schnell wachsender Kanäle in 4 Ländern & 100-OX-Liste)   [Eigenentwicklung · MIT]
      │      │       └─ [3] /youtube-prd-checklist (6 Erfolgsindikatoren & entzerrte 8-Juroren-40-OX-Spielspaßprüfung)    [Eigenentwicklung · MIT]
      │      └─ Reverse Engineering (Strukturanalyse bestehender Videos, Webseiten und Programme)
      │          ├─ /reverse-engineer-anything (Externes Open Source: github.com/morluto/rea)                             [MIT]
      │          ├─ /rea-video                 (Externes Open Source: github.com/JuneYaooo/rea-video)                     [Apache-2.0]
      │          └─ /website-rea-reverse-engineer (Webseiten-Layout & Code-Strukturanalyse)                               [Eigenentwicklung · MIT]
      │
      ├──► [Achse B: 9-stufige sicherheitsorientierte Rust-Entwicklung] /program-maker                                    [Eigenentwicklung · MIT]
      │      ├─ Ordnertrennung: Liest bei der Spieleentwicklung nur die Cartea-Designkarte (`role=blueprint`), niemals Lehrbücher oder Test-Jurykarten
      │      ├─ Stufen 1 bis 9: /program-1st-personal .. /program-9th-update                                              [Eigenentwicklung · MIT]
      │      └─ Integrierter Sicherheitsscanner: pioneer-sec-audit                                                        [Eigenentwicklung · MIT]
      │
      └──► [Achse C: Referenzbasierte KI-Musikproduktion & HTML-E-Book-Lexikon] /music-book                               [Eigenentwicklung · MIT]
             ├─ Direkter 8-Stufen-Ablauf mit gezieltem Wiedereinstieg: /music-1st-analysis .. /music-8th-cartea           [Eigenentwicklung · MIT]
             │   (1st-analysis -> 2nd-structure -> 3rd-material -> 4th-lyrics -> 5th-roughmix -> 6th-rebalance -> 7th-ebook -> 8th-cartea)
             └─ Cartea-Gedächtnis: Speichert Takt-, Silben-, Stem- und Rebalancing-Erkenntnisse in einer isolierten Musik-Blueprint-Karte
```

## 3. Technische Details der enthaltenen Rust-Programme (null externe Bibliotheken, nur `stdlib`)

### 1) `cartea` Version 0.2.0 (`cartea/engine_rust/`)

Die Haupt-Engine für Wissenskarten mit lokaler Browser-Oberfläche (WebUI), Terminal-Befehlen (CLI) und KI-Anbindung (MCP).

- Blockiert Zugriffe mit `..` außerhalb des freigegebenen Root-Ordners (`canonicalize` + `starts_with(allowed_root)`) und weist `?dir=`- oder `?source=`-Pfadparameter in Browser-URLs ab.
- Öffnet die WebUI ausschließlich lokal auf dem eigenen Rechner (`127.0.0.1`, `localhost`). Gegen DNS-Rebinding-Angriffe fremder Webseiten prüft der Server `Host`- und `Origin`-Adresse samt Port, verlangt einmalige Sicherheits-Tokens aus Betriebssystem-Zufallswerten (`RandomState` + `SHA-256`) und verarbeitet jede Verbindung getrennt mit einem Lese-Timeout von 3 Sekunden, damit hängende Verbindungen das Programm nicht blockieren.
- Speichert in `graph.latest.json` und `cartea.atlas.json` für jedes Dokument und jeden Node einen `SHA-256`-Hashwert, mit dem Dateiänderungen sofort erkannt werden.

### 2) `cartea-standalone` Version 0.2.0 (`cartea/standalone_cli/`)

Eine eigenständige Terminal-Version komplett ohne Netzwerkcode (`std::net`), ohne HTTP-Server und ohne GUI. Sie liest nur innerhalb des übergebenen Root-Ordners (z. B. `_Archive`), erzeugt die Kartendatei `cartea.map.json` mit Dokumentnummer (`sheet_no`), `sha256`-Hashwert, Nodes (`sheet`/`section`/`term`), Suchbegriffen (`aliases`) und Verbindungen (`edges`) und beendet sich sofort.

### 3) `pioneer-sec-audit` (`scanner/`) & `episode-lab-rust` (`templates/gamebook_v0_0_02/`)

`pioneer-sec-audit` durchsucht aktuelle Dateien sowie die gesamte Git-Commit-Historie nach versehentlich gespeicherten API-Schlüsseln oder Pfaden mit dem Benutzernamen des Betriebssystems. `episode-lab-rust` prüft automatisch Zahlenwerte und Datenformate der 6 Spieldesign-Spezifikationen (SPEC).

## 4. Ein-Schritt-Installation auf einem neuen Computer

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

## 5. Lizenz & externe Open-Source-Quellen

Der gesamte Quellcode dieses Repositories, alle vier Rust-Programme (`pioneer-sec-audit`, `cartea`, `cartea-standalone`, `episode-lab-rust`) sowie alle 31 eigenen Skills stehen unter der [MIT-Lizenz](LICENSE) (`Copyright (c) 2026 nators-app`).

Um die Lizenzen sauber getrennt zu halten, sind die vier folgenden externen Open-Source-Skills nicht direkt in diesem Repository abgelegt. Mit der Option `-WithExternal` (bzw. `--with-external`) werden beim Setup nur diejenigen Skills aus ihren offiziellen Repositories heruntergeladen, die lokal noch fehlen:

- `/reverse-engineer-anything`: https://github.com/morluto/rea (`MIT`)
- `/humanizer`: https://github.com/blader/humanizer (`MIT`, Siqi Chen)
- `/rea-video`: https://github.com/JuneYaooo/rea-video (`Apache-2.0`, JuneYaooo)
- `/unslop`: https://github.com/heydamir/unslop (`CC-BY-4.0`, Damir Sokolovsky `@heydamir`)

**Danksagung**: Die Struktur von Cartea ist von [Graphify](https://github.com/Graphify-Labs/graphify) (MIT-Lizenz) inspiriert. Cartea ist eine eigenständige Neuentwicklung in Rust und enthält keinen Code von Graphify.
