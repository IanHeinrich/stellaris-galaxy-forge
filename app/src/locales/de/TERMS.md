# German (de): word list and style sheet

Terms come from the game's German (`localisation/german`); the keys cited are its keys. The German of the new-game screen and of the planet, system and empire windows counts for more than event prose.

## 1. Style

**Address: du.** The game calls the player "Ihr" ("Wählt einen Ursprung für Euer Reich"), which belongs to the ruler role and would sound like a costume in a desktop app. It doesn't use "Sie" for the player in its interface, so neither do we. Write du, dein, dir in lower case. Use it only where the reader is really meant; most texts need no pronoun at all. Never ihr, Ihr, Sie or "man kann".

**Verb forms.**

| Where                                                           | Form                                           | Example                                            |
| --------------------------------------------------------------- | ---------------------------------------------- | -------------------------------------------------- |
| Buttons, menu items, tools                                      | object + infinitive, no article                | "System hinzufügen", "Routen trennen"              |
| Titles, tabs, layers, field labels                              | noun                                           | "Hyperraumrouten", "Innerer Radius"                |
| Tooltip that says what a control does (English "Set how wide…") | third person present, no subject               | "Legt fest, wie breit der Pinsel ist."             |
| Instruction to the reader                                       | du imperative                                  | "Lade die Spieldaten, um ein System hinzuzufügen." |
| Map and status hints (fragments with ·)                         | infinitive                                     | "ziehen zum Verschieben · Esc bricht ab"           |
| In progress                                                     | "… wird/werden" + participle                   | "System wird gelesen…"                             |
| Undo history (`ops.*`)                                          | object + past participle, see section 2        | "{what} gelöscht"                                  |
| Failure                                                         | "… konnte/konnten nicht … werden"              | "{name} konnte nicht gelesen werden."              |
| Not possible                                                    | "… kann nicht … werden", "… ist nicht möglich" | "{name} kann hier nicht platziert werden."         |

Imperatives: "Wähle", "Lade", "Öffne", "Verschiebe", "Klicke", "Ziehe" (always the form with -e).

**Tone.** Plain, short, friendly. No "bitte", no exclamation marks. The app is "Galaxy Forge" or "der Editor". Prefer verbs to nouns in -ung.

**Capitalisation.** Sentence case: the first word and nouns. Infinitives after an object stay lower case ("Alle auswählen"). Fixed game names keep their capital adjective in every case: "Gefallenes Reich", "Gefallene Reiche", "eines Gefallenen Reichs", "Riesiges Orbital". Everything else is an ordinary adjective: "zerstörte Ringwelt", "archäologische Stätte", "natürliches Wurmloch".

**English texts that start in lower case** are fragments shown after a colon or a label. Start them with a noun if you can; its capital is right everywhere. Otherwise start in lower case.

**Compounds.** One word when both parts are German ("Hyperraumroute", "Sternenklasse", "Planetenmerkmal"); a hyphen with a name, letter or abbreviation ("L-Tor", "KI-Reich", "Marodeur-Klan", "PaG-Karte", "Sol-Startplatz"). A name of several words stands apart: "die Mod Paint a Galaxy", not "Paint a Galaxy Mod". No genitive on a placeholder: "von {name}", never "{name}s".

**Punctuation.**

- Quotation marks „…“, inner ‚…‘. Use these characters, not \".
- Ellipsis is the one character …, directly after the word: "Öffnen…", "Wird geladen…".
- Dash: spaced en dash " – ". The English em dash between two values ("{name} — {kind}") also becomes " – ". Ranges take an en dash without spaces: "{min}–{max}".
- Keep · × ↔ ⚠ ✓ ↗ + − as in English, with the same spaces.
- Full stop where the English has one.

**Numbers and units.** The app formats {n} (1600 shows as 1.600, 2.5 as 2,5). Put a no-break space (U+00A0) before % and units: "{percent} %", "{size} MB". None before the degree sign: "{angle}°". Coordinates stay "({x}, {y})", ids "#{id}". Ordinals are "{n}.".

**Length.** Text may run about 30% over the English. Buttons and menu rows: about 24 characters; dock tabs, layer pills, chips: about 12. To shorten, in this order: drop the article, drop what the panel title already says, use the short form below, use the bare noun. Don't cut words off with a full stop ("Hyperr.", "autom.").

| Long                               | Short form for buttons and rows       |
| ---------------------------------- | ------------------------------------- |
| Hyperraumroute(n)                  | Route(n)                              |
| archäologische Stätte              | Stätte                                |
| Zone Gefallener Reiche             | Zone                                  |
| Zivilisation ohne ÜL-Technologie   | ohne ÜL                               |
| auf Standard zurücksetzen          | Zurücksetzen                          |
| Spieldaten laden                   | Laden (beside the title "Spieldaten") |
| neu auswürfeln                     | Neu würfeln                           |
| Für neues Spiel vorbereiten…       | Vorbereiten (inside its own panel)    |
| als Startpunkt festlegen           | Als Startpunkt                        |
| Verknüpfung lösen                  | Lösen                                 |
| mit Systemen in der Nähe verbinden | Nahe verbinden                        |
| Hyperraumroutenlänge zurücksetzen  | Länge zurücksetzen                    |

## 2. Grammar around placeholders

An inserted phrase may be "Ferragon #489", "Planet Kel #12", "System #16" or "3 Planeten". Its gender and number are unknown, and it arrives in the nominative.

**Rules**

1. No article, inflected adjective or pronoun for a placeholder. Not "der {name}", "ihn", "sein Mond", "ihre Kolonie". Drop the possessive ("{subject} und Station") or use a noun ("dieser Himmelskörper").
2. Participles and adjectives after the placeholder never change in German, so "{what} gelöscht", "{name} ausgewählt", "{name} ist kolonisiert" are always safe. An adjective before it is not.
3. An inserted count ("3 Monde", "2 Systeme") must never follow a preposition that can take the dative: "mit 3 Monde" is wrong. Forbidden before {systems}, {moons}, {lanes}, {what} and the like: mit, von, aus, bei, zu, nach, samt, in, an, auf, zwischen. Allowed: und, oder, für, ohne, um, "dazu", a colon, brackets, the start of the sentence.
4. Where the text holds its own {n}, the noun is yours: inflect it fully, "samt {n} Monden", "in {n} Systemen".
5. A single name may follow any preposition: "in {system}", "von {a} nach {b}", "an {planet}". "von Planet Kel #12" is right without an article.
6. No finite verb with an inserted count as its subject ("{systems} liegen…" fails for 1). Use a participle or a colon.
7. "because {reason}" must not become "weil {reason}": the inserted text is a main clause, so its verb stands in the wrong place. Use a colon: "{name} kann nicht entfernt werden: {reason}."
8. Two values: "geändert: {old} → {new}". Two places: "von {from} nach {to}". A new value alone: "auf {value} gesetzt".

### Undo history: one pattern

Every `ops.*` edit line is **object + past participle**, without article, auxiliary or full stop. Details go in brackets or after a colon behind the participle, add-ons after a comma. It works for every gender and number, and reads well after "Rückgängig: {edit}".

| English                        | German                                  | English                       | German                               |
| ------------------------------ | --------------------------------------- | ----------------------------- | ------------------------------------ |
| Added                          | hinzugefügt                             | Set X to {new}                | X auf {new} gesetzt                  |
| Removed                        | entfernt                                | Set X from {old} to {new}     | X geändert: {old} → {new}            |
| Deleted                        | gelöscht                                | Set X (no value)              | X festgelegt                         |
| Moved                          | verschoben                              | Renamed {old} to {new}        | {old} in {new} umbenannt             |
| Pasted                         | eingefügt                               | Cleared X                     | X entfernt                           |
| Placed                         | platziert                               | Erased                        | radiert                              |
| Painted                        | gemalt                                  | Cut (lane)                    | getrennt                             |
| Connected, Joined              | verbunden                               | Isolated                      | isoliert                             |
| Linked                         | verknüpft                               | Allowed, Unprevented          | freigegeben                          |
| Prevented                      | gesperrt                                | Rotated                       | gedreht                              |
| Swapped {a} and {b}            | {a} und {b} getauscht                   | Gathered                      | zusammengezogen                      |
| Spread                         | verteilt                                | Rolled again                  | neu ausgewürfelt                     |
| Arranged                       | angeordnet                              | Renumbered                    | neu nummeriert                       |
| Normalised                     | normalisiert                            | Prepared                      | vorbereitet                          |
| Updated, Recomputed            | aktualisiert, neu berechnet             | Marked as X, unmarked         | als X markiert, Markierung entfernt  |
| joined {nebula}, left {nebula} | neu in {nebula}, nicht mehr in {nebula} | Made {nebula} calm, turbulent | {nebula} beruhigt, turbulent gemacht |
| Made {body} a moon of {parent} | {body} zum Mond von {parent} gemacht    |                               |                                      |

- Order: object, place, participle, then values. "{deposit} (#{id}) an {planet} hinzugefügt", "Flag {flag} von {holder} entfernt".
- Add-ons with "with" ("{edit}, with {what}", "{edit} with {lanes}", "Added {what} with {extras}") all use **dazu**: "{edit}, dazu {what}". "Leaving out" = "ohne". "{edit}, removing {what}" = "{edit}, {what} entfernt".
- `ops.clause.*` pieces follow a semicolon and use the same pattern.
- `ops.done_in` "{edit} in {place}" = "{edit} ({place})".
- `ops.delete` = "{what} löschen", because it goes into `ops.delete_question` = "{what}?".
- `chrome.edit.undo_named` = "Rückgängig: {edit}", `chrome.edit.redo_named` = "Wiederholen: {edit}".
- Drop English articles in pieces that get inserted: `shapes.noun.*` = "Dreieck", "hohles Dreieck".
- `core.the_precursor` "the {name} precursor" = "Vorläufer {name}".

### Worked examples

| Key and English                                                                                      | German                                                                                                                           | Why                                                                                      |
| ---------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------- |
| `ops.renamed` "Renamed {old} to {new}"                                                               | "{old} in {new} umbenannt"                                                                                                       | names stand bare                                                                         |
| `ops.deleted` "Deleted {what}" + `ops.and_its_moons` "{subject} and its {n} moons"                   | "{what} gelöscht" + one "{subject} samt Mond", other "{subject} samt {n} Monden"                                                 | gives "Planet Kel #12 samt 2 Monden gelöscht"; {n} is in the text, so the dative is ours |
| `ops.with` "{edit}, with {what}"                                                                     | "{edit}, dazu {what}"                                                                                                            | {what} may be "2 Kolonien" or "3 Monde"                                                  |
| `ops.added_planet` "Added {planet} to {system} ({class}, size {size}) at orbit {radius} at {angle}°" | "{planet} in {system} hinzugefügt ({class}, Größe {size}), Orbit {radius} bei {angle}°"                                          |                                                                                          |
| `ops.placed_shape` "Placed {shape} of {systems}"                                                     | "{shape} platziert: {systems}"                                                                                                   | "aus {systems}" would need the dative                                                    |
| `ops.set_star_class` "Set the star class of {system} from {old} to {new}"                            | "Sternenklasse von {system} geändert: {old} → {new}"                                                                             |                                                                                          |
| `status.nebula.delete_question` "Delete {name}? {n} systems will leave it."                          | one "{name} löschen? {n} System gehört dann nicht mehr dazu.", other "{name} löschen? {n} Systeme gehören dann nicht mehr dazu." | no pronoun for the nebula                                                                |
| `errors.megastructure.moon_kept` "{name} can't be removed, because {reason}."                        | "{name} kann nicht entfernt werden: {reason}."                                                                                   | rule 7                                                                                   |

### Plurals

German has **one** (exactly 1) and **other** (0, 2 and up, decimals). Give both, agree verb, adjective and noun in each, and keep {n} in both wherever the English shows it.

```json
"counts.planet": { "one": "{n} Planet", "other": "{n} Planeten" }
"selection.view.title": { "one": "{n} System ausgewählt", "other": "{n} Systeme ausgewählt" }
```

- `counts.*`: **nominative**, strong adjective, no article: "{n} beschädigte Sektion" / "{n} beschädigte Sektionen", "{n} Gefallenes Reich" / "{n} Gefallene Reiche". In the plural the accusative is the same.
- Plurals to get right: System/Systeme, Stern/Sterne, Mond/Monde, Asteroid/Asteroiden, Gürtel/Gürtel, Himmelskörper/Himmelskörper, Nebel/Nebel, Blocker/Blocker, Vorkommen/Vorkommen, Modifikator/Modifikatoren, Distrikt/Distrikte, Gebäude/Gebäude, Bewohner/Bewohner, Wurmloch/Wurmlöcher, Wurmlochpaar/Wurmlochpaare, Sternentor/Sternentore, L-Tor/L-Tore, Sternenbasis/Sternenbasen, Teilnetz/Teilnetze, Eintrag/Einträge, Anweisung/Anweisungen, Zähler/Zähler, Sprung/Sprünge, Startplatz/Startplätze, Spielstand/Spielstände, Szenario/Szenarien, Mod/Mods, Flag/Flags, Armee/Armeen.
- `counts.time` "{n} times" = "{n} Mal" in both forms.
- Ordinals (`"type": "ordinal"`) need only `other`: "{n}. von {bounds} Planeten dieser Art", "{n}. von {bounds} Monden dieser Art".

### Texts that come once per noun (`….planet`, `….moon`, …)

Change article, adjective, pronoun and case in each.

- **der**: Planet, Mond, Stern, Asteroid, Sektor. **die**: Kolonie, Flotte, Sternenbasis, Megastruktur, Bewohnergruppe. **das**: System, Schiff, Land, Vorkommen, Wurmloch.
- Weak nouns: den/dem/des **Planeten**, den/dem/des **Asteroiden**.

## 3. Terms

### Game

| English                                                                                      | German                                                                                                      | Note                                                                                                                  |
| -------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------- |
| system                                                                                       | System (das)                                                                                                | not Sternensystem. The computer's is "Betriebssystem"                                                                 |
| star; star class; star type                                                                  | Stern; Sternenklasse; Sterntyp                                                                              | `PLANETVIEW_STAR_CLASS`. "G-class star" = Klasse-G-Stern (`pc_g_star`)                                                |
| binary, trinary (system)                                                                     | Doppelsternsystem, Dreifachsternsystem; short Doppelstern, Dreifachstern                                    | `sc_binary_1`, `sc_trinary_1`                                                                                         |
| planet; planet class; body                                                                   | Planet; Planetenklasse; Himmelskörper                                                                       | in a planet's own panel just "Klasse"                                                                                 |
| moon; asteroid; belt                                                                         | Mond; Asteroid; Gürtel (Asteroidengürtel)                                                                   | `asteroid_belt`                                                                                                       |
| habitable; uninhabitable; guaranteed habitable worlds                                        | bewohnbar; unbewohnbar; garantierte bewohnbare Welten                                                       | `FE_GUARANTEED_COLONIES`                                                                                              |
| hyperlane; lane                                                                              | Hyperraumroute; Route                                                                                       | `concept_hyperlane`. The long word at first mention, in headings and layer names; "Route" afterwards and in menus     |
| bridge lane; lane length                                                                     | Brückenroute; Routenlänge                                                                                   |                                                                                                                       |
| wayline; wayline network                                                                     | Weglinie; Weglinien-Netzwerk                                                                                | `WAYSTATION_NETWORK`                                                                                                  |
| wormhole; natural wormhole; pair                                                             | Wurmloch; natürliches Wurmloch; Wurmlochpaar                                                                | `concept_wormhole_pairs`                                                                                              |
| wormhole mouth; end; far end                                                                 | Wurmlochende; Ende; anderes Ende                                                                            | not Mund or Mündung                                                                                                   |
| gateway                                                                                      | Sternentor (das)                                                                                            | `concept_gateway`. Never "Gateway"                                                                                    |
| hyper relay                                                                                  | Hyperrelais (das, pl. same)                                                                                 | `hyper_relay`                                                                                                         |
| L-Gate; L-Cluster                                                                            | L-Tor (das); L-Cluster (das)                                                                                | `concept_l_gate`, `l_cluster_chain_title`                                                                             |
| Gray Tempest, L-Drakes, Dessanu Consonance, empty cluster                                    | Grauer Sturm, L-Drachen, Dessanu-Konsonanz, leeres Cluster                                                  | `NAME_Gray_Goo`, `nanite_space_dragon_baby_plural`, `NAME_Dessanu_Consonance`                                         |
| shroud tunnel; jump drive; jump                                                              | Schleiertunnel; Sprungantrieb; Sprung                                                                       | `SHROUD_TUNNEL_GALACTIC`, `tech_jump_drive_1`                                                                         |
| bypass                                                                                       | Umgehung                                                                                                    | `effect_random_bypass`. Wormholes, gateways, L-Gates and tunnels together                                             |
| starbase; outpost; station                                                                   | Sternenbasis; Außenposten (der, pl. same); Station                                                          | `shipclass_starbase`, `starbase_outpost`                                                                              |
| megastructure                                                                                | Megastruktur                                                                                                | `MEGASTRUCTURE`                                                                                                       |
| stage of a megastructure; of a dig site                                                      | Stufe; Phase                                                                                                | `MEGASTRUCTURE_STAGE_UNLOCK_TOOLTIP_EXPLANATION`; `RESET_CURRENT_STAGE_EFFECT`                                        |
| site, frame, finished                                                                        | Baustätte, Gerüst, fertig                                                                                   | `ring_world_1`, `ring_world_2_intermediate`                                                                           |
| ruined; damaged; restored; destroyed; derelict                                               | zerstört; beschädigt; wiederhergestellt; vernichtet; verfallen                                              | `ring_world_ruined`, `gateway_derelict`. The game's zerstört is taken by "ruined", so "destroyed" is vernichtet       |
| ring world; section; segment; quadrant                                                       | Ringwelt; Sektion; Ringsegment; Quadrant                                                                    | `col_ring_mix`, `ring_world_2`, `pc_ringworld_habitable`                                                              |
| habitat; major orbital; orbital                                                              | Habitat (das); Riesiges Orbital; Orbital (das)                                                              | `habitat_major_orbital`                                                                                               |
| orbital ring; a planet's ring                                                                | Orbitalring; Ring                                                                                           | `orbital_ring_tier_1`                                                                                                 |
| deposit                                                                                      | Vorkommen (das, pl. same)                                                                                   | `planet_deposits`                                                                                                     |
| blocker; clear a blocker                                                                     | Blocker (der, pl. same); entfernen                                                                          | `concept_blocker`, `CLEAR_BLOCKER`                                                                                    |
| planet feature                                                                               | Planetenmerkmal                                                                                             | `DEPOSITS_TITLE`                                                                                                      |
| modifier; district; building                                                                 | Modifikator; Distrikt; Gebäude                                                                              | `concept_modifier`, `DISTRICT`                                                                                        |
| terraforming; terraforming candidate                                                         | Terraforming (das); Terraforming-Kandidat                                                                   | `terraforming_candidate`                                                                                              |
| anomaly; survey, surveyed                                                                    | Anomalie; erkunden, erkundet                                                                                | `SURVEYED`. Anomaly level = Stufe                                                                                     |
| dig site, archaeological site; excavate                                                      | archäologische Stätte, short Stätte; ausgraben                                                              | `ARCHAEOLOGICAL_SITE`. One term for both English names                                                                |
| nebula; turbulent, calm                                                                      | Nebel (der, pl. same); turbulent, ruhig                                                                     | `turbulent_nebula`                                                                                                    |
| empire; AI empire                                                                            | Reich; KI-Reich                                                                                             | `concept_empire`                                                                                                      |
| country                                                                                      | Land                                                                                                        | only on the data pages and in ids                                                                                     |
| owner; unowned; unclaimed                                                                    | Besitzer; ohne Besitzer; unbeansprucht                                                                      | `OWNER`, `sys_unclaimed`                                                                                              |
| fallen empire; awakened empire                                                               | Gefallenes Reich; Erwachtes Reich                                                                           | `concept_fallen_empire`, `concept_awakened_empires`                                                                   |
| fallen empire zone                                                                           | Zone Gefallener Reiche, pl. Zonen Gefallener Reiche                                                         | The genitive never changes. Short "Zone" inside its own section                                                       |
| materialist, spiritualist, xenophobe, xenophile, machine, hive (zone type)                   | Materialistisch, Spiritualistisch, Xenophob, Xenophil, Maschine, Schwarm                                    | `materialist_lower` and siblings                                                                                      |
| marauder; marauder empires; clan; clan home                                                  | Marodeur; Marodeur-Reiche; Marodeur-Klan, Klan; Heimatsystem des Klans (in a count: Klan-Heimatsystem)      | `NUM_MARAUDER_EMPIRES`, `gov_marauder_clans`                                                                          |
| nomad empires                                                                                | Nomadenreiche                                                                                               | `concept_nomadic_empires`                                                                                             |
| pre-FTL civilization, primitives                                                             | Zivilisation ohne ÜL-Technologie                                                                            | `pre_ftl`. Chip "ohne ÜL". "Pre-FTL Earth" = Erde ohne ÜL-Technologie                                                 |
| precursor; precursor region                                                                  | Vorläufer (der, pl. same); Vorläufer-Region                                                                 | `precursors`                                                                                                          |
| leviathan; guardian; enclave; landmark                                                       | Leviathan; Wächter; Enklave; Wahrzeichen                                                                    | `NOMAD_EXPLORATION_GALACTIC_LANDMARK`                                                                                 |
| traders, curators, artisans or artists, shroudwalkers, salvagers; caravaneers                | Händler, Kuratoren, Künstler, Schleiergänger, Schrottsammler; Reisende                                      | `gov_trader_enclave`, `curator_government`, `artist_government`, `CARAVANEERS_LABEL`                                  |
| special system                                                                               | Spezialsystem; in chips "Spezial"                                                                           | not "besonderes System"                                                                                               |
| Ratling; Junk Ratlings; Legendary Leader                                                     | Ketling (der, pl. Ketlinge); Schrott-Ketlinge; Leitstern                                                    | `NAME_Ketlings`                                                                                                       |
| holy world; Holy Guardians                                                                   | Heilige Welt; Heilige Wächter                                                                               | `holy_planet`                                                                                                         |
| Contingency hub; Horizon Signal; Cutholoid                                                   | Kontingenz-Hub; Horizontsignal; Cutholoid (der, pl. Cutholoide)                                             | `CRISIS_TYPE_CONTINGENCY`, `akx.9000.name`, `cutholoids_plural`                                                       |
| voidworm; cosmic storm; Kaleidoscope                                                         | Leerenwurm; Kosmischer Sturm; Kaleidoskop                                                                   | `voidworm`, `default_storm`                                                                                           |
| United Nations of Earth; Commonwealth of Man                                                 | Vereinte Nationen der Erde; Staatenbund der Menschen                                                        | `EMPIRE_DESIGN_humans1`, `EMPIRE_DESIGN_humans2`                                                                      |
| Lost Colony; Broken Shackles; origin                                                         | Verlorene Kolonie; Gesprengte Ketten; Ursprung                                                              | `origin_lost_colony`, `origin_broken_shackles`                                                                        |
| capital; capital system                                                                      | Hauptwelt; Hauptsystem                                                                                      | `CREATE_VASSAL_CAPITAL`, `sys_capital`                                                                                |
| homeworld, home planet; home system; start planet                                            | Heimatwelt; Heimatsystem; Startplanet                                                                       | `HOMEWORLD`, `STARTING_PLANET`                                                                                        |
| colony; colonised; designation                                                               | Kolonie; kolonisiert; Bestimmung                                                                            | `concept_designation`                                                                                                 |
| pop, pops; pop group                                                                         | Bewohner (der, pl. same); Bewohnergruppe                                                                    | `concept_pop`, `POP_GROUP_DETAILS_TITLE`. Never "Pops"                                                                |
| fleet; ship; army; defence armies                                                            | Flotte; Schiff; Armee; Verteidigungsarmeen                                                                  | `defense_army_plural`                                                                                                 |
| science, construction, colony, transport ship; utility ships                                 | Forschungsschiff, Konstruktionsschiff, Kolonieschiff, Transportschiff; Arbeitsschiffe                       | `concept_civilian_ships`                                                                                              |
| hull; hit points; shipyard; build queue; fleet power; modules                                | Rumpf; Rumpfstärke; Schiffswerft; Baureihe; Flottenstärke; Module                                           | `HULL`, `HITPOINTS`, `STARBASE_QUEUE`                                                                                 |
| flag (empire); emblem; background                                                            | Flagge; Emblem; Hintergrund                                                                                 | `EMPIRE_FLAG`. For "flag" in scripts see below                                                                        |
| independent map colour                                                                       | eigene Kartenfarbe                                                                                          | The game's "Kartenfarbe für Unabhängige" (`USE_MAP_COLOR`) mistranslates its own switch; don't copy it                |
| energy, minerals, food, research, strategic                                                  | Energie, Mineralien, Nahrung, Forschung, Strategisch                                                        |                                                                                                                       |
| technology; species; trait; sector                                                           | Technologie; Spezies; Eigenschaft; Sektor                                                                   | `TRAIT_TITLE`                                                                                                         |
| leader; ruler, heir; class, rank                                                             | Anführer (der, pl. same); Herrscher, Erbe; Klasse, Rang                                                     | `LEADERS`, `HEIR`. Leader level = Stufe                                                                               |
| destiny trait; veteran class, veteran trait; trait pick                                      | Bestimmungseigenschaft; Veteranen-Klasse, Veteraneneigenschaft; wählbare Eigenschaft                        | `paragon_leader_trait`, `veteran_class`, `PICKS_LEFT`                                                                 |
| paragon; candidate; hire, dismiss; posting                                                   | Vorbild (das, pl. Vorbilder); Kandidat; rekrutieren, entlassen; Posten                                      | `CLASS_TIER_RENOWNED`, `HIRE`, `DISMISS`. The leader Gray is "Grau"                                                   |
| envoy                                                                                        | Gesandter (pl. Gesandte)                                                                                    | `concept_envoys`                                                                                                      |
| government; authority; council seat                                                          | Regierung; Autorität; Ratssitz                                                                              | `GOVERNMENT_AUTHORITY`. Council position in the damaged-save list = Ratsposten                                        |
| civic; ethic, ethics; ethics points                                                          | Staatselement (das); Ethik, pl. Ethiken; Ethikpunkte                                                        | `concept_civic`, `concept_ethic`                                                                                      |
| subspecies; base species; founder species; climate preference                                | Unterspezies; Grundspezies; Gründerspezies; Klimaanpassung                                                  | `FOUNDER_SPECIES`, `trait_pc_arid_preference`                                                                         |
| gestalt, machine, Wilderness empires; hive mind; machine intelligence; individualist machine | Gestaltreiche, Maschinenreiche, Wildnisreiche; Schwarmbewusstsein; Maschinenintelligenz; Individualmaschine | `auth_hive_mind`, `galcom_individual_machine`                                                                         |
| stored resources                                                                             | gelagerte Ressourcen                                                                                        | `RESOURCES_STORED`                                                                                                    |
| tomb world; pre-FTL age; pre-sapients                                                        | Tote Welt (inflects: "zu einer Toten Welt"); Zeitalter; beinahe Vernunftbegabte                             | `pc_nuked`, `pop_cat_pre_sapients`                                                                                    |
| astral rift; hyperspace                                                                      | Astralriss; Hyperraum                                                                                       | `ASTRAL_RIFT`                                                                                                         |
| landscape (of a planet's window)                                                             | Landschaft                                                                                                  | the game has no word of its own                                                                                       |
| galaxy; galaxy map; system view                                                              | Galaxie; Galaxiekarte; Systemansicht                                                                        | `concept_galaxy_map`, `TUTORIAL_SYSTEMVIEW_TITLE`                                                                     |
| galaxy shape; galaxy size                                                                    | Galaxietyp; Galaxiegröße                                                                                    | `GALAXY_SHAPE`. Elliptisch, Spirale, Balkenspirale, Ring, Wagenrad, Starburst                                         |
| hyperlane density; wormhole pairs; gateways (setting)                                        | Hyperraumroutendichte; Wurmlochpaare; Verlassene Sternentore                                                | `NUM_HYPERLANES`, `NUM_GATEWAYS`. When a text names a setting of the new-game screen, quote the game's wording in „…“ |
| advanced starts; crisis strength; mid-game year, end-game year; victory year                 | KIs mit Startvorteilen; Krisenstärke; Anfangsjahr des Midgames, des Endgames; Siegesjahr                    | `NUM_ADVANCED_EMPIRES`, `FE_CRISES`, `FE_MID_GAME`, `FE_VICTORY`                                                      |
| mid-game, end-game; scaling                                                                  | Midgame, Endgame; Skalierung                                                                                | `SCALING_MID`, `SCALING_LATE`                                                                                         |
| DLC; mod; playset; Ironman                                                                   | DLC (der, pl. DLCs); Mod (die, pl. Mods); Playset (das); Ironman-Modus                                      | `FE_IRONMAN`; "Ironman-Spielstand"                                                                                    |
| save (file); autosave; campaign                                                              | Spielstand (der, pl. Spielstände); Autosave; Kampagne                                                       | `DELETE_SAVEGAME_CONFIRM_NAME`. Not Speicherstand, though the game has both                                           |
| scenario; static galaxy scenario                                                             | Szenario; Szenario mit statischer Galaxie                                                                   |                                                                                                                       |
| new game; in game; day one                                                                   | neues Spiel; im Spiel; erster Tag (as a tag: Tag 1)                                                         |                                                                                                                       |

### Modding words

| English                                               | German                                                         | Note                                                                                               |
| ----------------------------------------------------- | -------------------------------------------------------------- | -------------------------------------------------------------------------------------------------- |
| initializer                                           | Initialisierer (der, pl. same)                                 | the game's own word (`EMPIRE_DESIGN_INVALID_INITIALIZER`), and close to the script's `initializer` |
| script; scripted; shared script                       | Skript (das, pl. Skripte); per Skript; gemeinsames Skript      |                                                                                                    |
| effect; event; event chain; event target; on action   | Effekt; Ereignis; Ereigniskette; Ereignisziel; On-Action       | `concept_event_chain_desc`                                                                         |
| key (in a file); value; header; statement; block      | Schlüssel; Wert; Kopfdaten (pl.); Anweisung; Block             | the keyboard's key is "Taste"                                                                      |
| flag (script)                                         | Flag (das, pl. Flags)                                          | keep the English. System-Flag, Planeten-Flag                                                       |
| spawn (verb)                                          | an empire: starten; anything else: erscheinen                  | "spawned initializer" = ausgelöster Initialisierer                                                 |
| spawn point; spawn weight; spawn chance               | Startpunkt; Startgewichtung; Wahrscheinlichkeit                |                                                                                                    |
| usage odds, how often; per galaxy, max instances      | Häufigkeit; pro Galaxie, Höchstzahl                            |                                                                                                    |
| seat                                                  | Startplatz (der, pl. Startplätze)                              | not Sitz                                                                                           |
| starting position                                     | Startposition                                                  | only in Prepare for a new game, as in English                                                      |
| reserved seat; 1st Player; enabled; Sol seat          | reservierter Startplatz; 1. Spieler; aktiviert; Sol-Startplatz |                                                                                                    |
| weighted (for its empire)                             | gewichtet (für das eigene Reich)                               |                                                                                                    |
| trait (Reserved Spawns)                               | Eigenschaft                                                    | `TRAITS`                                                                                           |
| placer; placed by                                     | wer platziert; platziert von                                   | `prepare.placer.*`                                                                                 |
| to roll; reroll, roll again; shuffle                  | auswürfeln; neu auswürfeln, button "Neu würfeln"; neu mischen  | "can roll X" = "möglich: X"; "rolled" as a tag = "zufällig"                                        |
| install (noun); subscribe; submod; host (multiplayer) | Installation; abonnieren; Submod (die); Host (der)             |                                                                                                    |

### The app

| English                                                        | German                                                                          | Note                                                                               |
| -------------------------------------------------------------- | ------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------- |
| Inspector; dock; tab                                           | Inspektor; Seitenleiste; Reiter                                                 | the key is Tab                                                                     |
| Overview, Scripts, Contents, Lanes, Data, Source (tabs)        | Übersicht, Skripte, Inhalt, Routen, Daten, Quelltext                            |                                                                                    |
| tool strip; top bar; status bar; tool options                  | Werkzeugleiste; obere Leiste; Statusleiste; Werkzeugoptionen                    |                                                                                    |
| layer; legend; highlights; selection; lasso                    | Ebene; Legende; Hervorhebungen; Auswahl; Lasso (das)                            |                                                                                    |
| brush; height brush; flag brush; density; strength             | Pinsel; Höhenpinsel; Flag-Pinsel; Dichte; Stärke                                | sparse, dense = dünn, dicht                                                        |
| paint; erase                                                   | malen; radieren                                                                 |                                                                                    |
| shape, shape tool; Draw shapes; outline; hollow; spokes; swirl | Form, Formwerkzeug; Formen zeichnen; Umriss; hohl; Speichen; Wirbel             |                                                                                    |
| arrange; spread; gather                                        | anordnen; verteilen; zusammenziehen                                             |                                                                                    |
| symmetry; mirror; n-fold rotation                              | Symmetrie; spiegeln; {n}-zählige Drehung                                        |                                                                                    |
| undo; redo; history; changes; undo step                        | rückgängig machen, menu "Rückgängig"; wiederholen; Verlauf; Änderungen; Schritt | Redo is not "Wiederherstellen", which is restore                                   |
| edit (noun)                                                    | Änderung                                                                        |                                                                                    |
| issue; error, warning, info; validator                         | Problem; Fehler, Warnung, Info; Prüfung                                         | not the game's Forderung or Anliegen                                               |
| snapshot, backup; guide; preview                               | Sicherung; Handbuch; Vorschau                                                   | "User guide" = Benutzerhandbuch                                                    |
| restore; replaced {when}                                       | wiederherstellen; ersetzt {when}                                                | {when} reads "heute, 14:51"                                                        |
| My systems; saved system                                       | Meine Systeme; gespeichertes System                                             | "In Meine Systeme speichern…"; quoted alone: „Meine Systeme“                       |
| territory; mark; give away; take, make unowned                 | Territorium; markieren; abgeben; Besitzer entfernen                             | the Territory tool                                                                 |
| reveal; survey, unsurvey                                       | aufdecken; erkunden, Erkundung zurücknehmen                                     | what an empire knows of the map                                                    |
| edit that is turned off; known problem                         | ausgeschaltete Änderung; bekanntes Problem                                      |                                                                                    |
| link (inside a save); broken; disagree                         | Verknüpfung; defekt; widersprüchlich                                            | the colony, fleet or wormhole ids that point at each other                         |
| bug; bug report; log                                           | Fehler; Fehlerbericht, short Bericht; Protokoll                                 | "Report a bug" = Fehler melden. In the report window the developer speaks as "ich" |
| batch (of edits)                                               | Sammeländerung                                                                  |                                                                                    |
| points of interest                                             | interessante Orte, short "Orte"                                                 | the game's "Interessante Position" reads badly as a list title                     |
| pin, unpin; pinned searches; ringed                            | anheften, lösen; angeheftete Suchen, short "Angeheftet"; eingekreist            |                                                                                    |
| lock to, unlock; snap to 15°                                   | an … binden, lösen; in 15°-Schritten                                            | a locked precursor is "gesperrt"                                                   |
| anchor system (of a zone)                                      | Ankersystem                                                                     |                                                                                    |
| component, island, separate cluster, piece                     | Teilnetz (das, pl. Teilnetze)                                                   | one thing with four English names. Join islands = Teilnetze verbinden              |
| cluster (of special systems); arrangement                      | Systemgruppe; Anordnung                                                         |                                                                                    |
| connect, join; link, unlink                                    | verbinden; verknüpfen, Verknüpfung lösen                                        | connect lanes and parts; link pairs and zones                                      |
| cut (lane); isolate; prevent, allow                            | trennen; isolieren; sperren, freigeben                                          | "Cut and prevent" = Trennen und sperren; prevented lane = gesperrte Route          |
| add; remove; delete                                            | hinzufügen; entfernen; löschen                                                  | `REMOVE`, `REMOVE_SHIP_DESIGN`                                                     |
| place; move; rotate; swap; tilt; pan; zoom                     | platzieren; verschieben; drehen; tauschen; neigen; schwenken; zoomen            |                                                                                    |
| height; flat, flatten; raise, lower; smooth; ripple            | Höhe; flach, abflachen; anheben, absenken; glätten; Wellen                      |                                                                                    |
| inner radius; core radius; galaxy plane; game units            | innerer Radius; Kernradius; Galaxieebene; Spieleinheiten                        |                                                                                    |
| orbit; orbit line; angle; distance                             | Orbit (der); Orbitlinie; Winkel; Entfernung                                     | `DISTANCE`                                                                         |
| ambient object; model; look, skin                              | Umgebungsobjekt; Modell; Aussehen                                               | `IS_AMBIENT_OBJECT_TYPE`                                                           |
| game data; load, unload, reload; definitions                   | Spieldaten (pl.); laden, entladen, neu laden; Definitionen                      |                                                                                    |
| on disk; from disk                                             | auf der Festplatte; von Festplatte                                              | not Datenträger                                                                    |
| counts (of empires); Update counts; in use                     | Anzahlen; Anzahlen aktualisieren; in Benutzung                                  | Zähler is a script counter                                                         |
| default; reset; custom; none; unknown; assumed                 | Standard; zurücksetzen; benutzerdefiniert; keine; unbekannt; angenommen         |                                                                                    |
| Open, Open recent, Save, Save as…, Close                       | Öffnen, Zuletzt geöffnet, Speichern, Speichern unter…, Schließen                |                                                                                    |
| Edit, View, Help; Cut, Copy, Paste, Select all                 | Bearbeiten, Ansicht, Hilfe; Ausschneiden, Kopieren, Einfügen, Alle auswählen    |                                                                                    |
| Cancel, Apply, Done, Continue, Browse…, Back                   | Abbrechen, Anwenden, Fertig, Weiter, Durchsuchen…, Zurück                       | `CANCEL`, `CONTINUE`, `BACK`                                                       |
| Discard, Overwrite, Dismiss, Not now, Save anyway              | Verwerfen, Überschreiben, Ausblenden, Nicht jetzt, Trotzdem speichern           |                                                                                    |
| right-click, double-click, drag, drop, hover                   | Rechtsklick, Doppelklick, ziehen, loslassen, darüberfahren                      | "Right-click a system" = "Klicke mit rechts auf ein System"                        |
| tick, untick; filter; show, hide; enable                       | ankreuzen, abwählen; filtern; einblenden, ausblenden; aktivieren                |                                                                                    |
| update; release; installer; Show in Explorer                   | Update, aktualisieren; Version; Installationsprogramm; Im Explorer anzeigen     |                                                                                    |

## 4. Don't translate

- Product and mod names: Stellaris, Stellaris Galaxy Forge, Paint a Galaxy, Reserved Spawns, Local Cluster, Steam, Steam Workshop, Steam Cloud, GitHub, the tag PaG. Articles: die Steam Cloud, der Steam Workshop, "die Mod Paint a Galaxy"; none before Galaxy Forge.
- Trait names "Reserved Spawn Sol" and "Reserved Spawn: {trait}": the player looks for them in the mod under that name.
- File names, paths, extensions and everything in backticks: gamestate, `static_galaxy_scenario`, `gameDataPath`, `setup_scenario`, {file}, {line}, floor(distance).
- Script keys and values: yes/no as values of a key (`galaxy.header.note_random_hyperlanes`), capped, event ids such as distar.8000.
- Keyboard: Ctrl, Alt, Shift, Enter, Esc, Del, Tab, Home, WASD as in English. {key} brings English names from the code, and one key must not have two names on screen. Write "Pfeiltasten" for arrows, "Shift+Klick", "Ctrl+Klick". The game says Strg and Umschalt; don't mix.
- Seat names A to Z and Alpha to Omega, because the mod's traits use them.
- Planet, system, empire, class and deposit names arrive from the game. In the app's own sentences Sol is Sol, Earth is "die Erde", Alpha Centauri and Deneb stay.

## 5. Traps

1. **Save** is a verb (`chrome.file.save` = Speichern) and a noun ("This save doesn't have {dlc}" = "Diesem Spielstand fehlt {dlc}"; `core.document.save` = Spielstand). "Save to open at this line" = "Speichere, um diese Zeile zu öffnen".
2. **Cut** a planet (`edits.planet_move.cut`, clipboard) = ausschneiden. Cut a hyperlane (`tools.tool.cut`, `overlays.menu.cut`) = trennen.
3. **Clear** has five senses. A selection: "Auswahl aufheben". The recent list (`file.open_rows.clear`): "Leeren". A system (`edits.ring_world.clear`): "System räumen". A blocker: "entfernen". "Keep the ring clear", "no clear spot": frei halten, "kein freier Platz".
4. **Fit** has three. `chrome.view.fit_all` frames the view: "Alles einpassen". "Fit zones…" puts zones where there is room: "Zonen platzieren…". "No star class fits these systems": "passt zu".
5. **Set** is never Menge. `tools.height_mode.set.label` = "Festlegen"; `ops.set_*` see the table in section 2.
6. **Line** is a line of script (`counts.line`, `fields.snippet.line` = Zeile), an orbit line or a drawn shape (`shapes.line.label`), both Linie.
7. **Points** of a star shape (`shapes.star.points.label`) are Zacken. Elsewhere points are places on the map: Punkte.
8. **Order** (`core.field.order`) is what a fleet has been told to do: "Befehl", not Reihenfolge.
9. **Open** is a verb in menus (Öffnen) and a state in "once the L-Gates are open" (offen). "{label}, opened" = geöffnet.
10. **Home** is a key in `galaxy.next.fit` "(Home)". In the export and marauder texts it is a Heimatsystem. Never Zuhause or Startseite.
11. **Worked by** (`entity.deposits.worked_by`) is the station that mines the deposit: "Abgebaut von".
12. **Advanced, Fallen** as bare facts (`file.details.fact_advanced`, `file.details.fact_fallen`) count empires: "Mit Startvorteilen", "Gefallene". **Habitable** beside them is the setting "Bewohnbare Welten".
13. **Orbit step, Angle step** (`details.spawn.value_orbit_distance`, `entity.about.orbit_step`) are distances from the previous orbit: "Orbitabstand", "Winkelabstand", not Schritt.
14. **Plain, ordinary, regular, generic.** A plain scenario is one not made for Paint a Galaxy: "einfaches Szenario". An ordinary, normal or regular system is a "normales System". A generic start is one any empire can take: "allgemeiner Start".
15. **Chain, story** of a precursor is the Ereigniskette. The **build chain** of a megastructure is its "Ausbaukette"; Baureihe is the shipyard's queue.
16. **Copies** in `entity.spawn.copies` and `system.planets.copies` is how many of that planet the game places: "Anzahl". In symmetry they are Kopien.
17. **Claim** (`edits.layers.claims`, `edits.ownership.assumed_claim`) is an empire's hold on a system: "Anspruch, Ansprüche". Not Behauptung.
18. **Empire seats** in `errors.prepare.seats_do_not_fit` is the row shown as "Starting positions": use the row's German label, „Startpositionen“.
19. **{name} District**, **{n} {name}s** (`details.deposit_warning.district_name`, `details.deposit_warning.named_count`): the name comes from the game, so no compound and no plural ending. "Distrikt „{name}“", "{n} × {name}".
20. **Random** before a noun inflects ("zufälliger Planet", "zufällige Klasse"). As a bare choice it is "Zufall", as a tag "zufällig".
21. **Level** is Stufe for anomalies and starbases, never Level or Ebene: Ebene is a map layer and the galaxy plane.
