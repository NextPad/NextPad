# Changelog

Alle nennenswerten Änderungen an diesem Projekt stehen in dieser Datei. Das Format folgt
[Keep a Changelog](https://keepachangelog.com/de/1.1.0/), die Versionsnummern folgen
[Semantic Versioning](https://semver.org/lang/de/spec/v2.0.0.html).

Englische Fassung: [CHANGELOG.md](CHANGELOG.md).

## [Unreleased]

### Geändert

- Der Browser-Tab zeigt den Titel des Pads (seine erste nicht leere Zeile) statt nur „NextPad“, so lassen sich mehrere
  offene Pads unterscheiden; er folgt den Änderungen aller Schreibenden. Die Druckansicht trägt denselben Titel, den
  der Druckdialog als Namen der PDF-Datei vorschlägt.

### Behoben

- Die Mail vor dem Löschen nennt ein Pad mit dem reinen Text seiner ersten Zeile, ohne Markdown-Zeichen wie `**`.

## [1.1.1] - 2026-12-07

### Geändert

- Markdown, Bewertung, Seitenumbruch und Vorlage stehen wieder direkt in der Werkzeugleiste. Das Menü
  „Einfügen“ entfällt, das Menü „Format“ bleibt.
- Die Grundschrift der Startseite und der übrigen Seiten im Rahmen ist 1rem statt 1.0625rem (16 statt 17 px
  bei der Vorgabe des Browsers). Sie folgt weiter der Einstellung im Browser.
- Der Text im Editor und in der Zeitleiste ist 1rem statt 15px (16 px bei der Vorgabe des Browsers) und folgt
  jetzt der Einstellung im Browser.

### Sicherheit

- `serde_json` 1.0.157 statt 1.0.154 (RUSTSEC-2026-0649, RUSTSEC-2026-0650).

## [1.1.0] - 2026-12-06

### Hinzugefügt

- Das Feuerwerk zeigt in der Mitte die Zahl des neuen Jahres, groß und langsam pulsierend.

### Behoben

- Für Screenreader: Die Knöpfe Fett, Kursiv, Unterstrichen, Durchgestrichen, die Listen, die Ausrichtung und
  „Autorenfarben“ melden jetzt, ob sie eingeschaltet sind (`aria-pressed`).
- Wer ein Menü der Werkzeugleiste mit der Tabulatortaste verlässt, lässt es nicht mehr offen zurück.

## [1.0.0] - 2026-12-05

Erste stabile Version. Der Code entspricht 0.30.1.

### Geändert

- Die öffentliche Schnittstelle ist festgelegt und ändert sich erst mit 2.0 unverträglich: Etherpad-API,
  LTI-1.3-Endpunkte und Startparameter, Adressen von Pads, Lese-Kennungen und Exporten, Umgebungsvariablen
  `NEXTPAD_*`, Format des Theme-Ordners. Migrationen der Datenbank gehen nur vorwärts. Die Liste steht im README.

## [0.30.1] - 2026-12-05

### Hinzugefügt

- Handbuch: Kapitel „Text gliedern und ergänzen“ zu Tabellen, Aufgabenliste, Bewertung, Inhaltsverzeichnis, Markdown,
  Seitenumbruch, Format, Absender und Dokumentart und zu früheren Ständen. Die Bilder des Kapitels „Ein Pad anlegen“
  zeigen die neue Werkzeugleiste.

### Behoben

- Das Schloss neben der Personenzahl erschien auch bei Pads ohne Passwort. Es erscheint jetzt nur noch mit Passwort.

## [0.30.0] - 2026-12-05

### Geändert

- Werkzeugleiste des Pads: Sie zeigt links 14 statt 28 Elemente. Schriftgröße, Farbe, Ausrichtung und Einrücken
  stehen im Menü „Format“. Markdown, Bewertung, Seitenumbruch und Vorlage stehen im Menü „Einfügen“. Die Auswahl
  „Tabelle“ erscheint nur in einer Tabelle. Absender und Dokumentart des PDF stehen unter „Teilen und exportieren“.
  Der Knopf für die Autorenfarben steht rechts.

### Behoben

- Hilfe: Der Hinweis zum Inhaltsverzeichnis nennt jetzt beide Bedingungen, unter denen der Titel des Pads fehlt.

## [0.29.1] - 2026-12-04

### Geändert

- Inhaltsverzeichnis ohne den Titel des Pads: Ist die erste Überschrift die einzige der Ebene 1 und folgen ihr
  weitere, dann ist sie der Titel des Pads. Sie steht nicht mehr im Baustein Inhaltsverzeichnis und nicht mehr in
  den Exporten HTML, Markdown, Text, Word und PDF (auch `getHTML` und `getText` der API). Die Seitenleiste behält sie zum Springen. Pads mit mehreren
  Überschriften der Ebene 1 bleiben, wie sie sind.

## [0.29.0] - 2026-12-03

### Hinzugefügt

- Word-Export als .docx aus dem Markdown-Export des Pads. Die Gestaltung kommt aus dem Theme
  (`word` in `theme.json`: Fließtext, Überschriften-Schrift, Logo-Masthead mit Akzentlinie);
  ohne Theme bleibt der Export neutral.

## [0.28.1] - 2026-11-30

### Geändert

- Mit einem Fuß der Einrichtung aus dem Theme entfällt die Fußzeile mit Hilfe-Link und Seitenname (die Hilfe bleibt in der
  Kopfzeile). Der Fuß ist so breit wie der Inhalt.

## [0.28.0] - 2026-11-30

### Hinzugefügt

- Fuß der Einrichtung aus dem Theme: Der Text `rahmen.fuss_html` in `theme.json` setzt Spalten mit Adresse, Links und einer
  Schlusszeile über die Fußlinks der Start- und Hilfeseiten, auf Deutsch und Englisch. Die Gestaltung liefert NextPad.
  Ohne Theme ändert sich nichts.

## [0.27.0] - 2026-11-30

### Sicherheit

- jsonwebtoken 12 mit curve25519-dalek 5.1 (RUSTSEC-2026-0620). NextPad akzeptiert nur RS256 und hat den betroffenen
  Code nie ausgeführt. Drei Ausnahmen in `server/.cargo/audit.toml` entfallen.

### Geändert

- Ein Editor, der nach einem Update noch mit dem alten Bündel offen ist, schreibt nicht mehr mit. Der Server schließt
  seine Verbindung mit dem Code 4409. Der Editor zeigt „NextPad wurde aktualisiert“ mit einem Knopf zum Neuladen und
  lässt den Text zum Kopieren stehen. Vorher konnte ein solcher Editor Elemente aus einem Pad entfernen, die er nicht
  kannte. Editoren aus Versionen vor dieser Prüfung bleiben getrennt, bis sie neu geladen werden. Programme, die `/ws`
  selbst nutzen, senden die Bündelkennung aus `/status` als `?v=`. Browsertest `buendeltest`.

## [0.26.0] - 2026-11-29

### Hinzugefügt

- Saisonschmuck auf den Start- und Hilfeseiten, standardmäßig aus: `NEXTPAD_SCHMUCK=kalender` zeigt Schnee vom 1. Advent
  bis 26. Dezember und Feuerwerk am 31. Dezember und 1. Januar (mitteleuropäische Zeit). Nur CSS mit Ausschalter. Er ist
  bei `prefers-reduced-motion` und im Druck ausgeblendet und erscheint nie im Editor. YunoHost-Paket: Einstellung
  „Saisonschmuck“.

## [0.25.0] - 2026-11-25

### Hinzugefügt

- „Meine Kurs-Pads“ auf der Startseite: Nach der Anmeldung über Moodle oder ILIAS sehen Lehrende die Kursaktivitäten,
  die sie moderieren. Sie sind nach Kurs gruppiert und verweisen auf die Aktivität in der Lernplattform. Kurs- und
  Aktivitätsnamen werden bei jedem Start gespeichert. Pads zeigen ihre Namen daher nach dem nächsten Start.

### Geändert

- Datenbankschema Version 3 (neue Tabelle `pad_lti_namen`). NextPad sichert die Datenbank vor dem Update. Ältere
  Versionen starten auf der aktualisierten Datenbank nicht. Ein Rückweg braucht deshalb auch die Sicherung.

## [0.24.0] - 2026-11-24

### Hinzugefügt

- Die Werkzeugleistenliste „Vorlage“ im Textpad fügt die Gliederung für Gruppenarbeit oder Protokoll an der Cursorstelle
  ein, auf Deutsch und Englisch. Rückgängig macht das wieder rückgängig. Browsertest `vorlagetest`.

## [0.23.1] - 2026-11-23

### Sicherheit

- lettre auf 0.11.24 aktualisiert. Behebt RUSTSEC-2026-0560 bis RUSTSEC-2026-0565: SMTP-Befehlseinschleusung durch ein
  einzelnes LF oder CR, Mail an eine Adresse mit Anführungszeichen im Teil vor dem @ landet bei einer anderen Adresse, gefälschte
  Antworten nach STARTTLS und Dienstverweigerung durch fehlerhafte oder übergroße SMTP-Antworten. NextPad nutzt lettre
  nur für die Aufbewahrungsmails (`NEXTPAD_SMTP_URL`).
- url auf 2.5.9 aktualisiert. Behebt RUSTSEC-2026-0592, einen Stacküberlauf in `Url::origin()` bei verschachtelten
  `blob:`-URLs.

## [0.23.0] - 2026-11-23

Bis auf die Versionsnummer identisch mit dem Release Candidate 0.23.0-rc.1 vom 2026-11-16.

### Aktualisierung

- Das quadratische Layout, das früher `hsd` hieß, heißt jetzt `eckig`: CSS-Klasse `theme-eckig`, Datei
  `static/eckig.css`. Die alten Custom Properties für den roten Akzent und die Hausfarben Blau, Grün und Gelb heißen
  jetzt `--accent`, `--house-blue`, `--house-green` und `--house-yellow`. Ein Stylesheet im Theme-Ordner mit den alten
  Namen muss angepasst werden.
- `NEXTPAD_THEME=hsd` ohne `theme.json` im Theme-Ordner funktioniert weiterhin. Es startet als `eckig` mit `hsd.css` aus
  dem Theme-Ordner und schreibt eine Warnung ins Log.
- Eine Installation mit dem Layout `eckig` und ohne eigenen Akzent zeigt nach der Aktualisierung dunkles Grau statt Rot.
  `farben.akzent` in `theme.json` oder der Akzent unter „Erscheinungsbild“ bringt eine Farbe zurück.
- Schemaversion 2: neue Spalten `pads.stil` (Absender) und `pads.art` (Dokumentart). Der erste Start kopiert die
  Datenbank nach `snapshots/vor-schema-1-2-<Datum>.sqlite`. Version 0.22 startet auf der migrierten Datenbank nicht.

### Hinzugefügt

- Eigene Themes in `NEXTPAD_THEME_DIR` mit einer `theme.json` (Format 1): Name, Basislayout, Stylesheet, Logo,
  Hintergrund, Hausschrift, Farben und ersetzte Texte. NextPad startet nicht bei einem neueren Format, einem fehlenden
  Pflichtschlüssel, einem unbekannten Basislayout oder einem Pfad aus dem Ordner heraus. Ein erfundenes Beispiel-Theme
  liegt in `server/tests/theme-beispiel/` und gehört zu den Browsertests.
- Das YunoHost-Paket akzeptiert jeden Theme-Namen statt einer festen Liste.
- Satzvorlagen im Theme-Ordner (`satzvorlagen` in `theme.json`): Typst-Module mit `#let vorlage(meta, body)`. Eine
  Theme-Vorlage mit der Kennung `standard` ersetzt die eingebaute neutrale. NextPad setzt jede Vorlage einmal beim
  Start. Eine fehlerhafte fällt mit ihrem Typst-Fehler im Log und auf `/admin/erscheinungsbild` heraus. PDFs weichen
  dann auf `standard` aus. Weitere Schriftordner über `schriften`.
- Absender und Dokumentart je Pad. Ein Theme mit `gestaltungen` in `theme.json` listet Absender (Name, Schnitt der
  Hausschrift, Fließtextgruppe, Logo oder Kürzel mit Zusatz). `vorgabe` nennt den Absender, der gilt, wenn niemand
  wählt. Jede Theme-Vorlage, die die Startprüfung bestanden hat, ist eine Dokumentart. Wer ein Textpad bearbeiten darf,
  wählt beides in der Werkzeugleiste (`POST /p/<id>/gestaltung`). Die Wahl gilt für alle PDFs des Pads. Vorlagen
  erhalten den Absender als `meta.absender`.
- Der Editor zeigt die Schriften des PDFs, wo das Stylesheet des Themes es vorsieht: Klassen `np-vorlage-<id>` und
  `np-mit-absender` auf `<body>`, die Schnitte als `--np-schnitt`, `--np-schnitt-vorgabe` und `--np-fliesstext`. Die
  Schnitte liegen unter `/theme/stile/<id>.ttf`. Andere offene Editoren wechseln ohne Neuladen.
- Tabellenhaken: Der PDF-Inhalt ruft `np-linie`, `np-kopf` und `np-quer` auf. Eine Vorlage darf sie definieren und so
  eigene Tabellenlinien zeichnen oder breite Tabellen hochkant halten. Sonst gelten das eingebaute Raster und
  Querformatseiten.
- Breite Tabellen im PDF: Eine Tabelle mit sieben oder mehr Spalten steht zusammen mit einer Überschrift direkt darüber
  auf einer eigenen Querformatseite. Tabellenzeilen brechen nicht mehr über Seiten um. Ausnahme ist eine Zelle, die so
  lang ist, dass die Zeile womöglich nicht auf eine Seite passt.
- Seitenumbrüche: Strg+Enter (Mac: ⌘+Enter) oder ein Knopf in der Werkzeugleiste fügt einen Seitenumbruchblock ein. Er
  erscheint als gestrichelte Linie. Im PDF wird er zu einem weichen Seitenumbruch (keine leeren Seiten), in HTML und
  Druckansicht zu `break-after: page`, in Markdown zu einem HTML-Kommentar und im Text zu einer Leerzeile. `setHTML`
  liest `break-before`/`break-after: page` und das alte `page-break-*: always`. Version 0.22 kennt den Block nicht und
  entfernt ihn beim Öffnen eines Pads. Der übrige Text bleibt.

### Geändert

- Das eingebaute PDF-Layout ist jetzt das Typst-Modul `server/src/satz/standard.typ`. Die Ausgabe ist unverändert.
- Das Layout `eckig` ist nicht mehr standardmäßig rot. Sein Akzent ist dunkelgrau (`#333`, dunkler Modus `#c4c4c4`) auf
  der Startseite, im Editor und im Quiz. Ein Theme setzt seinen Akzent mit `farben.akzent` in `theme.json`, ein Admin
  unter „Erscheinungsbild“. Die Warnung in der Statusleiste des Editors nutzt das Fehlerrot `#b00020`. Die Textfarbe
  „Rot“ ist jetzt `#d32f2f` (4,98:1 auf Weiß). Text mit dem alten Rot behält es.

## [0.22.1] - 2026-11-15

### Sicherheit

- Mitgeliefertes SQLite über rusqlite 0.43 (libsqlite3-sys 0.40) aktualisiert. Behebt RUSTSEC-2026-0459
  (CVE-2026-119375): SQLite vor 3.54.0 konnte nicht initialisierten Speicher zurückgeben, wenn es eine Datenbank
  zusammen mit einer manipulierten `-wal`-Datei öffnete. NextPad ist nur dort betroffen, wo es Dateien von Dritten
  öffnet, zum Beispiel bei `nextpad check` auf einer fremden Sicherung.

## [0.22.0] - 2026-11-15

### Aktualisierung

- Der erste Start auf einer vorhandenen Datenbank schreibt `snapshots/vor-schema-0-1-<Datum>.sqlite` daneben und setzt
  die Schemaversion 1.

### Hinzugefügt

- `nextpad snapshot <Ziel> [--quelle <Datenbank>]` schreibt eine konsistente Kopie der laufenden Datenbank und prüft
  sie. `nextpad check <Datei>` prüft Integrität und Schemaversion: Exit 0 passt, 3 neuer als dieses Programm, 1 Fehler.
- Schemaversion in der Datenbank. Ein Programm startet nicht auf einer neueren Datenbank und kopiert eine ältere nach
  `snapshots/`, bevor es sie migriert.

### Geändert

- Theme `hsd`: Der im Programm mitgelieferte Basisstil enthält keine Hausschrift und keine Hausfarbe mehr. Eine Datei
  `hsd.css` in `NEXTPAD_THEME_DIR` wird danach geladen und unter `/theme/hsd.css` ausgeliefert. Ohne diese Datei nutzt
  das Theme die Editorschrift (Quicksand) und einen dunkelgrauen Akzent. Installationen mit dem Theme `hsd`, die das
  bisherige Aussehen behalten wollen, brauchen vor der Aktualisierung `hsd.css` im Theme-Ordner.
- YunoHost-Paket: Eine Sicherung enthält einen Snapshot der Datenbank statt der Live-Datei mit ihrem WAL. `secrets/` und
  `theme/` werden für sich gesichert. Eine Aktualisierung macht zuerst einen Snapshot, weil die Sicherung vor der
  Aktualisierung bei YunoHost keine Pads enthält. Nach einer fehlgeschlagenen Aktualisierung stellt die
  Wiederherstellung diesen Snapshot zurück, wenn die Datenbank neuer ist als das Programm. Die zwei neuesten Snapshots
  jeder Art bleiben erhalten. Manuelle Kopien `data/nextpad.sqlite.vor-*` wandern einmalig nach `archiv/`.

### Behoben

- CI: clippy 1.100 beanstandete zwei Indexschleifen in den Warnungen zum Erscheinungsbild (`needless_range_loop`).

## [0.21.0] - 2026-11-14

### Aktualisierung

- Vor der Aktualisierung `data/` sichern und aktualisieren, solange niemand schreibt. Links, Zitate und Trennlinien sind
  neue Elemente im Dokument. Ein Browsertab, der noch den vorherigen Editor ausführt, kennt sie nicht.

### Hinzugefügt

- Links: Eine getippte oder eingefügte Adresse wird zum Link. Markdown `[Text](Adresse)` funktioniert beim Tippen, beim
  Einfügen und im Markdown-Dialog. Der Kettenknopf oder Strg+K macht markierten Text zum Link. Nur `http:`, `https:` und
  `mailto:` werden akzeptiert. Der Server prüft die Adresse bei jedem Export erneut. Beim Schreiben zeigt ein Klick auf
  einen Link die volle Adresse mit „Öffnen“, „Ändern“ und „Link entfernen“. In der Leseansicht öffnet der Klick den Link
  in einem neuen Tab. Links sind Teil der Exporte nach HTML, Markdown, Text („Text (Adresse)“) und PDF sowie des
  HTML-Imports.
- Zitate: `> ` am Zeilenanfang oder „Zitat“ im Absatzstil-Menü. Sie werden nach Markdown, Text und PDF exportiert und
  beim Import aus `<blockquote>` gelesen.
- Trennlinien: `---` am Zeilenanfang. `<hr>` wird beim Import gelesen.

### Geändert

- Die Vorgaben nennen keine bestimmte Institution mehr, in jedem Theme einschließlich `hsd`: Die Institution fällt auf
  „Hochschule“ zurück und der Untertitel auf „Gemeinsam schreiben im Browser“. Wer eine frühere Formulierung behalten
  will, setzt beides unter „Erscheinungsbild“.

### Behoben

- Eingefügtes Markdown verliert keinen Inhalt mehr: Überschriftsebenen 5 und 6 werden Ebene 4 statt Ebene 1. Ein Bild
  (`![Text](Adresse)`) bleibt als Zeichen im Text stehen, statt das ganze Einfügen abzubrechen. Scheitert das Lesen des
  Texts als Markdown, wird er unverändert als Absätze eingefügt.
- Zeitleiste: Während der Verlauf lädt, ist sie als beschäftigt markiert (`aria-busy`). So warten Screenreader und Tests
  darauf. Zwei Browsertests lasen den Schieberegler auf langsamen CI-Runnern zu früh.
- CI: Actions für Node 24 (v7). Der Server-Job baut und testet in Debian 12 (Container `rust:1-bookworm`) auf einem
  Runner, der auf `ubuntu-24.04` festgelegt ist.

## [0.20.0] - 2026-11-04

### Hinzugefügt

- Codeblöcke: drei Backticks (optional mit Sprache, etwa ```` ```python
  ````) oder „Code“ im Absatzstil-Menü. Eingefügter Text bleibt in einem Codeblock unverändert. Tab und Umschalt+Tab rücken um zwei Leerzeichen ein. Esc gefolgt von Tab verlässt den Editor. Autorenfarben bleiben sichtbar. Die Sprache bleibt in HTML (`class="language-…"`)
  und Markdown erhalten. Keine Syntaxhervorhebung.
- Import: `<pre>` in HTML (`setHTML`, Wiederherstellung aus einer Moodle-Sicherung) wird wieder zu einem Codeblock statt
  zu einem Absatz mit Inline-Code.

### Geändert

- PDF: Das Hausdesign (Hausschrift, Schriften und Logo aus `NEXTPAD_THEME_DIR`) gilt nur mit `NEXTPAD_THEME=hsd`. Mit
  `nextpad` und `rund` zeigt das PDF nur ein unter „Erscheinungsbild“ hochgeladenes Logo und die Akzentfarbe und ist in
  Liberation Sans gesetzt. Vorher nutzten diese Themes ebenfalls die Hausschrift und den Theme-Ordner.

### Behoben

- Der Markdown-Export von Codeblöcken maskiert `<`, `>` und `&` nicht mehr. Der Zaun wird länger, wenn der Code
  Backticks enthält. Das PDF eines Codeblocks zeigt keine Formatierungs-Tags mehr und nutzt Liberation Mono (jetzt
  eingebaut).

## [0.19.0] - 2026-11-02

### Aktualisierung

- Vor der Aktualisierung `data/` sichern. Die Datenbank erhält zwei neue Spalten (`pads.pw_hash`,
  `pads.owner_link_hash`) und zwei neue Tabellen (`pad_unlocks`, `pad_owners`). Sie werden beim ersten Start automatisch
  ergänzt.

### Geändert

- Anmeldefehler, Hilfe und Aufbewahrungshinweise sprechen von „der Lernplattform“ oder „Moodle oder ILIAS“ statt nur von
  Moodle. Die Kontozeile lautet „Über die Lernplattform angemeldet“.
- Gäste sehen auf Englisch „Guest“ statt des gespeicherten Platzhalters „Gast“, auch in der Zeitleiste.
- Container-Dateien: englische Kommentare, weniger davon. OCI-Labels statt `maintainer`.
- Handbuch: Breite Tabellen, die auf Handys seitwärts scrollen, sind mit der Tastatur erreichbar.
- Ideensammlung: Teilnehmende sehen über der Sammlung „Ideensammlung · Mitmachen“. Nur wer moderiert, sieht weiterhin
  „Bearbeitungsansicht“.
- LTI: Der QR-Code und „Zurück zum Kurs“ führen zurück zu der Plattform, von der der Start kam. NextPad liest die
  Plattform aus dem Claim `tool_platform` und baut die Links für Moodle und ILIAS. Für andere Plattformen zeigt es
  keinen von beiden. Vorher nutzten beide immer Moodle-Adressen.
- Ideensammlung und Quiz: Die Hinweise für Kursteilnehmende nennen Moodle nicht mehr.
- Handbuch: Die Filme haben eine Tonspur mit Klicks, einem Buzzer und leiser Musik. Sie starten weiterhin stumm.
- Projektseite nach Zielgruppe geordnet: zuerst Lehrsituationen, Funktionen und Lernplattformen, dann ein Teil „Für den
  Betrieb“ mit Datenschutz, Technik und Barrierefreiheit, einschließlich der Grenzen von Zeichenbrett und Buzzer.
- Handbuch: klarere Reihenfolge bei „Pad erstellen“ und „Quiz erstellen“. Ein Ausweg für Moderation, die an einen
  Browser gebunden ist.

### Hinzugefügt

- Besitz-Link für freie Pads: Unter „Mein Pad“ kann, wer ein Pad verwaltet, einen Link erstellen. Mit ihm kann ein
  anderer Browser das Pad ebenfalls verwalten, etwa am PC im Hörsaal oder nach dem Löschen der Browserdaten. Er wird
  einmal angezeigt und nur als Hash gespeichert. Ein neuer Link oder das Widerrufen entfernt Browser, die über den alten
  hinzugekommen sind.
- Passwort für freie Pads: Wer ein Pad erstellt hat, kann unter „Teilnehmende“ in „Schutz“ ein Passwort setzen, ändern
  oder entfernen. Ohne Zugang fragt die Seite nach dem Passwort. Export, Zeitleiste, Live-Verbindung und der
  Nur-Lese-Link sind ebenfalls gesperrt. Gespeichert wird nur ein Argon2id-Hash. Eine Passwortänderung beendet alle
  bisherigen Zugänge. Fehlversuche sind je Netz begrenzt (30 in 15 Minuten, zurückgesetzt durch ein richtiges Passwort,
  damit Tippfehler hinter dem NAT eines Hörsaals den Raum nicht sperren). Ein Pad selbst wird nie gesperrt, sondern nach
  20 Fehlversuchen nur gebremst. Versuche werden vor der Prüfung gezählt, damit parallele Anfragen das Limit nicht
  umgehen. Triviale Passwörter und der Padname werden abgelehnt. Ein Schloss neben der Personenzahl zeigt ein
  geschütztes Pad. Besitzende sehen einmalig einen Hinweis, wo sie ein Passwort setzen. Lässt sich das Passwort nicht
  lesen, bleibt das Pad geschlossen. Beim Ändern eines vorhandenen Passworts wird zuerst nachgefragt. Wer das Pad offen
  hat, sieht einen Hinweis mit „Neu laden“ und verliert keinen ungespeicherten Text. Der Inhalt ist nicht verschlüsselt
  (Ende-zu-Ende-Verschlüsselung folgt gesondert).
- Handbuchkapitel „Welches Werkzeug wann“: Lehrsituationen nach Gruppengröße, Zeit und Raum, Aufgaben zum Übernehmen,
  Hinweise zu Datenschutz und Barrierefreiheit, auf Deutsch und Englisch.
- Die Hilfeseite verlinkt das Handbuch auf der Projektseite (nextpad.github.io/handbuch, /en/manual) mit
  Schritt-für-Schritt-Anleitungen und kurzen Filmen. Der Quiz-Abschnitt verlinkt seine drei Anleitungen.
- Handbuchkapitel zur Ideensammlung mit zwei Anleitungen und Filmen (anlegen, sammeln und moderieren), auf Deutsch und
  Englisch. Der Hilfeabschnitt der Ideensammlung verlinkt sie.
- Handbuchkapitel „In Moodle einbinden“ mit echten Screenshots aus Moodle 5.3: eine Aktivität zu einem Kurs hinzufügen
  für Lehrende und die LTI-1.3-Werkzeuge für die Moodle-Administration registrieren, auf Deutsch und Englisch.
- Handbuchseite „Pad erstellen“ unter Erste Schritte mit echten Screenshots: ein Pad erstellen, gemeinsam schreiben, den
  eigenen Namen eintragen, den Link teilen und exportieren, auf Deutsch und Englisch.
- Handbuchkapitel „In ILIAS einbinden“ mit echten Screenshots aus ILIAS 11: ein Objekt zu einem Kurs hinzufügen für
  Lehrende und die LTI-1.3-Werkzeuge für die ILIAS-Administration registrieren, auf Deutsch und Englisch.

### Behoben

- Handbuch: Der Link von der Ideensammlung zum Moodle-Kapitel führt nicht mehr auf eine fehlende Seite.

## [0.18.0] - 2026-10-30

### Hinzugefügt

- Drei Looks für Schulen und Hochschulen: `nextpad` (eckig, petrol), `rund` (abgerundet, Lexend) und das vorhandene
  `colibris` (leicht abgerundet). `hsd` bleibt. Die Schriften werden als lateinische WOFF2-Teilmengen mit dem Programm
  geliefert. Aus dem Netz wird nichts geladen. Die Teilmenge von Liberation Sans heißt „NextPad Sans“, weil die
  Schriftlizenz den Originalnamen vorbehält.
- Cargo-Feature `pdf` (standardmäßig an) für den PDF-Satz mit Typst. Das Container-Image baut ohne es und bleibt klein.
  Pads bieten dort keinen PDF-Export, `/export/pdf` antwortet 404 mit einem Hinweis in beiden Sprachen und die Mail vor
  dem Löschen hängt das einfache PDF an. CI prüft beide Builds und startet das Image.
- `docker-compose.yml` und `.env.example` nach linuxserver.io.
- Projektseite unter https://nextpad.github.io (Zola) mit den drei Looks.
- `web/test/browsertests.sh themes`: axe-Prüfungen der Startseite und der Ideensammlung für jeden Look, hell und dunkel.

### Geändert

- Das Repository ist nach https://github.com/NextPad/NextPad umgezogen. Releases ab 0.17.3 erscheinen dort.
- **Der Standard-Look ist jetzt `nextpad` statt `colibris`.** `NEXTPAD_THEME=colibris` behält das alte Aussehen.
  YunoHost-Installationen behalten ihre gespeicherte Wahl.
- Ein unbekanntes `NEXTPAD_THEME` stoppt den Start mit einem Fehler.
- Nur der Look `hsd` nennt die Hochschule im Untertitel. Die anderen sagen „Gemeinsam schreiben im Browser“.

### Behoben

- Die Startseite von `colibris` hat eine Überschrift und eine Hauptmarke (main landmark) für Screenreader.
- Die Startseite von `colibris` erfüllt WCAG 2.2 AA: dunkle Fläche hinter dem Formular, weißer Knopftext, 44-px-Ziele,
  16 px Eingabetext (der Kontrast lag vorher bei 1,87:1 und 3,05:1).

## [0.17.3] - 2026-10-29

### Geändert

- Die HTTP-API liest `multipart/form-data` mit der Multipart-Unterstützung von axum (multer) statt mit einem selbst
  geschriebenen Parser. Gequotete Grenzen, Leerzeilen in Werten und fehlerhafte Bodys sind durch Unit-Tests abgedeckt.
  Ein fehlerhafter Teil beendet das Lesen und behält die bis dahin gelesenen Felder.
- `CONTRIBUTING` und `SECURITY` gibt es auf Englisch und Deutsch (`*.de.md`).

## [0.17.2] - 2026-10-29

### Behoben

- Platzhalter in Texten werden in einem Durchgang gefüllt. Geschweifte Klammern in einem Padtitel oder einem Namen
  werden daher nie ersetzt.
- Der Sprachumschalter speichert die Wahl für die Mail vor dem Löschen nur, wenn der Klick von NextPad selbst kommt. Ein
  Link auf einer anderen Seite kann sie nicht mehr ändern. Das Cookie für die Seitensprache wird wie bisher gesetzt.
- Die letzten nur deutschen Antworten der API (Herkunftsprüfung, Wiederherstellen ohne Version, Aktionen nur für
  Besitzende) folgen der Sprache der Anfrage.

## [0.17.1] - 2026-10-29

### Behoben

- In einem freien Pad mit Institutionslogo führt das Logo oben links in der Werkzeugleiste jetzt zur Startseite, wie das
  Haussymbol. Es hat einen Namen für Screenreader und ist mindestens 44 px groß.
- Das Wiederherstellen einer früheren Version aus der Zeitleiste behält die Einrückung von Absätzen und Überschriften
  (beigetragen in #1).
- Die Fehlerseiten der Moodle-Anmeldung (LTI) folgen der Sprache: zuerst die eigene Wahl der Person, sonst die Sprache
  aus Moodle, sonst die Browsersprache. Vorher waren sie nur deutsch.
- Der Knopf „Autorenfarben ein/aus“ in der Werkzeugleiste des Editors war auf englischen Seiten deutsch.

## [0.17.0] - 2026-10-29

Hinweis zur Aktualisierung: Die Datenbank erhält die Spalte `authors.sprache`, die beim Start automatisch ergänzt wird.
Vor der Aktualisierung die Datenbank sichern. Eine ältere Version arbeitet mit der zusätzlichen Spalte weiter.

### Hinzugefügt

- Deutsch und Englisch durchgängig: Seiten und Meldungen, Hilfe, Editor, Ideensammlung (einschließlich der Tafel für den
  Projektor), Quiz-Raster, Buzzer-Messung, Exporte, die Mail vor dem Löschen und die Einstellungsseite zum
  Erscheinungsbild für Admins. Text in Pads und alles, was Menschen eingeben, bleibt wie geschrieben.
- Sprachwahl in dieser Reihenfolge: die eigene Wahl der Person über den Umschalter „DE | EN“ in der Seitenkopfzeile und
  der Werkzeugleiste des Editors (ein Jahr gemerkt, auch innerhalb der Moodle-Aktivität, mit Rückkehr zur selben Seite),
  die Sprache aus Moodle beim LTI-Start (`launch_presentation.locale`), die Browsersprache, sonst Deutsch.
- Exporte folgen der Sprache der Anfrage: Inhaltsverzeichnis in HTML, Text, Markdown und PDF, PDF-Kopfzeile, Datum und
  Seitenzahlen (mit englischer Silbentrennung) und Druckansicht. Die CSV der Ideensammlung ist auf Englisch
  kommagetrennt (`No,Entry,Votes,Done`, `ideas.csv`) und bleibt auf Deutsch semikolongetrennt. Eine Quiz-Fragentabelle
  darf mit der englischen Kopfzeile `Category | Points | Question | Answer` beginnen.
- Die Mail vor dem Löschen nutzt die Sprache, die die besitzende Person zuletzt bei der Anmeldung über Moodle gewählt
  hat, mit dem PDF in dieser Sprache. Ohne Wahl enthält sie beide Sprachen, Deutsch zuerst.
- Einladen aus dem Editor: „Teilen und exportieren“ (früher „Export“) beginnt mit „Link kopieren“ und, wo das Gerät es
  anbietet, „Über das Gerät teilen“. Ist das Kopieren gesperrt, etwa in Moodle, erscheint der Link markiert zum Kopieren
  von Hand. Nur für freie Pads. Menüeinträge sind mindestens 44 px hoch.
- Betriebsdokumentation auf Englisch und Deutsch: `server/README.md` (Konfiguration), `docs/docker.md` und die
  YunoHost-Dokumente sind englisch, daneben stehen deutsche Fassungen (`*.de.md`, YunoHost `doc/*_de.md`). Das
  YunoHost-Konfigurationspanel und die Installationsfragen haben durchgehend englische Beschriftungen.

### Geändert

- CI führt die Browser- und API-Tests (`web/test/browsertests.sh`) gegen frisch gestartete Server aus, mit demselben
  Skript wie lokal. Das schließt den Test der Einstellungen zum Erscheinungsbild ein, der vorher nur von Hand lief.
  clippy läuft mit `-D warnings`. Vier Tests, die nur Werte ausgaben (Sync, Zeitleiste, Gäste, Markdown), prüfen sie
  jetzt und scheitern mit Exit-Code 1, wie alle anderen.
- Buzzer und Buzzer-Messung: Jede Anfrage zum Uhrenabgleich gibt nach 3 s auf. Eine hängende Verbindung hält ein Handy
  so nicht mehr bei einem alten Versatz. Die Messseite und ihr Urteil sagen jetzt, was gemessen wird (wie stark der
  Uhrenabgleich schwankt, nicht ob die Uhr stimmt) und dass die Reaktionszeit die kurze Abfrage bis zum Erscheinen des
  Knopfs enthält. Eine fehlgeschlagene Empfangsmeldung wird einmal wiederholt und dann angezeigt statt verworfen.
  Messung und Spiel teilen sich eine Schwelle von 50 ms.
- Eine durch einen Absturz unter der Sperre vergiftete Sperre wird weiterhin wiederhergestellt, aber jetzt als Fehler
  mit ihrer Fundstelle protokolliert.
- `web/package.json` trägt die Serverversion. Ein Unit-Test hält beide im Gleichschritt. `CITATION.cff` nennt wieder die
  aktuelle Version.

### Behoben

- Die Hilfe erwähnte einen Knopf „Teilen“, den es nicht gab.
- Die Mail vor dem Löschen einer Ideensammlung nannte einen Knopf, der tatsächlich „Teilen, zeigen, sichern“ heißt.
- Auf englischen Seiten im Look `hsd` zeigte die Startseite den deutschen Standard-Untertitel.
- Die Beschriftung für die Leseansicht im Editor war auf englischen Seiten deutsch. Das Logo in der Werkzeugleiste des
  Editors wurde unabhängig von der konfigurierten Institution als fester Institutionsname vorgelesen.

## [0.16.0] - 2026-10-29

### Hinzugefügt

- Eine frühere Version aus der Zeitleiste wiederherstellen: Die besitzende Person eines freien Pads (in Moodle:
  Lehrende) kann jeden Schritt und jede gespeicherte Version mit „Diesen Stand wiederherstellen“ zurückholen. Der Server
  baut diese Version nach und wendet sie als neue Änderung an. Die Version davor bleibt so in der Zeitleiste. Andere
  Personen und Nur-Lese-Links können nicht wiederherstellen (Prüfung auf dem Server).
- Add-ons lassen sich je Instanz mit `NEXTPAD_ADDONS` schalten (kommagetrennt `ideen`, `quiz`, `zeichenbrett`, nicht
  gesetzt = alle, leer = keine). Ein abgeschaltetes Add-on hat keine Kachel auf der Startseite, keine Routen, keinen
  Hilfeabschnitt und keinen Moodle-Aktivitätstyp. Vorhandene Pads zeigen einen Hinweis und behalten ihre Daten, die beim
  Löschen des Pads weiterhin entfernt werden. Das YunoHost-Paket fragt bei der Installation und bietet die Schalter im
  Konfigurationspanel an. Vorhandene Installationen behalten alle Add-ons.

### Geändert

- Das Pad ist der Kern. Ideensammlung, Quiz-Raster (mit Buzzer und Buzzer-Messung) und Zeichenbrett sind Add-ons in
  `server/src/addons/`. Jedes beschreibt sich selbst (Tabellen, Routen, Seite, Export, Kachel, Hilfe, Moodle-Typ). Der
  Kern prüft Padtypen nicht mehr einzeln. Der Live-Kanal und die QR-Codes sind gemeinsame Kerndienste.
- Die Löschmitteilung für ein Quiz hängt kein leeres PDF mehr an. Sie sagt stattdessen, wie sich das Quiz sichern lässt.

## [0.15.0] - 2026-10-28

### Hinzugefügt

- Quiz-Countdown: Die Zeit je Frage wird beim Anlegen des Quiz gesetzt (Standard 10 Sekunden, 0 schaltet ihn ab). Er
  läuft ab dem Öffnen einer Frage groß auf dem Projektor. Danach nimmt der Buzzer keine Eingaben mehr an.
- Der Projektor zeigt die Reaktionszeit des ersten Teams (Zeit vom Öffnen der Frage bis zum Druck).
- Nach einer falschen Antwort (Minuspunkte) bleibt die Frage offen. Der Projektor zeigt „Jetzt dran“ mit dem nächsten
  Team in der Buzzer-Reihenfolge. Die Reihenfolge markiert die falsche Antwort.
- Statistik auf dem Endbildschirm: schnellstes Team und mittlere Reaktionszeit je Team.

### Behoben

- Ein fehlgeschlagener SQLite-Schreibstapel (zum Beispiel bei gesperrter Datenbank) wird mit wachsenden Pausen
  wiederholt statt verworfen. Das Laden eines Pads und der Verlaufsexport warten auf ausstehende Schreibvorgänge und
  melden einen Fehler, wenn diese nicht gespeichert werden können.
- Eine Wertung wird nur für die Frage angenommen, die in einem laufenden Spiel gerade offen ist.

## [0.14.0] - 2026-10-28

### Hinzugefügt

- Spielablauf im Quiz: Nach dem Speichern ist das Raster gesperrt und die Handys wählen ihr Team (Wechsel erlaubt).
  „Spiel starten“ entsperrt das Raster und legt die Teams fest. „Spiel beenden“ zeigt das Ergebnis jederzeit, auch bei
  offenen Feldern. „Neues Spiel“ setzt Punkte und gespielte Felder zurück und behält Fragen und Teams. „Rückgängig“ nach
  dem Beenden setzt das Spiel fort. Quizze, die vor der Aktualisierung liefen, laufen weiter.
- Buzzer auf dem Projektor: Das Team, das zuerst gedrückt hat, erscheint groß („gleichauf“, wenn zwei Teams innerhalb
  von 50 ms liegen). Beim ersten Druck einer Frage ertönt ein Buzzer-Ton. Der Ton wird im Browser erzeugt, lässt sich im
  Menü abschalten und spielt erst, nachdem die Spielleitung einmal auf die Seite geklickt hat (Browserregel).
- Werkzeuge der Spielleitung wanderten in ein Menü „⋯“ rechts (Rückgängig, QR-Code, Vollbild, Fragen bearbeiten,
  Buzzer-Messung, Ton). Der obere Bereich bleibt so frei für das Spiel.

## [0.13.1] - 2026-10-28

### Geändert

- Quiz auf dem Handy: Ist ein Team gewählt und keine Frage offen, sagt eine Zeile, dass der Buzzer erscheint, sobald die
  Spielleitung eine Frage öffnet. Vorher zeigte das Handy nichts und der Buzzer wirkte kaputt.
- Die Teamwahl ist auf dem Endbildschirm ausgeblendet.
- Kein Teamwechsel während eines laufenden Spiels: Sobald eine Frage offen oder gespielt ist, entfällt „Team wechseln“.
  Der Server lehnt einen Druck von einem Gerät ab, das in diesem Spiel schon für ein anderes Team gedrückt hat. Spätes
  Beitreten funktioniert weiterhin.

## [0.13.0] - 2026-10-28

### Hinzugefügt

- Moodle-Aktivitäten zeigen „Zurück zum Kurs“: bei Textpads in der Werkzeugleiste, bei Quiz und Ideensammlung in der
  Kopfzeile. Der Link führt auf die Moodle-Kursseite (`…/course/view.php?id=<Kontext-ID>`), die bei jedem Start gemerkt
  wird. Er öffnet sich im obersten Fenster, wenn die Aktivität eingebettet ist.
- Quiz: Solange die Spielleitung die Buzzer-Messung geöffnet hat, sehen alle anderen oben rechts im Quiz „An der Messung
  teilnehmen“. Das ist der Weg in die Messung aus Moodle, wo der QR-Code zum Quiz führt. Der Knopf verschwindet etwa 15
  Sekunden, nachdem die Spielleitung die Messseite verlassen hat. Während einer Frage ist er ausgeblendet.

- Aufgabenlisten durch Tippen von Markdown: „- [ ] “ und „- [x] “ werden jetzt zu einer Aufgabe (vorher machte der
  Strich einen Aufzählungspunkt und „[ ]“ blieb Text). „[ ] “ am Zeilenanfang und eingefügtes Markdown funktionierten
  bereits.

### Behoben

- Der Quiz-Buzzer hing bei „Verbinde …“, nachdem die Seite mit bereits gewähltem Team neu geladen wurde (zurück aus der
  Buzzer-Messung, erneuter Start aus Moodle oder Neuladen durch das Handy nach der Bildschirmsperre). Der Uhrenabgleich
  startete nur beim Wählen eines Teams. Jetzt startet er auch, wenn die Seite mit einem gespeicherten Team lädt.
- Der PDF-Export zeigt für Bewertungen Daumen hoch und runter, gezeichnet wie im Editor, statt „+2 · −1“.
- Die Knöpfe zum Einrücken und Ausrücken geben den Fokus immer an den Text zurück, auch wenn sich nichts ändert. Vorher
  setzte ein folgendes Tab den Fokus auf den nächsten Knopf.

## [0.12.3] - 2026-10-28

### Hinzugefügt

- Einrücken von einfachen Absätzen und Überschriften, nicht nur von Listeneinträgen: Tab und Umschalt+Tab oder die
  Knöpfe zum Einrücken und Ausrücken verschieben den Absatz (oder alle markierten Absätze) um eine Stufe, bis zu acht
  Stufen. Listen behalten die Verschachtelung mit Tab, Tabellen das Springen zwischen Zellen. Die Exporte nach HTML,
  Text und PDF behalten die Einrückung. Markdown hat keine.

### Bekannte Einschränkungen

- Der HTML-Import (API `setHTML`, Vorlagen) liest die Einrückung nicht zurück.

## [0.12.2] - 2026-10-28

### Behoben

- Moodle-Aktivitäten: Der QR-Code auf dem Quiz-Raster, der Buzzer-Messung und der Ideenwand war leer. Er führt jetzt zur
  Aktivität in Moodle (`…/mod/lti/view.php?l=<id>`), die bei jedem Start aus Moodle gemerkt wird. Das Scannen heißt,
  sich in Moodle anzumelden und in der Aktivität zu landen. Ohne bekannte Adresse ist der QR-Knopf ausgeblendet.

## [0.12.1] - 2026-10-28

### Hinzugefügt

- Buzzer und Buzzer-Messung: Kann der Browser den Bildschirm nicht anlassen (kein Screen Wake Lock oder Anfrage
  abgelehnt), zeigt das Handy, wie sich die automatische Sperre für die Sitzung ausschalten lässt.

## [0.12.0] - 2026-10-28

### Hinzugefügt

- Buzzer im Quiz-Raster: Zuschauende wählen ihr Team auf dem Handy und erhalten einen großen Buzzer, solange eine Frage
  offen und nicht aufgedeckt ist. Die Handys gleichen alle paar Sekunden ihre Uhr mit dem Server ab. Der Server reiht
  die Teams nach der Zeit des Drucks ein, nicht nach dem Eintreffen, legt die Reihenfolge eine halbe Sekunde nach dem
  ersten Druck fest und markiert Teams mit weniger als 50 ms Abstand als gleichauf. Ein Druck je Handy und Frage.
  Unplausible Zeiten fallen auf das Eintreffen zurück und werden markiert. Die Reihenfolge erscheint auf dem Projektor
  und auf den Handys. Das erste Team ist neben den Wertungsknöpfen markiert.
- Textpad als Moodle-Kursaktivität: Der eigene Parameter `typ=pad` (oder die Werkzeug-URL `…/lti/pad`) öffnet für jede
  Aktivität ein eigenes Pad, wie ein Gruppen-Pad bei Etherpad. Nur wer es aus Moodle startet, kommt hinein.

## [0.11.1] - 2026-10-28

### Geändert

- Quiz-Raster: Die Kacheln heben sich vom Hintergrund ab (weiß mit schwarzem Rahmen und Rand) und reagieren auf Maus und
  Tastaturfokus: Sie kehren die Farben um, heben sich leicht und erhalten einen roten Rand. Bei reduzierter Bewegung
  bewegt sich nichts.

## [0.11.0] - 2026-10-28

### Hinzugefügt

- Buzzer-Messung für das Quiz-Raster: Handys treten per QR-Code bei, gleichen alle paar Sekunden ihre Uhr mit dem Server
  ab und drücken auf ein Signal der Spielleitung. Die Spielleitung sieht Umlaufzeiten, verbleibenden Uhrenfehler,
  Signalverzögerung und wie oft sich der erste Druck nach Eintreffen vom ersten Druck nach korrigierter Zeit
  unterscheidet, dazu ein Urteil und einen CSV-Export. Gespeichert werden nur Zeiten und der Gerätetyp (iOS, Android,
  andere), keine Namen.

### Geändert

- Quiz-Raster: Gespielte Felder sind gesperrt (der Server weigert sich, sie wieder zu öffnen, Rückgängig holt eine Frage
  zurück). Die geänderte Punktzahl wird kurz hervorgehoben (bei reduzierter Bewegung ein statischer Umriss). Während
  einer Frage werden nur Aufdecken, Wertung und Vollbild angezeigt.
- Quiz-Raster: Nach der letzten Frage zeigt ein Endbildschirm die Rangliste, den Sieger (oder ein Unentschieden) und zur
  Diskussion die Fragen, die niemand gelöst hat oder die erst nach einer falschen Antwort gelöst wurden.

## [0.10.0] - 2026-10-28

### Hinzugefügt

- Quiz-Raster: eine neue Padart für ein Wiederholungsquiz im Unterricht. Die Spielleitung fügt eine Tabelle ein
  (Kategorie, Punkte, Frage, Antwort), benennt die Teams und führt das Raster auf dem Projektor. Alle anderen folgen
  live auf dem Handy per QR-Code. Antworten erreichen Zuschauende erst nach dem Aufdecken. Punkte je Team, Rückgängig,
  Tastatursteuerung (Leertaste, Esc, Z) und ein Export der Wertung. Verfügbar von der Startseite und per LTI.

## [0.9.3] - 2026-10-28

0.9.2 wurde gebaut, aber nicht veröffentlicht. Seine Korrekturen sind Teil dieses Releases.

### Hinzugefügt

- „Öffnen oder anlegen“ ohne Namen erstellt ein Pad mit einem zufälligen Namen, wie „Neues Pad“.

### Behoben

- Emojis im PDF (etwa die Daumen der Bewertungen) waren leere Kästchen. Das PDF bettet jetzt die einfarbige Schrift Noto
  Emoji (SIL Open Font License 1.1) als Ersatz ein.
- Der engere Abstand aus 0.9.1 wird jetzt wirklich ausgeliefert: Er stand nur im erzeugten Stylesheet, das der
  Release-Build überschreibt. Er steht jetzt im Quell-Stylesheet des Editor-Bündels.
- Die Cache-Busting-Version der Editor-Stylesheets deckt jetzt auch das Stylesheet des Themes `hsd` ab. Browser laden so
  ein geändertes Theme, statt bis zu einem Jahr das alte zu behalten.

## [0.9.1] - 2026-10-28

### Geändert

- Theme `hsd`: Alle Überschriften im Editor in Arial fett wie in den LaTeX-Vorlagen des Hauses. Die Hausschrift bleibt
  beim Wortzeichen der Startseite und bei Überschriften der Ebene 1 im PDF. Zeilenhöhe 1,4 statt 1,55.
- Engere Abstände in beiden Themes: Listeneinträge ohne Absatzabstand (2 px zwischen den Einträgen), Überschriften mit
  mehr Abstand darüber als darunter. Das gilt auch in der Zeitleiste und der Druckansicht.

## [0.9.0] - 2026-10-27

### Hinzugefügt

- Tabellen: Ein Knopf in der Werkzeugleiste fügt eine 3 × 3-Tabelle mit Kopfzeile ein. Das Menü „Tabelle“ (aktiv
  innerhalb einer Tabelle) fügt Zeilen und Spalten hinzu oder löscht sie und schaltet die Kopfzeile um.
  Markdown-Tabellen (`| A | B |` mit einer Zeile `| --- |`) werden beim Einfügen und im Markdown-Dialog zu Tabellen. Der
  Export erfolgt als HTML-Tabelle, GFM-Tabelle, Text und Typst-Tabelle im PDF. `setHTML` liest Tabellen zurück, sodass
  Moodle-Sicherung und -Wiederherstellung sie behalten.
- Bewertung mit Daumen hoch und Daumen runter als Inline-Block. Eine Stimme je Person und Bewertung, erneutes Klicken
  nimmt sie zurück. Die Stimmen liegen in der Y.Map `ratings` unter `<Bewertungs-ID>:<Autor>`, sodass gleichzeitige
  Stimmen sich nicht überschreiben. Kopierte Bewertungen erhalten eine neue ID. Die Exporte zeigen die Zahlen
  (`👍 3 · 👎 1`, PDF `+3 · −1`). HTML-Export und `setHTML` übernehmen die Stimmen. Der Browser zählt die Stimmen, nicht
  der Server.
- Inhaltsverzeichnis: Seitenleiste am linken Rand (Umschalter „H“ rechts in der Werkzeugleiste, je Browser gemerkt, auf
  schmalen Bildschirmen über dem Text) und als Block im Text über „Ins Pad einfügen“. Beide aktualisieren sich live. Der
  Block wird exportiert als verlinkte Liste (HTML, Überschriften erhalten `id="abschnitt-N"`), Liste (Markdown, Text)
  und Typst-Gliederung mit Seitenzahlen (PDF).

### Geändert

- Der Knopf für Aufgabenlisten nutzt wie die anderen Knöpfe die Symbolschrift statt des Zeichens ☑.

## [0.8.2] - 2026-10-26

### Behoben

- Die Projektionsansicht einer Ideensammlung zeigt den QR-Code auch in einem frischen Browser: Der Beitrittslink hängt
  jetzt vom geöffneten Link ab, nicht von einem vorhandenen Cookie.
- Startseite ohne Hintergrundbild: Die Vorlagenkacheln bleiben auf breiten Bildschirmen innerhalb des Eingabefelds.

## [0.8.1] - 2026-10-26

### Geändert

- Logo ohne Rot: Die Sprechblase und ihr Schwanz sind beide Hausblau (Favicon, Kopfzeile, README).

## [0.8.0] - 2026-10-26

### Hinzugefügt

- Einstellungen zum Erscheinungsbild für Admins unter `/admin/erscheinungsbild` (Theme `hsd`): Name und Untertitel in
  der Kopfzeile, Institutionsname, Logo (PNG, JPEG, WebP oder skriptfreies SVG), Hintergrund der Startseite mit
  Nachweis, Akzent und drei Hausfarben. Linien und Tönungen für den hellen und dunklen Modus werden mit
  WCAG-Kontrastprüfungen abgeleitet oder von Hand gesetzt. Die Seite warnt vor schwachen Kontrasten. Gilt für
  Startseite, Hilfe, Editor, Ideensammlung, Projektionsansicht und PDF-Export. Jederzeit auf die Serverstandards
  zurücksetzbar.
- Admins sind Adressen aus `NEXTPAD_ADMINS` (YunoHost: Konfigurationspanel) oder Moodle-Administratoren, die sich per
  LTI anmelden.

### Geändert

- Das NextPad-Zeichen erscheint in der Kopfzeile nur, wenn kein Institutionslogo gesetzt ist. Ohne Logo führen Zeichen
  und Name zur Startseite.
- Der Editor (Theme `hsd`) nimmt den Akzent aus einer Variablen statt aus einem festen Rot.

## [0.7.0] - 2026-10-26

### Hinzugefügt

- Logo: eine gefüllte Sprechblase in Hausblau mit rotem Schwanz (blau seit 0.8.1), darin eine Textzeile und ein Cursor.
  Es dient als Favicon (SVG, 32-px-PNG, Apple Touch Icon), steht vor dem Namen in der Seitenkopfzeile und in der
  Projektionsansicht. Die README-Dateien zeigen es als Wortzeichen (`docs/bilder/`).

## [0.6.1] - 2026-10-26

### Geändert

- Der Editor (Theme `hsd`) folgt dem weicheren Entwurf: Aktives Werkzeug und Teilnehmerzahl als hausblaue Tönung mit
  Unterstreichung statt Schwarz, Bedienelemente mit 4 px Radius, Zeitleistenknöpfe mit Umriss.
- Startseite: Flächen über dem Foto zu 94 % deckend statt 88 %. Gemessen an der gerenderten Seite
  (`web/test/transparenz.mjs`, Text gegen den ungünstigsten Hintergrundpixel) erreicht jeder Text mindestens 7,4:1 im
  hellen und 7,6:1 im dunklen Modus (vorher 6,4:1).
- Ideensammlung: Der Nur-Lese-Link entfällt (die Projektionsansicht deckt ihn ab). „Link zum Mitmachen kopieren“ ist ein
  Knopf mit kurzer Erklärung wie „Leinwand öffnen“. Die Kopfzeile lautet „Ideensammlung · Bearbeitungsansicht“. Die
  Frage wird über einen Stift neben der Überschrift bearbeitet.

### Behoben

- Der Schreibbereich des Editors hat einen zugänglichen Namen („Text des Pads“). Screenreader sagten vorher nur
  „Textfeld“.

## [0.6.0] - 2026-10-26

### Hinzugefügt

- Ideensammlung: Projektionsansicht (`/p/<id>/leinwand`) mit den beliebtesten offenen Beiträgen in großer Schrift, live,
  und einem QR-Code zum Beitreten (nur freie Sammlungen).

### Geändert

- Das Design wurde innerhalb des Corporate Designs weicher gemacht und stets aus den Hausfarben abgeleitet: Blau, Grün
  und Gelb als Tönungen (12 %, Gelb 30 %) für Flächen und auf 70 % abgedunkelt für Linien (mindestens 3:1, WCAG 1.4.11).
  Im dunklen Modus sind es die Hausfarben selbst. Schwarz nur für die Hauptaktion. Bedienelemente erhalten 4 px Radius,
  Flächen bleiben eckig. Kacheln der Startseite tragen ein getöntes Symbol.
- Ideensammlung: Sortierung als Reiter. Eine abgegebene Stimme erscheint in Hausblau. Neue Beiträge blinken gelb (bei
  reduzierter Bewegung eine statische Markierung). Erledigte Beiträge zeigen ein grünes Häkchen und das Wort „erledigt“.
  Moderation als Symbolknöpfe. Die Frage wird über einen Stift neben der Überschrift bearbeitet.

## [0.5.0] - 2026-10-26

### Hinzugefügt

- Ideensammlung als Moodle-Aktivität: Ein „Externes Werkzeug“ (LTI 1.3) mit dem eigenen Parameter `typ=ideen` (oder der
  Werkzeug-URL `…/lti/ideen`) öffnet für jede Aktivität eine eigene Sammlung. Nur wer sie aus Moodle startet, kommt
  hinein (Gruppensitzung wie bei Etherpad-Gruppen-Pads, funktioniert auch eingebettet). Lehrende moderieren, der
  Aktivitätsname wird zur Frage (`web/test/ltitest.mjs`).

### Geändert

- Ideensammlung: Der Leertext passt zur Situation (Kurs, alles erledigt).

## [0.4.0] - 2026-10-26

### Hinzugefügt

- Ideensammlung (Kachel „Ideensammlung“ auf der Startseite, nach dem Vorbild von liveask): Alle posten Ideen oder Fragen
  ohne Namen und stimmen ab. Eine Stimme je Person und Beitrag, vom Server geprüft. Wer die Sammlung erstellt hat, setzt
  die Frage, markiert Beiträge als erledigt oder blendet sie aus. Änderungen erreichen alle offenen Seiten live
  (Server-Sent Events). Nur-Lese-Link für den Projektor, Export als Markdown, Text oder CSV (`web/test/ideentest.mjs`,
  `web/test/ideen-a11y.mjs`).

### Geändert

- Startseite: Die Kachel „Leeres Pad“ entfällt (das Öffnen eines neuen Namens erstellt bereits ein Pad). Die Textvorlage
  „Ideensammlung“ wird durch die Ideensammlung ersetzt, alte Links führen dorthin. Am Desktop stehen drei Kacheln je
  Reihe.

## [0.3.3] - 2026-10-26

### Geändert

- Startseite (Theme `hsd`, Desktop): Das Eingabefeld ist so breit wie die Fläche darunter.

## [0.3.2] - 2026-10-26

### Geändert

- Startseite (Theme `hsd`, Desktop): Das Foto reicht jetzt bis zur Fußzeile. Anmeldung, zuletzt geöffnete Pads und der
  Hinweis sitzen auf einer eigenen durchscheinenden Fläche, ausgerichtet am Eingabefeld.

### Behoben

- Eine ausgeblendete Liste „Zuletzt geöffnet“ hinterlässt keine leere Lücke mehr über der Anmeldung.

## [0.3.1] - 2026-10-26

### Geändert

- Es bleibt nur der Name `nextpad`: Einstellungen müssen das Präfix `NEXTPAD_*` nutzen, die Datenbankdatei heißt
  `nextpad.sqlite`, die Cookies heißen `nextpad_*`.

### Behoben

- Das Öffnen eines Pads leert die Liste der zuletzt geöffneten Pads nicht mehr (eingeführt in 0.3.0).

## [0.3.0] - 2026-10-26

### Geändert

- Der technische Name ist jetzt durchgehend `nextpad`: Programm und Crate, Einstellungen `NEXTPAD_*`, Datenbankdatei
  `nextpad.sqlite`, Cookies `nextpad_login`, `nextpad_author`, `nextpad_lti`, Statusname, Browserobjekt
  `window.nextpad`.

### Hinzugefügt

- Hilfeseite: Abschnitt „Über NextPad“ mit Autor und Link zum Quellcode.
- READMEs: Abschnitt dazu, warum Rust, einschließlich der Angriffsfläche.
- CI führt `cargo audit` aus. Hinweise, die von NextPad aus nicht erreichbar sind, stehen in `server/.cargo/audit.toml`.
- `#![forbid(unsafe_code)]` für den Server.

## [0.2.12] - 2026-10-26

### Hinzugefügt

- CI-Workflow für GitHub (`.github/workflows/ci.yml`): Build, Tests und clippy des Servers.

### Geändert

- Beispieladressen in der Dokumentation und im Konfigurationspanel nutzen den Dokumentationsbereich `192.0.2.0/24`. Die
  LTI-Beispielplattform heißt `test-moodle`.
- `web/test/markdowntest.mjs` erstellt eine eigene Gruppe und ein eigenes Pad und braucht keine Fixture-Datei mehr.
- Der Betreibername (`NEXTPAD_SITE_NAME`) ist standardmäßig leer. Ohne ihn zeigt die Fußzeile nur „NextPad“. Vorher war
  der Betreiber auf den schlichten Start- und Infoseiten fest eingetragen.
- Binaries für die YunoHost-App stammen aus den GitHub-Releases.

### Behoben

- Das Label des Container-Images nennt die Lizenz jetzt richtig als EUPL-1.2 (vorher Apache-2.0).

## [0.2.11] - 2026-10-25

### Hinzugefügt

- Dunkler Modus im Pad: Umschalter in der Werkzeugleiste (◐), die Wahl bleibt im Browser erhalten. Ohne Wahl folgt das
  Pad der Geräteeinstellung. Funktioniert für beide Themes. Text auf Autorenfarben bleibt dunkel
  (`web/test/darktest.mjs`, axe-Farbkontrast ohne Befund).

## [0.2.10] - 2026-10-25

### Geändert

- „Leeres Pad oder Vorlage“ ist standardmäßig geöffnet.
- Das Abmelden ist leichter zu finden: ein richtiger Knopf auf der Startseite („Über Moodle angemeldet als …“), ein
  Abmeldeknopf im Pad unter „Teilnehmende“ und `GET /logout` zeigt statt 405 eine kurze Seite mit einem Abmeldeknopf
  (`web/test/logouttest.mjs`).

## [0.2.9] - 2026-10-25

### Geändert

- „Neues Pad“ wanderte als einklappbarer Abschnitt („Leeres Pad oder Vorlage“, natives `details`/`summary`, funktioniert
  ohne JavaScript) in das Eingabefeld und ist standardmäßig geschlossen. So zeigt die Startseite zuerst die
  Hauptaufgabe. Darin kompakte Kacheln, ab 480 px zwei Spalten.

## [0.2.8] - 2026-10-25

### Geändert

- Größeres Foto: 200 px auf Handys, 300 px auf Tablets. Auf breiten Bildschirmen sitzt das Eingabefeld ganz auf dem
  Foto, das mit dem Feld wächst. Das Eingabefeld ist über dem Foto leicht durchscheinend (88 %). Weniger Schwarz: Nur
  die Hauptaktion bleibt schwarz, „Leeres Pad“ und die Moodle-Anmeldung erhalten dünne graue Rahmen.

## [0.2.7] - 2026-10-25

### Geändert

- Startseite zuerst für Handys: ein schlankes Fotoband (112 bis 200 px), das vom Eingabefeld überlappt wird, sodass die
  Hauptaktion auch bei 320 × 640 im ersten Bildschirm steht. Ein Knopf „Öffnen oder anlegen“ mit einem Satz dazu, was
  passiert, der Zugangshinweis („Kein Passwortschutz …“) direkt unter dem Feld. Titel in Arial Bold, Satzschreibung. Die
  Anmeldung über Moodle als zweiter Knopf über den Vorlagen. „Neues Pad“ als Liste mit Symbol, Name, Kurzbeschreibung
  und Pfeil auf Handys, fünf Karten auf breiten Bildschirmen. Feld und Knopf auf Handys untereinander, kleineres Logo in
  der Kopfzeile. Schriftgrößen in rem, damit sie der Schriftgröße des Browsers folgen.

## [0.2.6] - 2026-10-25

### Geändert

- Startseite reduziert: ein Fotoband mit einer einzigen deckenden Fläche (Titel, Padname, Öffnen) als Hauptaufgabe.
  Darunter auf einer ruhigen Fläche eine Reihe von fünf Kacheln zum Erstellen eines Pads (nur Namen), die Liste der
  zuletzt geöffneten Pads ohne Rahmen, die Anmeldung über Moodle als ein Satz und ein kurzer Hinweis über der Fußzeile
  statt des Kastens „Gut zu wissen“. Fließtext 17 px, Hinweise etwa halb so lang, Kopfzeile an der Inhaltsspalte
  ausgerichtet.

## [0.2.5] - 2026-10-25

### Geändert

- Die geteilte Startseite aus 0.2.4 wurde zurückgenommen: Kopfzeile, Foto hinter den Flächen und Fußzeile sind wie in
  0.2.3 zurück. Mit einem Hintergrundfoto sind die Flächen jetzt leicht durchscheinend (88 % Deckkraft). Sekundärtext
  behält im ungünstigsten Fall mindestens 6,3:1 Kontrast.

## [0.2.4] - 2026-10-25

### Geändert

- Startseite auf breiten Bildschirmen (ab 1000 px) mit Hintergrundfoto: geteiltes Layout wie die Moodle-Anmeldeseite
  (Boost-Theme, z. B. ZBIW). Das Foto füllt die linke Seite für sich, die Bedienelemente sitzen auf einer ruhigen Fläche
  rechts, Kopf- und Fußzeile gehören zur rechten Spalte. Schmalere Bildschirme behalten das bisherige Layout.

## [0.2.3] - 2026-10-25

### Hinzugefügt

- Aufgabenlisten zum Abhaken: Markdown `- [ ]` / `- [x]` beim Tippen und Einfügen, Knopf in der Werkzeugleiste, Abgleich
  des Häkchenstands. Export nach HTML (Checkboxen), Markdown, Text und PDF. Bleibt über `getHTML` → `setHTML` erhalten
  (Moodle-Kurssicherung und -Wiederherstellung) (`web/test/tasklist.mjs`).

### Geändert

- Eingehende Änderungen von anderen werden höchstens einmal je Frame angewendet, mit längerem Abstand, wenn das Anwenden
  aufwendig wird (bis zu 250 ms). Bei 100 Personen, die in denselben Absatz tippen, erscheint fremde Eingabe jetzt nach
  etwa 170 ms statt nach mehreren Sekunden (`web/src/yjs-batch.js`, auch vom Zeichenbrett genutzt).

## [0.2.2] - 2026-10-25

### Hinzugefügt

- Lasttest mit 100 Personen auf einem Pad (400 Eingaben/s): Median etwa 50 ms, p99 unter 80 ms. Fußzeile ausgerichtet
  (`web/test/belastung.mjs`, `belastung-leicht.mjs`, `browser-unter-last.mjs`).

## [0.2.1] - 2026-10-25

### Hinzugefügt

- Rückmeldung beim Tippen, seitliche Sicherheitsabstände, Hinweisbox, Pfeile bei „Zuletzt geöffnet“. Paketquelle Gitea.

## [0.2.0] - 2026-10-24

### Hinzugefügt

- Umbenannt in NextPad, Adresse `/np`. Schreib-Thread für SQLite und Verdichtung des Update-Logs. Typst-Cache begrenzt.
- Zeichenbrett-Prototyp über Excalidraw, Profilbilder aus Moodle, PDF-Satz mit Typst, freie Pads mit Besitz und
  Aufbewahrung, LTI-1.3-Anmeldung, umschaltbares Erscheinungsbild.

### Geändert

- Pilot auf eine YunoHost-App umgestellt (`packaging/nextpad_ynh`).
