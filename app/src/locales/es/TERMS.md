# Spanish (es): word list and style sheet

One Spanish for Spain and Latin America. Terms come from the game's Spanish
(`localisation/spanish`), which is written for Spain; the keys cited are its keys.
Sentences around them stay neutral.

## 1. Style

**Address.** Always tú: "Haz clic", "Puedes deshacerlo". The game's interface does the same (its events use vosotros; ignore them). Never vosotros, usted or voseo. Leave the pronoun out.

**Verb forms.**

| Where                                                           | Form                       | Example                                             |
| --------------------------------------------------------------- | -------------------------- | --------------------------------------------------- |
| Buttons, menu items, tools                                      | infinitive, no article     | "Añadir sistema", "Cortar hipervías"                |
| Titles, tabs, layers, field labels                              | noun                       | "Hipervías", "Radio interior"                       |
| Tooltip that says what a control does (English "Set how wide…") | third person present       | "Ajusta el ancho del pincel."                       |
| Instruction to the reader                                       | tú imperative              | "Carga los datos del juego para añadir un sistema." |
| In progress                                                     | gerund                     | "Leyendo el sistema…"                               |
| Undo history (`ops.*`)                                          | action noun, see section 2 | "Eliminación de {what}"                             |
| Failure                                                         | "No se pudo…"              | "No se pudo leer {name}."                           |
| Done, outside the history                                       | preterite, never perfect   | "Se guardó…", not "Se ha guardado…"                 |

**Tone.** Plain and short. No "por favor", no exclamations. The app speaks of itself as Galaxy Forge or "el editor".

**Neutral vocabulary.** Use archivo (not fichero), equipo (not ordenador/computadora), elegir (not coger), presionar (not pulsar/pinchar), hacer clic, cursor (ratón only for the device itself), "cuesta" (avoids coste/costo), examinar, carpeta, ajustes. Keep "añadir" (the game's word, `ADD`), not agregar. "solo", "este" without accent.

**Capitals.** Sentence case everywhere, titles included: "Puntos de interés". Lower case for imperio caído, base estelar, hipervía. Capitals only in names and in Portal-L, Clúster-L, Velo, mundo Gaia. A message that starts in lower case in English is a fragment: keep it in lower case.

**Punctuation.**

- Open and close: ¿…? ¡…!
- Quotation marks “…” for names and queries, also where the English has straight ones. Not «…», not "…".
- Ellipsis: the single character …, with no space before it, kept wherever the English has it.
- The spaced dash " — " stays only as a separator between two labels ("{a} — {b}"). In a sentence use a comma, colon or parentheses.
- Keep · → ↔ ⚠ ↗ ✂ ★ <-> and the line breaks where they are. Leading or trailing spaces and commas are part of the text (`ops.with_stations`, `validation.recompute`).
- Full stop only where the English has one. Closing quotation mark or parenthesis goes before the full stop.
- Lower case after a colon, except when a whole {edit} follows.
- "y" becomes "e" before i-/hi-, "o" becomes "u" before o-/ho-, in text you write. Before a placeholder write "y" and "o".

**Numbers and units.** The app formats {n} (tag `es`: 1600, 16.000, 2,5). Write "{percent}%" without a space, as the game does, "{angle}°" without a space, "{size} MB" with one. Coordinates stay "({x}, {y})". Ordinals: {n}.º masculine, {n}.ª feminine. Abbreviation of number: "n.º".

**Length.** Aim for the English length plus 30%. Buttons and menu rows: about 24 characters; dock tabs and layer pills: about 12. To shorten, drop articles first, then "de" phrases the context gives ("Añadir yacimiento", not "Añadir yacimiento arqueológico"). Do not abbreviate except where the English does.

## 2. Grammar around placeholders

Inserted names have no known gender, and inserted counts ("{systems}" = "3 sistemas") have no known number. An inserted phrase may be "Ferragon #489", "planeta Kel #12" or "3 planetas".

**Rules**

1. No participle, adjective, article or pronoun that must agree with a placeholder. Not "{name} eliminado", "el {name}", "{systems} seleccionados".
2. No verb whose subject is a placeholder that may be plural. Make it the object, or put it after a colon. When the text itself is chosen by {n}, agree normally in each form.
3. Never write "del" or "al" before a placeholder. Write "de {x}", "a {x}". So phrases that will be inserted must not start with "el": `core.the_precursor` = "precursor {name}". "la…", "los…" and "las…" are safe.
4. Two values: "{old} → {new}". Two places or numbers: "de {from} a {to}".
5. "al azar", not aleatorio/aleatoria, when the gender is open (`RANDOM` = Al azar). It never changes.
6. A type word may be added to give the name something to lean on: "el sistema {name}" lets adjectives agree with "sistema". Only do it where the placeholder cannot already contain the word.

### Undo history: one pattern

Every `ops.*` edit line is **action noun + de + object**, capitalised only at the start, no full stop, no article before the object placeholder. It has no gender and no number to get wrong, and it reads well inside "Deshacer: {edit}" (`chrome.edit.undo_named`). Don't use "Se eliminó…", "Eliminado…" or an infinitive there.

| English verb     | Noun                   | English verb         | Noun                            |
| ---------------- | ---------------------- | -------------------- | ------------------------------- |
| Added            | Adición de             | Set, Changed         | Cambio de                       |
| Removed, Deleted | Eliminación de         | Renamed              | Cambio de nombre: {old} → {new} |
| Moved            | Traslado de            | Placed               | Colocación de                   |
| Pasted           | Pegado de              | Erased               | Borrado de                      |
| Painted          | Pintado de             | Cut                  | Corte de                        |
| Connected        | Conexión de            | Linked               | Vinculación de                  |
| Joined           | Unión de               | Allowed, Unprevented | Desbloqueo de                   |
| Prevented        | Bloqueo de             | Swapped              | Intercambio de                  |
| Isolated         | Aislamiento de         | Arranged             | Distribución de                 |
| Rotated          | Giro de                | Gathered             | Agrupación de                   |
| Spread           | Separación de          | Renumbered           | Renumeración de                 |
| Rolled again     | Regeneración de        | Cleared              | Borrado de                      |
| Normalised       | Normalización de       | Updated, Recomputed  | Actualización de                |
| Prepared         | Preparación de         | Marked, Unmarked     | Marcado de, Desmarcado de       |
| Made X a Y       | Conversión de {x} en … |                      |                                 |

- "Removed X from Y" is "Eliminación de X en Y", so two "de" don't clash. "Added X to Y" is "Adición de X a Y"; "Added X in Y" is "Adición de X en Y".
- Clauses after a comma or semicolon use the same nouns in lower case: "corte de {lanes}", "entrada en {nebula}", "salida de {nebula}". Add-ons use "con": "{edit}, con su colonia".
- The exceptions are question pieces: `ops.delete` is the infinitive "Eliminar {what}", because it is put into `ops.delete_question` = "¿{what}?".
- `ops.article.a` and `ops.article.an` = "{noun}": the noun comes from the game, so its gender is unknown.

### Worked examples

| Key and English                                                                     | Spanish                                                                                                                    | Why                                                      |
| ----------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------- |
| `ops.renamed` "Renamed {old} to {new}"                                              | "Cambio de nombre: {old} → {new}"                                                                                          | no participle; names stand alone                         |
| `ops.deleted` + `ops.and_its_moons` "Deleted {subject} and its {n} moons"           | "Eliminación de {what}"; one "{subject} y su luna", many "{subject} y sus {n} de lunas", other "{subject} y sus {n} lunas" | gives "Eliminación de planeta Kel #12 y sus 2 lunas"     |
| `ops.set_star_class` "Set the star class of {system} from {old} to {new}"           | "Cambio de la clase de estrella de {system}: {old} → {new}"                                                                | class names from the game need no article after an arrow |
| `selection.view.title` "{systems} selected"                                         | "Selección: {systems}"                                                                                                     | "3 sistemas", "1 sistema": no agreement                  |
| `status.nebula.delete_question` "Delete {name}? {systems} will leave it."           | "¿Eliminar {name}? Dejará de abarcar {systems}."                                                                           | the nebula is the subject, so the count is an object     |
| `ops.moved_planet_to_system` "Moved {planet} from {from} to {to}, at orbit {orbit}" | "Traslado de {planet} de {from} a {to}, en la órbita {orbit}"                                                              |                                                          |
| `status.flag_picker.added` "Added {name}"                                           | "Se añadió {name}"                                                                                                         | one item, outside the history: impersonal "se" is safe   |

### Plurals

`Intl.PluralRules("es")` has **one, many, other**. Give all three.

- **one**: only 1. **other**: 0, 2–999 999, 1 000 001, decimals.
- **many**: exact millions (1 000 000, 2 000 000). Spanish then needs "de" before the noun, so `many` = the `other` form with "de" after {n}. If no noun follows {n} directly, `many` is the same as `other`.

```json
"counts.planet": { "one": "{n} planeta", "many": "{n} de planetas", "other": "{n} planetas" }
"browser.empires.assumed_count": { "one": "{n} por suposición", "many": "{n} por suposición", "other": "{n} por suposición" }
```

- `counts.*`: bare noun with its adjective after it, no article, lower case: "{n} sistema añadido" / "{n} de sistemas añadidos" / "{n} sistemas añadidos". They go into other sentences as they are.
- Texts with their own {n} agree fully: "Se omitió {n} sistema natal" / "Se omitieron {n} de sistemas natales" / "Se omitieron {n} sistemas natales".
- Ordinals (`"type": "ordinal"`) need only `other`: "{n}.º de {bounds} planetas como este"; moon and star take "{n}.ª … como esta".
- {bounds} is a range such as "2–4": the noun follows as in English, "{bounds} planetas".

### Texts that come once per noun (`….planet`, `….moon`, …)

Masculine: planeta, asteroide, sistema, depósito, yacimiento, agujero de gusano, sector, imperio, país, portal, grupo de población. Feminine: luna, estrella, colonia, flota, nave, base estelar, megaestructura, nébula, hipervía, plaza, zona. Change articles, participles and pronouns in each text.

## 3. Terms

### Game

| English                                                                      | Spanish                                                                                                | Note                                                                                                                                |
| ---------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------ | ----------------------------------------------------------------------------------------------------------------------------------- |
| system; star; star class                                                     | sistema; estrella; clase de estrella                                                                   | `SYSTEM`, `PLANETVIEW_STAR_CLASS`. For the computer's, write "sistema operativo"                                                    |
| planet; planet class; body                                                   | planeta; clase de planeta; cuerpo                                                                      | `PLANET`, `PLANETVIEW_PLANET_CLASS`                                                                                                 |
| moon                                                                         | luna                                                                                                   | The game's label is "Satélite" (`MOON_CAP`), but its texts say luna three times as often, and satélite also means an artificial one |
| asteroid; belt                                                               | asteroide; cinturón                                                                                    | `asteroid_belt` = Cinturón de asteroides; "cinturón" alone is enough                                                                |
| black hole, neutron star, pulsar; binary, trinary                            | agujero negro, estrella de neutrones, pulsar; (sistema) binario, trinario                              | `pc_*`; pulsar without accent                                                                                                       |
| hyperlane, lane; bridge (lane)                                               | hipervía; hipervía puente                                                                              | `concept_hyperlane`. One word for hyperlane and lane                                                                                |
| wayline; wayline network; waystation                                         | línea de paso; red de líneas de paso; estación de paso                                                 | `concept_wayline`, `starbase_waystation_1`                                                                                          |
| wormhole; natural wormhole                                                   | agujero de gusano; agujero de gusano natural                                                           | `concept_wormhole`; "agujero" is fine in narrow labels when the context is clear                                                    |
| wormhole pair; mouth, end                                                    | par de agujeros de gusano; boca, extremo                                                               | `concept_wormhole_pairs`                                                                                                            |
| gateway                                                                      | portal                                                                                                 | `concept_gateway`                                                                                                                   |
| hyper relay                                                                  | hiperrelé                                                                                              | `hyper_relay`                                                                                                                       |
| L-Gate; L-Cluster                                                            | Portal-L, pl. Portales-L; Clúster-L                                                                    | `concept_l_gate`; `l_cluster_chain_title`                                                                                           |
| Gray Tempest, L-Drakes, Dessanu Consonance                                   | Tempestad gris, Dracos-L, Consonancia Dessanu                                                          | `NAME_Gray_Goo`, `nanite_space_dragon_baby_plural`, `NAME_Dessanu_Consonance`                                                       |
| shroud tunnel                                                                | túnel del Velo                                                                                         | `SHROUD_TUNNEL_GALACTIC`                                                                                                            |
| bypass                                                                       | desvío                                                                                                 | `FLEETORDER_LOCK_BYPASS_…`. Covers wormholes, gateways, L-Gates, tunnels. Not "circunvalación" (script tooltips only)               |
| jump; jump drive                                                             | salto; motor de salto                                                                                  | `tech_jump_drive_1`                                                                                                                 |
| starbase; outpost (empire or clan)                                           | base estelar; puesto de avanzada                                                                       | `shipclass_starbase`, `starbase_outpost`                                                                                            |
| station; mining station, research station                                    | estación; estación minera, de investigación                                                            | `STATION`                                                                                                                           |
| megastructure                                                                | megaestructura                                                                                         | `MEGASTRUCTURE`                                                                                                                     |
| stage (megastructure, dig site)                                              | etapa                                                                                                  | `ARCHAEOLOGICAL_STAGE…`. Not fase                                                                                                   |
| site, frame, finished, ruined, damaged, restored, derelict                   | emplazamiento, armazón, completado, en ruinas, dañado, restaurado, abandonado                          | `gateway_0`, `ring_world_2_intermediate`, `ring_world_ruined`, `gateway_derelict`. "en ruinas" needs no agreement                   |
| ring world; section; segment                                                 | mundo anillo, pl. mundos anillo; sección; segmento de anillo                                           | `ring_world_2`, `pc_ringworld_habitable`                                                                                            |
| habitat; major orbital, orbital                                              | hábitat; orbital mayor, orbital (m.)                                                                   | `concept_habitat`, `habitat_major_orbital`                                                                                          |
| orbital ring                                                                 | anillo orbital                                                                                         | `orbital_ring`. A planet's decorative ring is just "anillo"                                                                         |
| deposit                                                                      | depósito                                                                                               | `planet_deposits`                                                                                                                   |
| blocker; clear a blocker                                                     | barrera; despejar                                                                                      | `concept_blocker`, `CLEAR_BLOCKER`                                                                                                  |
| planet feature                                                               | característica planetaria                                                                              | `PLANETARY_FEATURES`                                                                                                                |
| modifier; district; building                                                 | modificador; distrito; edificio                                                                        | `concept_modifier`                                                                                                                  |
| terraforming; terraforming candidate                                         | terraformación; adecuado para terraformación                                                           | `terraforming_candidate`                                                                                                            |
| anomaly; survey, surveyed                                                    | anomalía; sondear, sondeado                                                                            | `SURVEYED`                                                                                                                          |
| dig site, archaeological site                                                | yacimiento arqueológico; short: yacimiento                                                             | `concept_archaeology_site`. excavate, excavating = excavar, en excavación                                                           |
| nebula; turbulent, calm                                                      | nébula; turbulenta, en calma                                                                           | `NEBULA`, `turbulent_nebula`, and the nebula names on the map. Some prose says nebulosa; don't                                      |
| empire; owner; unowned                                                       | imperio; dueño; sin dueño                                                                              | `concept_empire`, `SYSTEM_VIEW_OWNER`. Not propietario                                                                              |
| country                                                                      | país                                                                                                   | the save's word, in the data pages; use imperio wherever the English does                                                           |
| fallen empire; awakened empire; fallen empire zone                           | imperio caído; imperio despertado; zona de imperio caído                                               | `concept_fallen_empire`, `concept_awakened_empires`                                                                                 |
| marauder; marauder empires, clan; nomad empire                               | merodeador; imperios merodeadores, clan merodeador; imperio nómada                                     | `NUM_MARAUDER_EMPIRES`, `NUM_NOMAD_EMPIRES`                                                                                         |
| pre-FTL; pre-FTL civilization; primitives                                    | pre-UL; civilización pre-UL; same                                                                      | `PRIMITIVES`                                                                                                                        |
| precursor; precursor region                                                  | precursor; región de precursores                                                                       | `precursors`                                                                                                                        |
| leviathan, guardian, enclave; holy world, Holy Guardians                     | leviatán, guardián, enclave (m.); mundo sagrado, Guardianes sagrados                                   | `holy_planet`                                                                                                                       |
| traders, curators, artisans, shroudwalkers, salvagers; caravaneers           | comerciantes, cuidadores, artesanos, caminantes del Velo, chatarreros; caravaneros                     | `gov_*_enclave`                                                                                                                     |
| Contingency hub; Horizon Signal; Cutholoid; voidworm; cosmic storm           | centro de la Contingencia; señal del horizonte; cutoloide; gusano del vacío; tormenta cósmica          | `akx.9000.name`, `cutholoid`                                                                                                        |
| United Nations of Earth; Commonwealth of Man                                 | Gobierno de la ONU; Exilio Mancomunado                                                                 | `EMPIRE_DESIGN_humans1`, `_humans2`: names in the empire list. UNE seat = plaza de la ONU                                           |
| capital; homeworld; home system; starting system, position                   | capital (f.); mundo natal; sistema natal; sistema inicial, posición inicial                            | `CAPITAL`, `HOMEWORLD`, `HOME_SYSTEM`, `STARTING_SYSTEM`                                                                            |
| guaranteed habitable worlds                                                  | mundos habitables garantizados                                                                         | `FE_GUARANTEED_COLONIES`                                                                                                            |
| colony, colonised; pop, pops; pop group                                      | colonia, colonizado; población, poblaciones; grupo de población                                        | `concept_pop`; the game counts "300 poblaciones"                                                                                    |
| fleet, ship, army; defence armies                                            | flota, nave, ejército; ejércitos de defensa                                                            |                                                                                                                                     |
| science, construction, colony, transport ship                                | nave científica, nave de construcción, nave colonia, nave de transporte                                |                                                                                                                                     |
| hull; hit points; shipyard; build queue; fleet power; military power         | casco; puntos de casco; astillero; cola de construcción; potencia de flota; poder militar              | `FLEET_POWER`                                                                                                                       |
| flag (empire); emblem; background; independent map colour                    | bandera; emblema; fondo; color independiente del mapa                                                  | `EMPIRE_FLAG`, `BACKGROUND`, `USE_MAP_COLOR`                                                                                        |
| species, trait, origin; Lost Colony, Broken Shackles                         | especie, rasgo, origen; Colonia perdida, Grilletes rotos                                               | `origin_*`                                                                                                                          |
| species page: base species, subspecies, climate preference                   | especie base, subespecie, preferencia de clima                                                         |                                                                                                                                     |
| leader; ruler, heir, envoy; paragon                                          | líder; gobernante, heredero, enviado; parangón                                                         | `LEADER`, `HEIR`                                                                                                                    |
| hire, dismiss (a leader); posting; trait pick                                | contratar, cesar; cometido; selección de rasgo                                                         | `DISMISS`, `ASSIGNMENT`                                                                                                             |
| destiny trait; veteran trait, veteran class                                  | rasgo de destino; rasgo veterano, clase veterano                                                       | `veteran_class`                                                                                                                     |
| ethic, ethics; civic; authority; council seat                                | ética, éticas; principio; autoridad; puesto en el Consejo                                              | `concept_civic`. A seat numbered or named: "puesto del Consejo"                                                                     |
| hive mind, machine intelligence, Wilderness                                  | mente colmena, inteligencia mecánica, Natura                                                           | `origin_wilderness`                                                                                                                 |
| pre-FTL age; tomb world                                                      | edad pre-UL; mundo tumba                                                                               | `stone_age`, `pc_nuked`                                                                                                             |
| galaxy; galaxy shape; size; hyperlane density; crisis strength; victory year | galaxia; forma de la galaxia; tamaño; densidad de hipervías; potencia de la crisis; año de la victoria | `GALAXY_SHAPE`, `NUM_HYPERLANES`, `FE_*`. For a setting use the exact wording of the new-game screen                                |
| costs in the galaxy settings                                                 | Coste de…, Costes logísticos de…                                                                       | The game's own setting names, so "coste" is right there                                                                             |
| astral rift; hyperspace                                                      | grieta astral; hiperespacio                                                                            | `ASTRAL_RIFT`                                                                                                                       |
| mid-game, end-game; scaling                                                  | mitad de juego, fin de juego; progresión                                                               | `FE_MID_GAME`, `FE_END_GAME`, `FE_SCALING_DIFFICULTY`                                                                               |
| mod; playset; DLC                                                            | mod (m.), mods; lote de juego; DLC (m., pl. los DLC)                                                   | Paradox launcher, where the player manages it ("Lotes de juego")                                                                    |
| Ironman                                                                      | modo De hierro                                                                                         | `FE_IRONMAN`. "partida en modo De hierro"; narrow label: "De hierro"                                                                |
| save (file)                                                                  | partida guardada; short: partida                                                                       | `LOAD_GAME_SELECTED_SAVES`. "partida" alone wherever nothing else could be meant                                                    |
| random galaxy                                                                | galaxia aleatoria                                                                                      | galaxia is feminine and known, so no "al azar" here                                                                                 |
| marauder clan's home                                                         | hogar (del clan)                                                                                       | Not sistema natal, which is an empire's home system                                                                                 |
| new game; in game; day one                                                   | nueva partida; en el juego; primer día (as a tag: día 1)                                               | `FRONT_START`                                                                                                                       |
| scenario; static galaxy; campaign                                            | escenario; galaxia estática; campaña                                                                   |                                                                                                                                     |

### Modding words

| English                                                           | Spanish                                                                             | Note                                                                                                                   |
| ----------------------------------------------------------------- | ----------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------- |
| initializer; script; scripted                                     | inicializador; script (m.), scripts; por script                                     |                                                                                                                        |
| effect, event, event chain, event target                          | efecto, evento, cadena de eventos, objetivo de evento                               |                                                                                                                        |
| key (in a file); value                                            | clave; valor                                                                        | the keyboard's key is "tecla"                                                                                          |
| flag (script)                                                     | flag (m.), flags                                                                    | Keep the English. "bandera" is only the empire's emblem, and both show on one page                                     |
| spawn (verb, noun)                                                | aparecer, aparición                                                                 | what the game puts there: "El juego coloca…"; what an initializer makes: "genera"                                      |
| spawn point; spawn weight; spawn chance; usage odds, how often    | punto de aparición; peso de aparición; probabilidad de aparición; frecuencia de uso |                                                                                                                        |
| seat; reserved, 1st Player, enabled seat; weighted for its empire | plaza; plaza reservada, de Primer jugador, habilitada; con peso para su imperio     | Not asiento or puesto                                                                                                  |
| placer, placed by                                                 | quién lo coloca, colocado por                                                       | `prepare.placer.*`                                                                                                     |
| to roll (the game); reroll                                        | generar al azar; regenerar                                                          | "can roll X" = "puede salir X"; "rolled" as a tag = "al azar"; an outcome rolled on day one = "sorteado el primer día" |
| header (scenario); install (noun)                                 | encabezado; instalación                                                             |                                                                                                                        |
| statement (in a file)                                             | instrucción                                                                         | Not sentencia                                                                                                          |
| layout (of a system or map), arrangement (of stars)               | disposición                                                                         | Not diseño (an empire's or ship's design) or configuración                                                             |
| day-one claim; give an empire a precursor; parent (of a body)     | reclamación; asignar un precursor; cuerpo padre                                     |                                                                                                                        |
| the game crashes on load                                          | el juego falla al cargar                                                            | Not se bloquea (freezes)                                                                                               |
| Workshop; submod; launcher; host (multiplayer)                    | Workshop; submod; launcher; anfitrión                                               | `Host`                                                                                                                 |

### The app

| English                                                                      | Spanish                                                                                    | Note                                                                                                           |
| ---------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------ | -------------------------------------------------------------------------------------------------------------- |
| Inspector; dock; tab; section, block                                         | Inspector; panel lateral; pestaña; sección                                                 |                                                                                                                |
| tool strip, tool rail; top bar; status bar                                   | barra de herramientas; barra superior; barra de estado                                     |                                                                                                                |
| layer, legend; lasso, selection                                              | capa, leyenda; lazo, selección                                                             |                                                                                                                |
| brush; height brush; flag brush; paint, erase                                | pincel; pincel de altura; pincel de flags; pintar, borrar                                  |                                                                                                                |
| shape tool; shape; Draw shapes                                               | herramienta de formas; forma; Dibujar formas                                               |                                                                                                                |
| outline; spokes; hollow; swirl                                               | contorno; líneas al centro; hueco; remolino                                                | Not "radios" for spokes: radio is the radius beside it                                                         |
| arrange; spread; gather; symmetry, mirror, n-fold rotation                   | distribuir; separar; agrupar; simetría, reflejo, rotación de orden {n}                     |                                                                                                                |
| counts (of empires, in the header); Update counts                            | cantidades; Actualizar cantidades                                                          | Not recuentos                                                                                                  |
| handle (to drag)                                                             | tirador                                                                                    | Not controlador                                                                                                |
| sparse, dense (density)                                                      | escasa, densa                                                                              | agree with densidad                                                                                            |
| undo, redo; history; changes; undo step                                      | deshacer, rehacer; historial; cambios; paso                                                |                                                                                                                |
| edit (noun); editing                                                         | cambio; edición                                                                            |                                                                                                                |
| issue; error, warning, info; validator                                       | problema; error, advertencia, información; validador                                       |                                                                                                                |
| snapshot, backup; user guide; preview                                        | copia de seguridad; guía del usuario; vista previa                                         |                                                                                                                |
| look; landscape (planet screen)                                              | aspecto; paisaje                                                                           |                                                                                                                |
| My systems; saved system                                                     | Mis sistemas; sistema guardado                                                             |                                                                                                                |
| survey, unsurvey; reveal                                                     | sondear, quitar sondeo; revelar                                                            |                                                                                                                |
| report a bug; report; log                                                    | informar de un error; informe; registro                                                    | The author speaks here as "I": "Solo lo uso para…"                                                             |
| edit turned off; known problem                                               | cambio desactivado; problema conocido                                                      | In the list of what the app can do: función de edición                                                         |
| give systems away; make unowned; marked                                      | entregar; dejar sin dueño; con marca                                                       | "Con marca: {systems}", no agreement                                                                           |
| damaged (part of a save)                                                     | tiene daños                                                                                | no agreement with {entry}                                                                                      |
| system view; galaxy map; points of interest                                  | vista del sistema; mapa de la galaxia; puntos de interés                                   |                                                                                                                |
| pin, unpin; pinned searches                                                  | fijar, dejar de fijar; búsquedas fijadas                                                   |                                                                                                                |
| lock to, unlock (a body's position); anchor (of a zone)                      | anclar a, desanclar; sistema ancla                                                         | a locked precursor is "bloqueado"                                                                              |
| component; island; split galaxy                                              | componente (m.); isla; galaxia dividida                                                    |                                                                                                                |
| connect; join; link, unlink                                                  | conectar; unir; vincular, desvincular                                                      | connect hyperlanes, join islands, link pairs and zones                                                         |
| cut; isolate; prevent, allow (a lane)                                        | cortar; aislar; bloquear, permitir                                                         |                                                                                                                |
| add; remove; delete                                                          | añadir; quitar; eliminar                                                                   | `ADD`, `REMOVE`. remove = take off something (flag, modifier, belt); delete = out of the file (system, planet) |
| place; move; rotate; swap; tilt; pan; zoom; snap to 15°                      | colocar; mover; girar; intercambiar; inclinar; desplazar; acercar o alejar; ajustar a 15°  |                                                                                                                |
| height; flat, flatten; raise, lower; smooth; ripple                          | altura; plano, aplanar; elevar, bajar; suavizar; ondas                                     |                                                                                                                |
| orbit line; ambient object; model; skin, look                                | línea de órbita; objeto ambiental; modelo; aspecto                                         |                                                                                                                |
| inner radius; core radius; game units                                        | radio interior; radio del núcleo; unidades del juego                                       |                                                                                                                |
| game data; load, reload; default; reset                                      | datos del juego; cargar, recargar; predeterminado; restablecer                             |                                                                                                                |
| Open, Save, Save as…, Close; Cut, Copy, Paste, Select all                    | Abrir, Guardar, Guardar como…, Cerrar; Cortar, Copiar, Pegar, Seleccionar todo             |                                                                                                                |
| Cancel, Apply, Done, Continue, Browse…; Discard, Overwrite, Dismiss, Not now | Cancelar, Aplicar, Listo, Continuar, Examinar…; Descartar, Sobrescribir, Ocultar, Ahora no |                                                                                                                |
| right-click, double-click, drag, drop, hover; tick, untick                   | clic derecho, doble clic, arrastrar, soltar, pasar el cursor; marcar, desmarcar            | "haz clic derecho en"                                                                                          |

## 4. Don't translate

- Product and mod names: Stellaris, Stellaris Galaxy Forge, Paint a Galaxy, Reserved Spawns, Local Cluster, Steam, Steam Workshop, Steam Cloud, GitHub, Paradox, and the tag PaG. No article before Galaxy Forge; "el mod Paint a Galaxy".
- The trait names "Reserved Spawn Sol" and "Reserved Spawn: {trait}": the player has to find them in the mod by that name.
- File names, paths, extensions and anything in backticks: gamestate, `static_galaxy_scenario`, `gameDataPath`, `setup_scenario`. Also {file}, {line} and floor(distance).
- Script keys and their values: yes/no when they are values of a key (`galaxy.header.note_random_hyperlanes`), capped, random_list, event ids.
- Keyboard: Ctrl, Alt, Shift, Enter, Esc, Tab, Home, WASD as in English, because {key} brings English names and must match. Join with "+": "Shift+clic". Write "flechas" for arrows. Latin American keyboards say Shift and Enter; the game says Mayús, don't mix.
- Seat names: letters A–Z stay, and Alpha to Omega stay, because the mod's traits use them.
- Planet, system, empire, class and deposit names arrive from the game. Sol and Earth in the app's own sentences are Sol and la Tierra; Alpha Centauri is Alfa Centauri (`NAME_Alpha_Centauri`).

## 5. Traps

1. **Save** is the verb (Guardar: `chrome.file.save`, "Save anyway" = Guardar de todos modos) and the noun ("The save needs {mod}" = La partida necesita {mod}). "Save to open at this line" = "Guarda para abrir en esta línea".
2. **Fit** has three readings. `chrome.view.fit_all`, `galaxy.next.fit`: frame it on screen, "Encuadrar todo". `overlays.fe_zone_fit.*`, "Fit zones…": put zones where there is room, "Colocar zonas…". "No star class fits these systems": is suitable, "Ninguna clase de estrella sirve para…".
3. **Clear** has five. Clear a selection, search or list: "Borrar" or "Quitar la selección". Clear a blocker: despejar. `edits.ring_world.clear` "Clear system": vaciar el sistema. "keep the ring clear", "clear spot": libre. "to clear it" in `validation.recompute`: to make the issue go away, "para resolverlo".
4. **Flag**: `entity.country.flag*` and `edits.flags.*` are the empire's bandera; `flags.*`, `edits.flag_picker.*`, `edits.flag_card.*` and the flag brush are script flags. "timed" flags are "temporales".
5. **Cut**: hyperlanes are cut through; planets are cut to the clipboard (`edits.planet_move.cut*`, `chrome.cut_bar.*`). Cortar serves both, but "{planets} cut" is "En el portapapeles: {planets}", never a deletion.
6. **Star, point, turn** in `shapes.*` are geometry: estrella, punta (of a star), vuelta (of a spiral arm). Elsewhere star is the body, "points" are positions (puntos) and turn is giro.
7. **Station, stage, level, scale**: `map.system.level` and `core.field.level` are nivel; "Stage {index} of {count}" is etapa, not escenario; "Cutholoid scaling" is a difficulty progression, not a size.
8. **Verb or noun in lane messages**: in `ops.clause.wayline_ends` "ends" is a verb ("la línea de paso entre ellos termina"); in `errors.op.lane_ends_disagree` and "Only one end is written" it is extremo.
9. **"left"** in "{systems} left out", "{n} left" means omitted or remaining, never izquierda. `selection.position.turn_left` is izquierda. In `ops.clause.left` it is the verb to leave.
10. **None, Other, All, Random** have no noun beside them. Look at the key: flags ninguno, zones ninguna, "Other stars" otras, "Other…" editor otro. If unsure: "Sin …", "Al azar", "Todo".
11. **In game / in-game**: "your in-game Marauder Empires setting" is a setting on Stellaris's new-game screen: "el ajuste Imperios merodeadores de la partida". "this map will break in-game" is "en el juego".
12. **Placed/seat/start**: "starting position" (posición inicial) is for Prepare; "seat" (plaza) is a marked system on the map; "start" as noun (`prepare.choice.une_seat`) is inicio. Don't merge them.
13. **"Keep"**: "Keep Sol" = Conservar Sol; "keep the ring clear" = mantener libre; "Keep leviathans … away from" = Mantener los leviatanes lejos de; "create and keep open" = crear y dejar abierto.
14. **"its"**: su is ambiguous in Spanish. When two things are named, repeat the noun: "Its colony goes with it" = "La colonia del planeta también se elimina".
15. **Action fragments**: `errors.action.*` goes after "para" in `errors.no_game_data` ("carga los datos del juego para {action}"), so infinitive: "añadir un hábitat". `errors.doing.*` and `errors.reason.*` are lower-case clauses put in other sentences; keep them without a full stop.
16. **"{what} in {system}"** in `validation.bypass_shared`: desvío, portal and hiperrelé are all masculine, so "El {what}" is safe there. `core.entity.*` and `entity.kind.*` mix genders, so no article before {kind}.
