# Wie Klondike den Hof mit der Expedition verbindet

**Untersucht wurde Klondike 2.155.1, Build 715**, aus dem lokal bereitgestellten Ordner `inspiration`. Das Spiel verknüpft drei Orte der Entscheidung. Auf dem Hof bereitet man Waren vor, an der Auftragstafel wählt man deren Verwendung und auf der Karte entscheidet man, welche Reise sich lohnt. Die entscheidende Hilfe erscheint dort, wo die nächste Handlung möglich ist. So kann dieselbe Figur beim Rezept eine fehlende Zutat suchen, auf dem Feld die Ernte erkennen und auf der Karte das nächste Ziel finden.

**Die stärkste gestalterische Gemeinsamkeit ist die Trennung von Logik und Bild.** Ein überschaubares Geländeraster trägt Tausende versetzte Bildteile. Ein Gebäude besitzt mehrere Zustände und eigene Punkte für Arbeiter und Hinweise. Eine Aufgabe hat getrennte Darstellungen für Fortschritt, Hilfe, Abschluss und Abholung. Wer daran anknüpft, sollte für jede Tätigkeit erst diese Zustände und dann ihre Bilder festlegen.

| Frage | Befund | Belastbarkeit |
| --- | --- | --- |
| Wie entsteht der Blick auf die Welt? | Zwei Projektionsrichtungen mit Steigung ±0,5 und dazu passende Kachelpositionen. | Unabhängig in Shadern und Karte belegt |
| Ist alles dreidimensional? | Kacheln, Sprites, Spine-Bildteile und 3D-Modelle kommen gemeinsam vor. | Durch konkrete Szenenverweise belegt |
| Was passiert beim Tippen? | Native Kontakte haben IDs. Zu Bildern existieren Masken und ein Shader zur Objektauswahl. | Erfassung und Ressourcen belegt, genaue Priorität bei Überdeckung offen |
| Wie lernt man die Abläufe? | Hand, Hervorhebung, Dialog, Zielhilfe und getrennte Abschlusszustände sind vorgesehen. | Layouts und Aktionen belegt, Reihenfolge offen |
| Was begrenzt das Tempo? | Bestände, Arbeiter, Warteschlangen, Zeit, Energie und örtliche Voraussetzungen. | Dialoge und Layouts belegt, aktuelle Zahlen weitgehend offen |

## Material und Grenzen

Die Auswertung erfolgte statisch am App-Paket. Ich habe das Original weder gestartet noch mit einem Konto verbunden. Ausgewertet wurden die Paketmetadaten, die lesbaren Ressourcen und ausgewählte ARM64-Methoden für Anzeige und Eingabe. Ein Teil der ausführbaren Datei ist als verschlüsselt markiert. Er blieb unangetastet. Es wurde kein Schutz umgangen und kein vollständiger Quellcode rekonstruiert. Die Anwendung hat eine Erweiterung für Hintergrundinhalte und Methoden zum Übernehmen nachgeladener Dateien. Das Paket ist deshalb keine zuverlässige Gesamtliste aller verfügbaren Regionen, Events oder aktuellen Regeln.

- Der relative Ausgangspunkt ist `inspiration/Klondike.app/WrappedBundle/`. Er zeigt auf das innere App-Paket. `Info.plist` nennt iPhoneOS, Telefon und Tablet, beide Querformate, Vollbild und die Mindestversion 18.0. Der Mach-O-Build-Eintrag nennt separat 15.0 und SDK 27.1. Die Angaben betreffen verschiedene Ebenen des Pakets.
- `bundle.zip` belegt 111.708.872 Byte. Seine SHA-256-Prüfsumme ist `81d3f7f185b553b69a3bcb40a5fd96f9ca865f0b0002c6afd45f1b625715b55a`. Die 13.581 Dateien belegen entpackt 123.802.518 Byte. 19.351 eindeutige Schlüssel aus `desc.txt` zeigen auf 13.543 Dateien. Alle Ziele existieren. 37 Audiodateien und das Inhaltsverzeichnis selbst liegen außerhalb dieser Zuordnung. Kein Tonmaterial wurde übernommen.
- Die Zählung nach **logischen Namen** ergibt unter anderem 1.167 Ansichten, 580 Aktionen, 99 Dialoge, 873 Kompositionen, 1.251 Kartenobjekte, 1.288 Sprites, 325 Partikelsysteme und 37 Materialien. Mehrere Schlüssel können dieselbe Datei bezeichnen. Die Zahl der Ansichten entspricht deshalb keiner Zahl sichtbarer Menüs.
- In den folgenden Abschnitten bedeuten Verweise wie `view:hud` den Schlüssel im Inhaltsverzeichnis. Feldnamen, Dateilängen und zugeordnete Texte sind direkt prüfbar. Die Bedeutungen unbeschrifteter Binärfelder sind aus wiederkehrenden Mustern und Gegenproben erschlossen. Spielzeiten, Belohnungen und Freischaltbedingungen werden nur dort konkret angegeben, wo das Paket sie selbst nennt.

## Spielablauf und Fortschritt

Die lokale Fassung verbindet drei Aufgaben. Auf der Heimatstation wachsen Pflanzen und entstehen Waren. Bestellungen geben den Waren einen Zweck. Auf Expeditionen öffnen erledigte Aufgaben und entfernte Hindernisse den nächsten Weg. **Das wichtigste Bindeglied ist die Hilfe am konkreten Ziel.** Eine Aufgabe kann auf den benötigten Gegenstand, eine Menge und einen Ort verweisen. Die Oberfläche unterscheidet dabei, ob etwas fehlt, der falsche Ort gewählt wurde oder zuerst eine andere Aufgabe zu erledigen ist.

Diese Lesart stützt sich auf die mitgelieferten Oberflächen, Szenenobjekte und Dialoge in `inspiration/Klondike.app/WrappedBundle/bundle.zip`. Die Namen wie `view:craft` sind Schlüssel aus `desc.txt`. Achtstellige Hexzahlen bezeichnen einzelne Texte in `lockit_de_offline`. Die deutsche und englische Tabelle enthalten dieselben 433 Kennungen. Beide ließen sich bis zum Dateiende vollständig lesen. Ein Dialog mit zugeordnetem Text belegt einen vorgesehenen Ablauf. Ein grafischer Platzhalter belegt zunächst nur, was die Oberfläche darstellen kann. Welche Variante diese Installation zur Laufzeit auswählt, bleibt offen.

### Einstieg und Führung

- **Zeigen und antippen.** `view:v_tutorial_hand` kombiniert eine Hand mit `action:tap_circle`. `view:tutorial_skip_frame` enthält Abdunkeln, Aufhellen, gepulste Hervorhebung und den Text zum Weitertippen (`35e79a6b`). Für das Überspringen der Einführung und eines Dialogs gibt es getrennte Bedienelemente in `view:v_tutorial_skip` und `view:npc_dialog_balloon`.
- **Erklären.** Der Dialog hat links und rechts Figurenplätze, Namen, Text und Animationen für den aktiven und inaktiven Sprecher. `view:tutorial_character_balloon_1` bietet unterschiedlich große und ausgerichtete Sprechblasen. Das erlaubt, die betroffene Stelle sichtbar zu lassen.
- **Eine Veränderung vorführen.** `comp:b_raccoon_ftue_2` verbindet die Zustände 2 und 3 über eine eigene Übergangsanimation. Außerdem gibt es einen Tutorial-Eisblock, eine Windmühle und eine Eingangsflagge (`comp:t_ice_block_3_tutor`, `skel:windmill_ftue_spine`, `skel:flag_entrance_ftue_spine`). Daraus ergibt sich keine gesicherte Reihenfolge der ersten Spielzüge.

### Was eine Aufgabe dem Spieler zeigt

Die normale und die erzählerische Einzelaufgabe (`view:v_quest_item_single` und `view:v_quest_item_single_story`) enthalten Gegenstandsbild, Mengenzähler, Beschreibung, Ort, Hilfe, Belohnung und einen eigenen Zustand für den Abschluss. Die Lupe hat einen Anker für die Hilfe. Für die fertige Aufgabe gibt es Haken und Abholknopf (`b_take_prize`, `95bd9829`). Der Ablauf lässt sich als **Ziel ansehen → Hilfe nutzen → Fortschritt prüfen → Belohnung abholen** lesen. Der Text belegt keine automatische Wegeführung.

| Situation | Vorgesehene Reaktion | Beleg |
| --- | --- | --- |
| Eine Voraussetzung ist offen | Auf die benötigte Aufgabe verweisen und „Zeigen!“ anbieten | `dialog:item_locked_quest`, `4ed50d90`, `172fffde` |
| Ein Gegenstand fehlt | Den benötigten Gegenstand im Hinweis einsetzen | `dialog:no_quest_item`, `0d90fd20` |
| Aufgabe am falschen Ort | Ortsabhängigkeit erklären | `dialog:no_quest_item_on_island`, `acf1ffa4` |
| Alle Ortsaufgaben erledigt | Zum Aufbruch auffordern und das Ziel zeigen | `dialog:location_end`, `fad490b9`, `ab4ee34b` |

`view:v_quest_page` bündelt mehrere Aufgaben und Preise, zusätzlich einen Bonus mit eigenem Timer. `view:quests_with_menu` gruppiert nach Orten und hält eine Meilensteintruhe vor. `view:daily_tasks` zeigt den Fortschritt einzelner Aufgaben, eine gemeinsame Geschenkleiste, einen Zähler und die nächste Aktualisierung. In `view:tasks_board` haben Tages- und Wochenaufgaben getrennte Timer. Die Uhrzeit des Wechsels ist daraus nicht ersichtlich.

### Feld, Stall und Werkstatt

| Tätigkeit | Was die lokalen Daten zeigen | Was offenbleibt |
| --- | --- | --- |
| Säen | `view:balloon_plant_seed` hat fünf Auswahlplätze. `view:v_plant` kann eine Sperre anzeigen. `view:balloon_plant_cost` nennt Bestand, Kosten, Dauer und Stufe. | Anzahl der anfangs freigeschalteten Sorten, Preise und Wachstumsdauer |
| Wachsen und ernten | Für Weizen, Bohnen, Mais, Gras und Erdbeeren gibt es je vier nummerierte Darstellungen in `comp:c_wheat`, `comp:c_bean`, `comp:c_corn`, `comp:c_grass` und `comp:c_strawberry`. Andere Varianten wie `comp:c_main_wheat` enthalten drei. Korb und Sichel mit Richtungspfeilen stehen in `view:balloon_anim_plant_gather`, Dünger und Uhr in `view:balloon_anim_plant_skip`. | Die Zahl der Abbildungen bestimmt weder die Reifezeit noch den Ertrag. |
| Tiere versorgen | `comp:b_main_chicken_coop` enthält sechs Nestpositionen in einem Raster von drei mal zwei. `view:balloon_anim_poultry_house` hat Felder für Futtersuche (`ab3e636e`), Timer, Ergebnis und fehlende Vögel. `dialog:animals_limit` warnt vor zu vielen zu fütternden Tieren (`069decce`). | Tiere pro Stall, Eier pro Nest und Futterverbrauch |
| Verarbeiten | `view:craft` kombiniert Rezeptwechsel per Wischgeste, Stufenbedingung, Lagerbestand, Zutaten, Arbeiter, Dauer und Produktionsplätze. `view:v_ingredient` hat Menge und Hilfe. `view:v_active_slot` zeigt Ergebniszahl, Arbeiterbedarf und Uhr. | Rezeptmengen, Zahl freier Plätze und tatsächliche Produktionszeit |
| Bauen und ausbauen | `view:build` führt Baustufe, Material, Erfahrung und Münzen. `view:build_upgrade` stellt Verbesserungen und benötigte Gegenstände gegenüber. `comp:b_bakery_spine` und `comp:b_milkman_spine` verbinden mehrere Gebäudezustände mit Arbeiterposition und Betriebsanimation. | Kosten je Ausbaustufe, Produktionszuwachs und Freischaltlevel |

Die Rückmeldungen unterscheiden ein erreichtes Pflanzlimit (`1c1f1477`), fehlende Zutaten (`f4c770b9`), eine volle Warteschlange (`06fbe2ad`), das Fabriklimit (`a81da4b1`), zu wenige Arbeiter (`4738b174`) und laufende Produktion (`2c33e608`). `view:balloon_workers_upgrade` trennt freie und gesamte Belegschaft. Der Ofen hat einen Kühlzustand (`comp:b_oven_spine`). Ein gesonderter Text warnt vor Überhitzung (`4f648921`). Das Paket belegt keine allgemeine Kühlpflicht für alle Gebäude.

### Aufträge und Lieferungen

**An der Tafel** sind neun beschriftete Positionen in drei versetzten Dreierreihen angelegt. Hinzu kommen Anker für Belohnung und Hinweisblase (`comp:b_main_orders`). Die Karte eines Auftrags hat Zustände für Auswahl, Lieferbereitschaft und Löschung sowie Felder für Münzen und Erfahrung (`view:b_order_item`). Die Detailansicht zeigt die Figur, benötigte Waren, Ausliefern, Löschen und eine Warteanzeige für einen Ersatzauftrag (`view:orders_board`). `view:v_task_order` ergänzt je Posten Menge und Hilfe. Neun Anker sagen nichts darüber aus, wie viele Aufträge beim Start aktiv sind.

**Beim Wagen** sind Beladen und Losschicken getrennte Entscheidungen. Liegen die gewünschten Waren vor, bietet `dialog:wagon_delivery_dialog` beide Aktionen an (`a1e539a7`, `678ff6a1`, `8eedf6e8`). `dialog:wagon_not_full` fragt bei offenen Bestellungen nach (`501a6428`). Für die Wartephase gibt es fünf Vorschaubilder für die nächste Nachfrage in `view:v_adv_wagon`.

**Beim Schiff** führt die Oberfläche die Lieferfrist und die Wartezeit bis zur nächsten Ankunft getrennt. Sie zeigt einzelne Ladekisten mit ausreichend oder fehlender Menge, Boni und künftigen Waren (`view:merchant_ship`, `view:b_order_merchant_ship`). `dialog:merchant_ship_not_full` bietet Ausliefern oder Zurück an (`1f6872b6`, `a25d150e`, `2378d633`). Text `7a383056` nennt einen Bonus für alle erledigten Bestellungen. Seine genaue Zuordnung und Höhe bleiben offen.

### Expeditionen und Zeitregeln

Die Kartenansicht zeigt gepunktete Verbindungen, fünf lokale Positionsplätze, eine Fahne, den Heimatort und Schalter für weitere Gebiete (`view:expedition_map_new_fix.tablet`). Das Layout kann mehrere Seiten darstellen. Ein einzelner Ort zeigt unter anderem Sperre, Ladezustand, Abschluss und Zeit (`view:v_location`, `view:v_location_temporary`). `view:location_statistics_new` bündelt Aufgaben, Gesamtfortschritt und Preise.

Beim Abbauen unterscheiden die Darstellung und die Figur mehrere Aktionen. `view:balloon_action_multi_stage_chop` bietet Varianten für zwei bis fünf Schritte. Für jeden Schritt existieren leere und gefüllte Zustände. `animtree:player_state_machine` unterscheidet unter anderem `toChop`, `toCrack`, `toPlow` und `toSearch`. Axt, Spitzhacke und Schaufel haben dazu passende Animationen. Das sagt noch nichts über die Energiekosten einer einzelnen Aktion aus.

| Auslöser | Folge laut Dialog | Lokal belegte Kennung |
| --- | --- | --- |
| Reise auswählen | Bis zum Aufbruch kann das Ziel geändert werden. | `dialog:confirmation_travel_location_dialog` · `eeb84707` |
| Gesperrten Ort wählen | Ein bestimmtes Level wird verlangt. | `dialog:temporary_location_not_available` · `c2350aab` |
| Bestimmte neue Reise antreten | Ein anderer benannter Ort schließt in **24 Stunden**. Diese Frist gehört zu genau diesem Warnfall. | `dialog:travel_and_close` · `95dad2f2` |
| Zeitlich begrenzten Ort verlassen | Nach Zeitablauf kann das Verlassen die Rückkehr ausschließen. Ein eigener Dialog sieht eine letzte Sammelchance vor. | `dialog:temporary_location_leave_close` · `e1469ad9`, `dialog:temporary_location_last_chance` · `383cd603` |
| Wiederholbaren Ort abschließen | Bei einer Wiederholung beginnt der Ort von vorn. Ein anderer Dialog fordert zuerst den Abschluss eines laufenden Ortes. | `dialog:confirmation_close_location_dialog` · `92ead5e8`, `dialog:restart_location_exist_dialog` · `b94a0484` |

### Was das Tempo bestimmt

Das Profil zeigt Erfahrung und Level. Beim Stufenwechsel kann die Oberfläche Preise und neu verfügbare Dinge getrennt präsentieren (`view:hud_container_player_profile_new`, `view:levelup`). Die Energieanzeige besitzt eigenen Füllstand, Zähler und Timer (`view:hud_container_energy_bar_new`). Die Texte sehen prozentual vergünstigten Abbau (`e57871c0`), eine um Sekunden beschleunigte Energieaufladung (`69928ecb`) und prozentual schnelleres Pflanzenwachstum und Produzieren (`86d829c1`) vor. Für die Beträge stehen Platzhalter. Konkrete Ausgangswerte, Erfahrungsgrenzen, Belohnungsformeln und die vollständige Reihenfolge der Einführung ließen sich hier nicht verifizieren.

Die drei lokalen Zustandsdateien liefern vor allem Hinweise zur Landschaft. `main_new_v2_0_default_state`, `main_new_v2_1_default_state` und `main_new_v5_0_default_state` enthalten jeweils 2.752, 1.772 und 1.617 Einträge mit 171, 125 und 122 unterschiedlichen Namen. Davon beginnen 706, 864 und 801 Einträge mit `d_cloud_`. Diese Summen umfassen zahlreiche dekorative Elemente. Sie eignen sich nicht als Zahl spielbarer Ziele oder als Maß für die Größe des Anfangshofs.

## Bedienung und Bildaufbau

### Die vier Ecken des Hofes

In `view:hud` liegen Level und Erfahrungsbalken links oben, Währungen rechts und die Energiegruppe oben in der Mitte. Links unten stehen Markt und Kleinziel. Rechts unten liegen Heimat, Karte und Lager. Der Satz von Bedienelementen kann sich ändern. Die Datei enthält eigene Gruppen vor und nach einem als neunte Stufe bezeichneten Wechsel sowie eine Variante mit Spielerprofil. Daraus folgt keine gesicherte Freischaltung bei Stufe neun.

Die separat definierten neueren Varianten lassen den Größenunterschied der Hauptaktionen erkennen. Die Werte sind **lokale Layoutmaße** vor der Geräteanpassung. Die Zuordnung wurde an verschachtelten Fenstern geprüft. Beispielsweise liegt in der 2.418 × 1.360 großen Auftragstafel die 1.851 × 1.356 große Inhaltsfläche bei (284, −1). Die linke und rechte Spalte sind mit etwa 1.000 und 693 Einheiten unterschiedlich breit. Links kann man Aufträge vergleichen, rechts bleibt Platz für fehlende Waren und die große Lieferaktion.

| Datei oder Element | Maße Breite × Höhe | Bedeutung für den Spielablauf |
| --- | ---: | --- |
| `view:hud_container_quests_new` / `b_quests` | 88 × 88 | Aufgabe direkt öffnen |
| `view:hud_container_map_new` / `b_map` | 88 × 88 | Ziel wechseln |
| `view:hud_container_market_new` / `b_market` | 75 × 75 | Markt erreichen |
| `view:hud_container_storage_new` / `b_storage` | 75 × 75 | Vorräte prüfen |
| `view:orders_board` / `g_orders` | 1.000 × 961 | Übersicht der Aufträge |
| `view:orders_board` / `v_need_items_board` | 693 × 952 | Einzelauftrag |
| `view:orders_board` / `b_deliver` | 479 × 112 | Breite, gut erreichbare Hauptaktion |
| `view:v_quest_item_single` / `t_count` | 224 × 77 | Menge unter dem Objektbild |
| `view:storage` / `g_items` | 1.895 × 902 | Gemeinsames Raster für wechselnde Kategorien |

**Visuelle Hierarchie.** Die einzeln lesbaren Grafiken `v_quest/hud_bg_small_pannel`, `v_quest_item_single/quest_home_icon` und `hud_container_micro_goals_new/fc_hud_icon_microgoals` zeigen einen hellen Grund, warme braune Ränder, Licht von oben, einen Schatten nach unten und ein deutlich umrissenes Motiv. Buch und Uhr kombinieren Aufgabe und Zeit in einem Symbol. Die Papierfläche der Reiseansicht hat gerollte Ränder. Grün hebt die ausführbare Aktion hervor. Die Sichtprüfung betrifft diese Einzelteile, keine Aufnahme einer laufenden Spielszene.

### Rückmeldung in Bewegung

In `action:windowScaleOpen` folgen auf die wiederholte Kennung `0f 09` Wertepaare von 0,80, 1,02 und 1,00 für beide Achsen. Das Fenster nähert sich seiner Endgröße mit einem kleinen Überschwingen. In `action:windowScaleClose` stehen 1,01 und 0,93. Die vier Abschnitte von `action:questHelper` nennen ausdrücklich `i_icon_help`. Die Skalenfolge ist 1,00 → 1,10 → 0,95 → 1,05 → 1,00. Parallel gibt es eine zweite Folge von 0 über 4, −3 und 2 zurück zu 0. Das passt zu einer kurzen Wackelbewegung. Die Zeitzahlen 200, 150, 150 und 200 würden bei Millisekunden insgesamt 0,7 Sekunden ergeben. Zeitbasis und tatsächliche Laufzeit wurden nicht gemessen.

### Was im nativen Programm erkennbar ist

Die Klassenkette ist `KlondikeViewController → VizorViewController → GLKViewController`. Die zugehörige `IOSGLKView` leitet sich von `GLKView` ab. Der Befund beruht auf Objective-C-Metadaten und einer gezielten Disassemblierung der lesbaren Methoden dieses Builds. Die Zuordnung der Aufrufe wurde über die Selektoren kontrolliert.

- **Zeichnen.** `setupGLOnceIfNeeded` übergibt den Wert 60 an `setPreferredFramesPerSecond:`. Im selben Pfad erhält `EAGLContext` den API-Wert 2. `glkView:drawInRect:` ist der Zeichenaufruf. Die 60 sind eine Anforderung beim Einrichten. Die tatsächliche Bildrate und spätere Anpassungen bleiben offen.
- **Finger.** Die Ansicht hat getrennte Methoden für Beginn, Bewegung, Ende und Abbruch. Sie ordnet Kontakten IDs zu, sortiert Kontakte, bildet eine Liste aktiver Berührungen und gibt die IDs wieder frei. Das ermöglicht stabile Zuordnungen beim Hinzufügen und Abheben eines zweiten Fingers. Daraus lassen sich keine exakten Grenzen für Tippen oder Ziehen ablesen.
- **Bildlauf.** `handleDiscreteScroll:` und `handleContinuousScroll:` rufen dieselbe Methode `emitScrollFromRecognizer:accumulator:step:` auf. Sie benutzen getrennte Speicher für den Restwert und die Schrittweiten 1 und 8.
- **Indirektes Spreizen.** `handleIndirectPinch:` nimmt die Änderung des Maßstabs gegenüber 1, addiert den Rest, setzt den Erkenner auf 1 zurück und zählt Schritte von rund 0,08. Ganze Schritte gehen als Mausradereignis an `onMotionEvent:`, der Rest bleibt während der Geste erhalten. Bei einem isolierten Wert von 1,19 ergeben sich so zwei Schritte und rund 0,03 Rest. Am Gestenende wird der Rest gelöscht. Diese Regel gehört zum indirekten Eingabepfad. Sie belegt weder einen Zoomfaktor von 8 % noch dieselbe Behandlung zweier Finger auf dem Tablet.

### Was einen Treffer ausmacht

Ein Objekt wie `comp:b_bakery_no_shade` verweist auf Zustände, die in `mobj:b_bakery_no_shade_0_0` jeweils einen eigenen Bildteil und Schatten haben. Über `spr:` und `anim_obj:` erreicht man die Bildressource und das gleichnamige `hitmap:anim:`-Gegenstück. Die erste Stufe besitzt eine 224 × 136 große Maske, die nächste 214 × 217. Damit kann sich der auswählbare Umriss mit einem Ausbau ändern. Zusätzlich schreibt `default.pick.frag` eine Objektkennung und wertet die kombinierte Deckkraft von Textur und Eckpunkt gegen eine Schwelle aus. Welche Methode für ein konkretes Objekt Vorrang hat, ist offen.

## Gelände und Kartenaufbau

Im mitgelieferten `bundle.zip` nennt `desc.txt` vier Karten (`tlmp:`) und vier zugehörige Motivkataloge (`tlst:…_decals_set`). Die drei Karten mit `v2` im Namen haben bytegleiche Geländerechtecke. Wie unterschiedlich sie sich bebildern lassen, zeigt der Wechsel von 1.604 auf 2.432 platzierte Motive. Welche Karte beim Start geladen wird, geht aus diesen Daten allein nicht hervor.

| Karte hinter `tlmp:` | Raster | Rechtecke | Platzierungen | Motive | Bildatlanten |
| --- | ---: | ---: | ---: | ---: | ---: |
| `main_new_v2_0` | 248 × 208 | 165 | 1.604 | 133 | 1 |
| `main_new_v2_0_2` | 248 × 208 | 165 | 1.604 | 133 | 1 |
| `main_new_v2_1` | 248 × 208 | 165 | 2.432 | 74 | 3 |
| `main_new_v5_0` | 252 × 208 | 47 | 3.752 | 93 | 3 |

**Gelände.** In `main_new_v5_0` füllen 47 Rechtecke genau 52.416 Rastereinheiten. Auf `main` entfallen 27.812, auf `sand` 20.780, auf `water` 3.120 und auf `road` 704. Die Tabelle am Dateiende definiert auch `void` und `obstacle`. Keines der 47 Rechtecke verwendet diese Typen. Aussagen über die Begehbarkeit einzelner Felder, Brücken oder Gebäude erfordern weitere Daten.

**Bildraster.** Alle 708 Platzierungen von `isometric_green_tiles_0` haben die Maße 256 × 128 in den Koordinaten der Karte. Je 354 liegen auf einem von zwei Teilrastern mit 128 × 64 Abstand, gegeneinander um 64 × 32 versetzt. Der diagonale Schritt beträgt damit 64 nach rechts oder links und 32 nach unten. Die Maße einer Grafik und die Abstände ihrer Platzierungen unterscheiden sich. Einen festen Umrechnungsfaktor zu den Geländeeinheiten oder den Pixeln des Geräts belegt das nicht.

**Ufer und Wiese.** Die 18 Ebenen haben eigene Namen und Stückzahlen. So enthält `берег` (Ufer) 50 Platzierungen. Auf `снег вдоль скал` (Schnee entlang der Felsen) liegen alle 30 weißen Kacheln vom Typ `isometric_white_tiles_24`. Über alle Ebenen hinweg gibt es unter anderem 787 nummerierte Wasserkacheln (`water_00` bis `water_05`, `water_16`, `water_17`), 214 Wellen, 74 Wasserflecken, 59 Sanduferstücke und 26 Steine im Wasser. Das Material `mat:water_tile_material` kommt in drei Blöcken mit unterschiedlichen Parametern vor. Für die Wiese gibt es 783 Platzierungen aus `grass_decor_*` und 120 aus `grass_dec_*`. Manche sitzen auf gebrochenen Koordinaten. Für Farmer Joe’s bietet es sich an, begehbare Flächen und Übergänge klar zu definieren und die sichtbaren Ränder separat mit versetzten Grasbüscheln, Steinen und Wellen zu beleben.

**Nachprüfung.** Je Platzierung steht vor dem Motivnamen die Kennung `78 9f` und im selben Datensatz der Verweis auf den Motivkatalog. In `main_new_v5_0` beginnt der Rechteckblock bei Byte 311.925 (ab null). Die Kennung `8b 92` wiederholt sich alle 22 Bytes. Liest man die folgenden fünf 32-Bit-Zahlen in Big-Endian-Reihenfolge als Typ, Höhe, Breite, x und y, füllen die Rechtecke bei allen vier Karten genau das jeweilige Raster ohne Lücken oder Überschneidungen. Diese Feldbedeutung ist aus den Daten erschlossen.

### Was die Wegsteine über die Karte verraten

Die drei Dateien mit der Endung `_default_state` lassen sich unabhängig vom Bildkatalog gegen das Gelände prüfen. Nach der variabel kodierten Anzahl beginnt jeder Eintrag mit `19 68 06`. Ab Byte 3 und 10 des Eintrags stehen zwei vorzeichenbehaftete 32-Bit-Zahlen in Big-Endian-Reihenfolge. Ab Byte 15 folgt ein Name mit Längenfeld, dann neun Nullbytes. Das Prüfskript liest auf diese Weise alle 6.141 Einträge bis zum jeweiligen Dateiende. Die folgende Deutung verwendet die beiden Zahlen als Anker in der Reihenfolge x und y bei einem Ursprung von (0, 0).

| Gegenprobe im Geländeraster | Befund | Interpretation |
| --- | --- | --- |
| `train_stopper_0` | In allen drei Dateien liegt der Anker (230, 81) im Rechteck `road` ab (228, 32) mit der Größe 8 × 52. | Die Koordinaten passen zu einer über mehrere Varianten stabilen Bahntrasse. |
| `tt_snow*`, `bg_flower*` und `stone_path*` | Von 778 Ankern treffen 740 den Typ `main`. Vertauscht man die Achsen, sind es nur 564. | Die bevorzugte Achsenzuordnung passt besser zu den benannten Motiven. Die Stichprobe belegt keine allgemeine Platzierungsregel. |
| `d_cloud_*` in v5 | 638 der 801 Wolkenanker liegen außerhalb des Rasters, 162 auf Sand und einer auf `main`. | Dekoration reicht weit über das definierte Gelände hinaus. |
| `stone_path_*` in v5 | 58 von 59 Ankern liegen auf `main`, einer auf `water`, keiner auf `road`. | Die sichtbaren Wegsteine eignen sich nicht als Maske für die Wegfindung. Ein Anker sagt nichts über die gesamte Bildfläche aus. |

Für Farmer Joe’s ist das vor allem an der Brücke nützlich. Der Fluss sperrt den Weg außerhalb des Übergangs. Die Bretter können über das Ufer hinausragen und die Wege dürfen ausfransen. Ob Joe den Übergang erreicht, lässt sich an der Route von beiden Ufern prüfen, unabhängig vom Aussehen der Bretter.

## Grafik und Animation

**Der Hof verbindet eine rautenförmige Karte mit beweglichen 2D-Teilen und echten 3D-Figuren.** Das lässt sich an zusammengehörigen Ressourcen zeigen. So referenziert `mobj:t_paul_rescue_scene_3d_1` drei 3D-Figuren, ihre eigenen Hilfsanimationen und dreimal den Schatten-Sprite `spr:player_shadow_new`. Für dieselbe Figur gibt es je nach Rolle verschiedene Darstellungen, etwa `mobj:3d_kate` und `mobj:kate_npc_new_spine`.

### Karte und Blickwinkel

- Der isometrische Zweig von `particle.vert` und `particle.transform.vert` bildet die beiden Bodenachsen auf die Richtungen (1, −0,5) und (1, 0,5) ab. `background.vert` setzt im entsprechenden Modus ebenfalls die Steigung 0,5. Das ergibt **Rauten im Verhältnis 2:1** mit Kanten bei ±26,565° zur Waagerechten.
- In `tlmp:main_new_v5_0` liegen alle 708 Einträge für `isometric_green_tiles_0` in zwei um (64, 32) versetzten Rastern. Die ersten beiden Positionen sind (2448, −1072) und (2384, −1040). Dazwischen liegen zahlreiche frei positionierte Grasbüschel, etwa 261 Einträge für `grass_decor_05`. Die zugehörigen drei Bildatlanten unter `main_new_v5_0_decals_set/` messen 1964 × 2048, 984 × 504 und 2046 × 1053 Pixel.
- Das Raster belegt die Bildgeometrie. Bei einer orthografischen Kamera über einem quadratischen Raster entsprechen ihr 45° Drehung und 30° Höhe über dem Horizont. Das ist eine mögliche Umsetzung. Die 52 glTF-Dateien enthalten keine Kamera. Zoomgrenzen, Sortierung bei Überdeckung und die aktive Kartenversion bleiben offen.

### Gebäude und Tiere

`comp:b_bakery_spine` verknüpft drei Gebäudeteile, das animierte Objekt `mobj:b_bakery_spine`, Fundamentteile und die Anker `balloon` und `worker_point`. In 778 von 873 Kompositionen steht der erste Anker, in 44 der zweite. `mobj:b_bakery_no_shade_3_0` führt Grafik und Schatten separat. Dadurch können Hinweise einem Objekt folgen und einzelne Teile animiert werden.

Alle 90 Spine-Dateien tragen Version 3.8.99. Die Exportdaten nennen 49-mal 60 und 41-mal 30 Bilder pro Sekunde. Das betrifft die Animationsdateien. Die tatsächliche Bildrate der App wurde nicht gemessen.

| Skelett | Knochen | Slots für Bildteile | Atlas in Pixeln | Beispiele für Animationen |
| --- | ---: | ---: | ---: | --- |
| `skel:chicken_spine_1` | 46 | 23 | 324 × 324 | `idle1`, `idle12`, `walk_up`, `walk_down` |
| `skel:cow_spine` | 31 | 44 | 492 × 492 | `idle_bites`, `stand`, `walk_up`, `walk_down` |
| `skel:b_bakery_spine` | 45 | 18 | 800 × 800 | `work_anim` |

### Figuren und Bewegungsrhythmus

Die 52 glTF-2.0-Dateien aus FBX2glTF v0.12.9 teilen sich in neun Modelle und 43 einzelne Bewegungsclips. Die fünf Menschen haben je 3958 bis 5373 Dreiecke, eine 256 × 256 Pixel große Farbtextur und getrennte Netze für Körper und Hände oder Arme. Axt, Spitzhacke, Schaufel und Kiste haben eigene Modelle und synchronisierbare Clips. `mobj:3d_dull_echo_2_npc` verbindet etwa `walk_with_box` mit `res3d:box_walk`.

Die Eingabezeiten der 5136 glTF-Animationsspuren liegen auf einem 1/30-Sekunden-Raster mit linearer Interpolation. Die fünf Gehclips dauern jeweils 1,067 s, Stehen 4 s, die längeren Ruhebewegungen 7,13 bis 12,67 s. Hacken dauert 1 bis 1,033 s. Diese **Cliplängen** können von der sichtbaren Dauer abweichen. In `animtree:player_state_machine` steht bei `walk` der Wert 1,6 und bei `toWalk` aus dem Stand 0,15. Als Geschwindigkeitsfaktor gelesen ergäbe 1,6 einen Gehzyklus von 0,667 s. Die genaue Bedeutung der Übergangswerte bleibt unbestätigt.

### Licht, Wasser und Rückmeldung

- Alle neun `obj3d:`-Einträge referenzieren `mat:animated_lighted_light_control_diffuse`. Das Material enthält `diffuseContribution` 0,7 und `lightContribution` 0,4. `default3d.vert` mischt pro Punkt bis zu vier Gelenktransformationen. Die Werte sind Materialparameter und keine gemessenen Helligkeitsanteile.
- `water_distortion.vert` und `.frag` kombinieren zeitabhängige Verzerrung, kamerabhängige Reflexe und einen Alphafilter. Bei den drei Verweisen auf `mat:water_tile_material` in `tlmp:main_new_v5_0` stehen unter `power/speed/scale` einmal 50 / 0,11 / 100 und zweimal 12 / 0,09 / 100. Die Byte-Offsets der Verweise sind 557, 68 781 und 201 040.
- Unter 325 Partikelsystemen kombiniert `particle:fx_waterfall_universal` Lichtflecken, Glanzlinien und Gischt. `particle:fx_b_order_item_get` enthält sechs benannte Komponenten für Funken, Sterne und Aufblitzen. Genaue Emissionsraten und Lebensdauern lassen sich aus den unbeschrifteten Binärwerten nicht sicher ableiten.

### Dateiformate und Auswahl

Von 4.999 Dateien mit der Endung `.png` tragen 4.871 einen KTX2-Kopf und den Vermerk `Basis Universal 2.10`. 128 sind PNGs. Alle 1.382 logischen `hitmap:`-Verweise führen zu insgesamt 1.256 verschiedenen `MASK`-Dateien mit passenden Bildmaßen. Die Endung ist damit nur ein Teil der Formatbeschreibung. Die 69 benannten Shaderressourcen verteilen sich auf 18 Vertex- und 51 Fragmentshader.

## Was davon in Farmer Joe’s passt

| Priorität | Beobachtung | Anwendung und überprüfbares Ergebnis |
| --- | --- | --- |
| 1. Orientierung | Regelmäßige Rauten, unregelmäßige Ränder, getrennte Hinweise | Joes Welt bleibt in 3D. Zwei gleich lange Bodenachsen ergeben dieselbe Bildsteigung von ±0,5. Brücke, Hof und Mühle sind gemeinsam zu sehen. Nach einem Zoom bleibt der angetippte Bodenpunkt unter dem Finger. |
| 2. Klare nächste Handlung | Aufgabenziel, Hilfe, Abschluss und Abholung erscheinen getrennt. | Das Buch zählt fünf Funde und zeigt eine Lupe beim nächsten Ziel. Frühere Funde bleiben gültig. Ein grüner Haken löst einmal das Hoffest aus. Fest, fünf Funde und zwölf Münzen sind eigene Spielentscheidungen. |
| 3. Kurze Wege | Direkte Karte, Lager und Markt, Hinweise an der Pflanze | Vier Schaltflächen führen direkt zum jeweiligen Ort oder Fenster. Auf der Karte führt ein offener Fund Joe hin. Abgeschlossene Ziele kann man ansehen. Ein Erntekorb bezeichnet ein reifes Feld, eine Sanduhr ein wachsendes. |
| 4. Nächster Ausbau | Auftragsbrett mit Bedarf und Lieferung, Werkstätten mit Plätzen | Ein sinnvoller nächster Test wäre ein Brotauftrag, bei dem ein Tipp auf fehlendes Mehl die Mühle zeigt und fehlender Weizen zum passenden Feld führt. Die reservierten Zutaten dürfen beim Verkauf nicht verschwinden. |
| 5. Weitere Erkundung | Mehrstufiges Entfernen von Hindernissen | Eine weitere Möglichkeit wäre ein beschädigter Steg. Der Spieler sammelt Holz und repariert ihn in sichtbaren Schritten. Die Route bleibt danach offen. |

Das Vorbild enthält Werbung, Energie, Kaufangebote und Fristen. Die lokale Spielfassung behält ihren bisherigen Ansatz ohne Werbung, Käufe und Erschöpfung. Die Analyse liefert keine Grundlage für die Übernahme konkreter Wachstumszeiten oder Kosten des Originals. Die Grafiken, Modelle, Musik und Programmteile des Originals gehören nicht zu den Spielpaketen von Farmer Joe’s.

## Befunde selbst prüfen

Im Projektverzeichnis genügt für die Datenprüfung Python 3 mit der Standardbibliothek. Das [Prüfskript](inspect_klondike.py) liest das Archiv ohne Extraktion, Netzwerkzugriff oder App-Start. Es ist auf diesen Build abgestimmt. Das Original bleibt lokal im ignorierten Ordner.

```sh
python3 docs/inspect_klondike.py
```

Die Prüfung vergleicht unter anderem die Namensauflösung, die tatsächlichen Bildformate, die Maskenmaße, die Kacheln in den jeweiligen Bildatlanten, alle Geländerechtecke sowie ausgewählte UI- und Spieldaten. Bei den Layoutmaßen folgen ab dem Ende des mit einer 16-Bit-Länge versehenen Namens nach 23 Bytes vier vorzeichenbehaftete 32-Bit-Werte in Big-Endian-Reihenfolge. Die Deutung als Höhe, Breite, x und y passt zu den Beschriftungen und den übergeordneten Flächen. Zur Prüfung der deutschen Dialogzuordnung werden vorzeichenbehaftete Dezimal-IDs aus den Dialogdaten als 32-Bit-Kennungen mit der Sprachdatei abgeglichen.

Die nativen Befunde lassen sich auf dem Mac mit den Apple-Entwicklerwerkzeugen gegenprüfen. Die Adressen gelten nur für Build 715.

```sh
cd inspiration/Klondike.app/WrappedBundle
shasum -a 256 bundle.zip
xcrun dyld_info -objc Klondike | sed -n '/@interface VizorViewController /,/@end/p; /@interface IOSGLKView /,/@end/p'
xcrun llvm-objdump -d --start-address=0x101a44634 --stop-address=0x101a4488c Klondike
xcrun llvm-objdump -d --start-address=0x100a200f8 --stop-address=0x100a20378 Klondike
```

Zur Zuordnung der Grafikaufrufe gehören die Selektoren `setPreferredFramesPerSecond:` und `initWithAPI:`. Ihre Referenzen sind mit `xcrun dyld_info -fixups` und `xcrun otool -v -s __TEXT __objc_methname` nachvollziehbar. Die Zerlegung liefert Anhaltspunkte für die native Eingabe. Über den serverseitigen Einsatz der Spielregeln gibt sie keine Auskunft.
