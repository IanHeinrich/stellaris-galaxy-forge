# Stellaris save format notes

Notes on the `.sav` format as Stellaris 4.4 to 4.6 write it, with
examples from the sample saves in `testdata/`. The install is covered in
[game-data-notes.md](game-data-notes.md).

## Container

- A save is a zip (deflate) with exactly two root members, `gamestate`
  then `meta`, and DOS-epoch timestamps. Zipping a folder instead breaks
  the save.
- The members are always plain text, Ironman saves included. There is
  no signature or checksum, and the game loads edited saves.
- `cheated_on_save=yes` marks console use. Achievements depend on the
  game and mod checksum and on console use. Editing the save does not
  affect them.
- `meta` repeats the `gamestate` header: `version`, `name`, `date`,
  `required_dlcs`, the player flag, `meta_fleets` and `meta_planets`.

## Text

- Lines end in LF and are indented with tabs. The text is ASCII, with
  no BOM, no CR and no `#` comments.
- A quote inside quoted text is written `\"`, as in the species bio
  `species_bio="Their homeworld, \"Meridia's Light,\" is …"`. The text
  ends at the first quote with an even number of backslashes before it.
  Of 1,115 local saves, 33 from two campaigns hold a backslash, all of
  them `\"` in a bio. No save has shown how the game writes a backslash
  the player typed. Game scripts write one as `\\`, so the editor reads
  and writes it that way.
- The grammar is Clausewitz: `key=value`, `key={ ... }` and nesting.
  Statements are separated by any whitespace, not by lines. All of
  these occur:
  - several pairs on one line, as in
    `0=shipyard\t\t\t\t1=solar_panel_network\t\t\t}`
  - tabs after `=`, as in `last_bombardment=\t\t\t"0.01.01"`
  - a block on the next line, as in `hyperlane=\n\t\t{`
  - inline blocks, as in `random={ 0 3366986288 }`
  - quoted keys, as in `"tech_lasers_1"="1"`
  - lists mixing bare scalars and blocks, as in
    `intel={ { 24 { intel=0 ... } } }`
  - scalar lists with a trailing space, as in `{ 54 55 56 }`
- **Indentation is unreliable.** Inside `colony` the game writes `22=`
  at column 0 at depth 3. Depth comes from counting braces and nothing
  else.
- Duplicate keys are normal at every level, and their order matters.
  `nebula=` and `saved_event_target=` repeat at top level, and a system
  repeats `planet=748 planet=749 ...`.
- Lists of anonymous objects are all laid out the same way. The `{` is
  followed by a newline and a line holding only indentation. After that,
  each entry is followed by a line holding a single space.

  ```
  \t\thyperlane=
  \t\t{
  \t\t\t
  \t\t\t{
  \t\t\t\tto=752
  \t\t\t\tlength=33
  \t\t\t}
  \x20
  \t\t}
  ```

- Saves from 3.4 to 3.9 put every block's opening brace on its key's
  line, and they have no indentation-only line. Each entry after the
  first starts with a single space. 3.10 onwards writes the shape above.

  ```
  \t\thyperlane={
  \t\t\t{
  \t\t\t\tto=398
  \t\t\t\tlength=37
  \t\t\t}
  \x20{
  \t\t\t\tto=386
  \t\t\t\tlength=19
  \t\t\t}
  \x20
  \t\t}
  ```

- Scalars are integers, decimals, quoted strings, `yes`/`no`, bare
  identifiers such as `none`, `planet` and `not_set`, and dates written
  as `"2206.11.16"`. Decimals are written to 5 places with trailing
  zeros stripped, and never with an exponent: `-333`, `-144.22`,
  `-339.74518`.
- The null reference id is `4294967295`, which is u32::MAX, as in
  `origin=4294967295`.
- Some ids in species, ship designs and orbitals carry high bits, such
  as `16777219` (2^24 + 3) and `2868903937`. Treat ids as `u64`.
- The engine resolves these name format keys in code, not through
  localisation: `%ADJECTIVE%`, `%ADJ%`, `%SEQ%` and `%ACRONYM%`. The
  `base` variable of `%ACRONYM%` renders as the initials of the
  capitalised words, so "United Nations of Earth" becomes "UNE".

## Dates

- The game's years have twelve months of 30 days, so 360 days.
- The current date is `date` at the top of `gamestate`, and `meta`
  repeats it.
- Nearly every date is quoted, `"2206.11.16"`, as the value of a key or
  an item of a list such as `diplo_action_dates`. The month and day
  always have two digits, and the year has no leading zeros. A year can
  be negative: a 4.5.1 save has the leader birthday `"-124416.06.28"`.
  4.x saves put tabs between many a key's `=` and its date, as in
  `date=\t\t"2200.01.01"`; 3.4 doesn't.
- The votes in `resolution/<id>/voting` are bare dates, `67=2346.12.02`,
  from 3.7 to 4.6. A 4.5.2 save at 2458 holds 501. No other bare date
  turned up in 293 local saves from 3.4 to 4.6.
- A number in a `flags` block counts hours from `-5070.07.21`, so
  `2200.01.01` is `62808000` and each day adds 24. The `flag_days` beside
  a `flag_date` is a countdown.
- `unformable_since` on a pop faction counts days from `0.01.01`: it is
  `885139` in a save at 2458.12.10, which is day 885219. It was seen in
  4.5.2 and 4.5.4 saves only, and nothing else uses the key.
- A cosmic storm's `hash` looks like a day too, `868987` in the same
  save, but it is the storm's id: the countries that met the storm list it
  in `num_unique_cosmic_storms_encountered`.
- No other number was found to be a date. Countdowns are in days and
  count down as the game runs, such as `days_left`, a `timed_modifier`'s
  `days`, a leader's `cooldown` and `lock_remaining_days`.
  `mid_game_start`, `end_game_start` and `victory_year` in `galaxy` are
  years after 2200.
- Three quoted dates mean "never":
  - `"0.01.01"`, such as the `last_bombardment` of a planet never
    bombarded. A 4.5.1 save at 2475 holds 33,124 of them.
  - `"-5070.07.21"`, hour 0, such as an unused astral action. The same
    save holds 28,996.
  - `"9999.01.01"`, the `return_date` of a fleet that isn't coming back.
- A leader's `age` is the age on the day in its `date`, so the age now is
  `age` and the whole years since then. A hired leader has `age=0` and
  its birthday in `date`.
- The game counts `years_passed` from 2200, not from a date in the save.
  In a 4.6.2 save moved 98 years on to 2299.12.28, with every date and
  flag, `years_passed > 98` was true and the leaders kept their ages.
- A name the player typed can read as a date. Names and other text stand
  under `name`, `key`, `value`, `effect`, `origin` and `original_owner`,
  and under keys ending in `_name`, `_names`, `_variables`, `_text` and
  `_bio`. The one date seen under any of these is in a notification's
  text: a top-level `message` has the variable `key="DATE"` or
  `key="TIME"` with a `value` such as `"2446.05.06"`, the day of an
  election or the end of a ruler's term.

## Top-level sections (by bytes)

A brace scan that ignores braces inside quotes, and doesn't take `\"`
for the end of one, splits the file into top-level statements and
leaves nothing over. In a typical save, planets take 22.0% of the bytes, ships 18.6%, ship_design 17.5%,
country 17.3%, fleet 8.3%, construction 4.4%, galactic_object 2.5%,
ambient_object 1.6%, deposit 1.5%, leaders 1.4%, pop_jobs 1.0% and
army 0.7%.

The top level holds these counters: `last_created_species_ref`,
`last_created_country`, `last_created_system`, `last_created_fleet`,
`last_created_ship`, `last_created_leader`, `last_created_army`,
`last_created_design` and `last_created_ambient_object`. There is none
for planets or deposits.

## Galaxy

- Systems live in `galactic_object={ <id>={ ... } }`, with ids
  contiguous from 0. Every system has `coordinate`, `planet`,
  `star_class`, `storm`, `inner_radius`, `outer_radius`, `sector`,
  `initializer`, `starbases`, `index` and `name`. These keys are
  optional: `hyperlane`, `flags`, `asteroid_belts`, `fleet_presence`,
  `discovery`, `ambient_object`, `init_parent`, `colonies`,
  `timed_modifier`, `bypasses`, `megastructures`,
  `has_access_to_relay_network`, `natural_wormholes`, `aura_presence`,
  `inhibitor_owners` and `ftl_inhibitor_presence`.
- `hyperlane=` always comes straight after `star_class=`. A system with
  no lanes has no `hyperlane=` at all.
- Lanes are symmetric. Each lane is stored on both endpoints as
  `{ to=N length=L [bridge=yes] }`. Lanes from the generator have
  `length = floor(euclidean distance)` as an integer. Lanes made by
  scripts and events carry the exact distance as a decimal, as in
  `length=14.03876`. An edit keeps the form of the entry it rewrites,
  and a new lane uses the integer form.
- The game takes `length` as the lane's travel cost and trusts it. A
  lane set to 200 across a 33-unit gap makes the pathfinder detour. So
  lengths are recomputed when a system moves, and an override on a
  single lane has a real effect.
- The game writes duplicate lane entries. 708 lists `to=154` twice, and
  154 lists `to=708` twice. The validator raises one note per duplicated
  pair, and removing a lane removes every matching entry. The untouched
  sample gives two `lane_duplicate` notes, one `system_isolated` warning
  and no errors.
- A system with no lanes is legal. It loads, it draws without lanes,
  and time passes without error. Cutting a lane under a fleet in
  transit is safe. The fleet finishes its jump, and later routes avoid
  the lane.
- Fleets' stored routes across cut lanes are safe on a late save too. A
  4.5.2 save from 2473 with 11 lanes cut, under 15 fleets whose
  `movement_manager.path` crossed them, loads and runs.
- A lane-less system at one end of a wormhole pair counts as connected.
  The wormhole names both ends and works from the start, so the system
  raises no `system_isolated` warning and sits in the same component as
  its partner. In the sample, 789 reaches 788 through the wormhole,
  which leaves 790 as the only system nothing reaches.
- A gateway reaches the other open gateways. It connects a lane-less
  system only when another gateway is open somewhere else. An L-Gate
  reaches the L-Cluster once the L-Gates are open, and a save may never
  have got that far. So a lane-less L-Gate system stays a note.
- `bridge=yes` is set on both ends of the connector lanes the generator
  adds to join pockets it generated locally. The sample has 125 of
  these undirected lanes, and 3 of them are cut edges.
- The game draws `x` increasing to the left and `y` increasing
  downwards, so Sol at `(397, -180)` sits top-left. The camera applies
  those signs.
- `galaxy_radius=499.9288` sits at top level.
  `galaxy={ core_radius=112.5 ... }` holds the generation settings.
- The template, shape, empire counts and other generation settings in
  the `galaxy` block are read once, when the galaxy is made. Others are
  read while the save is played. The saves hold no copy of the
  difficulty modifiers. After an edit the game's triggers read the new
  value: `is_difficulty` gave 6 for `grand_admiral`, and
  `check_galaxy_setup_value` gave a crisis strength (`crises`) of 25, a
  technology cost of 3 and a fallen empire strength of 2 (4.6.2). The
  other settings the editor offers were edited in the same save, all but
  the 3.x `logistic_ceiling` and `difficulty_adjusted_ai_modifiers`. The
  game loaded it without new errors and the block was unchanged after
  three months. The player's orbital mining income last month was 10,
  against 15 in an unedited control, but with 29 settings changed at
  once that has no known cause. What the other settings then do was not
  seen: the crisis type, `scaling`, `aggressiveness`, tradition cost and
  the storm, void worm, cutholoid, logistics, capacity, growth and
  ideology numbers.
- `mid_game_start`, `end_game_start` and `victory_year` count years from
  2200. A victory year already reached loads. The end-of-game screen
  comes on the next day played, and Continue works (4.6.2, with
  `victory_year=1` in 2201). The slider's tooltip says the year ends the
  game only with no active endgame crisis or War in Heaven, and that its
  highest value, 1050 in `VICTORY_YEAR_MAX`, turns timed victory off.
  With mid game at 2201 and victory at 2600,
  `mid_game_years_passed >= 0` was true. `crisis_type=contingency` and
  `crises=0.25` written into a running game are still in the block when
  the game saves again (4.6.2).
- The block differs by version. 3.4 writes `scaling=no`, where saves from
  3.7 on write `scaling_off`, and `logistic_ceiling`, where 4.x writes
  `logistic_ceiling_v2`. 3.4 has no storm, void worm, cutholoid, tradition
  or naval keys, and 4.6 adds `ideologies_enabled` and
  `ideology_reach_scaling`. In 3.4 and 4.4 the block also holds the
  `design={ ... }` entries, after its settings.
- Everything inside a system has `coordinate={ x y origin=<system id> }`,
  relative to the star at (0,0). That covers planets, fleets, ambient
  objects, wormhole endpoints and megastructures. Only
  `galactic_object`, `nebula` and `clusters` are absolute, with
  `origin=4294967295`.
- A system's height above the galactic plane is `visual_height`, the
  last key of its `coordinate`. Galaxy generation writes `3.65056` on
  every system, and systems spawned later by script have `4.31213` (one
  in the 4.5 sample has `5.11847`). The editor writes `3.65056` on a
  system it adds, so it sits with the generated ones. 3.x saves leave
  the key out of most systems: the 3.4 sample has none. The game draws
  the value. A star set to 150 or 1000 rises above the plane, its lanes
  run to it in 3D, its name and icons move with it, and a line drops
  from it to a small hexagon on the plane. Negative values sink the
  star. Edited values survive an in-game save and a month of play
  unchanged (4.5.1). An exact `visual_height=0` does not: the game
  replaced it on load with `-4.57298`, so 0 reads as unset and an edit
  writes `0.00001` instead.
- The galaxy map draws `visual_height` at half scale: a star with 100
  stands 50 units above the plane, in the units of `x` and `y`. The
  plane hexagons sit at height 0. The camera starts 33° from straight
  down, and right-dragging moves it between the `GALAXY_MIN_PITCH` and
  `GALAXY_MAX_PITCH` defines (30° to 85° above the plane). Zooming does
  not change the angle. These come from fitting a camera to a 4.5.1
  screenshot of 23 points with known positions, to within 1.5 pixels.
- Moving a system changes its own `x`/`y` and the `length` of each of
  its lanes, on both ends. Nothing inside the system moves. The game
  keeps the moved system's lanes, still joined to the old neighbours.
- A planet's `orbit` is its orbital radius, and its `x`/`y` are the
  current point on that orbit. A moon has `moon_of=<planet>` and an
  `orbit` around its parent, and its coordinates are relative to the
  system. The reliable radius is the distance from the body's point to
  its parent's, or to the centre without one: `orbit` is usually within
  0.01 of it, but some bodies sit up to 0.8 off, an astral scar stores
  `orbit=0` while sitting far out, and one planet in the 4.4 sample
  stores a negative `orbit`. No angle is stored. A moon keeps its
  `moon_of` after the game deletes the planet, so the key can name a
  `none` slot (4.5 sample, system 40).
- A planet orbiting a star is written like a moon of it: `moon_of=<star>`
  and its id in the star's `moons`, but with no 512 in `binary_flags`.
  In Alpha Centauri (4.4 sample, system 278) the companion star 327 has
  `moons={ 328 329 }`, with `binary_flags=73` and `321`. None of the 200
  bodies of the 4.4 sample whose `moon_of` is a star has 512. A few name
  the star at the centre (4.5 sample, system 76's asteroids name 1270);
  they orbit the centre.
- A planet belongs to the system whose `galactic_object` entry lists it
  as `planet=<id>`, and its `coordinate.origin` names that system. Each
  moon has its own `planet=` line and `origin`. A colonised planet or
  moon names its colony with `colony=<id>`, and its system lists that id
  in `colonies={ }`, written right after `index`. The list is in the
  order the colonies came, not sorted: system 40 of the 4.5 sample lists
  `30 4`, the colonies of its moons 58 and 59,
  and a system without a colony has no `colonies` at all: 26 of the 4.5
  sample's 601 systems have one. A colonised planet has `owner` and
  `controller`. An uncolonised planet with a mining or research station
  has `controller` and `shipclass_orbital_station` but no `owner`, and a
  bare one has neither, even in an owned system. Pops, jobs, armies,
  deposits and the country's capital name the planet or the colony, not
  the system.
- A planet's `shipclass_orbital_station=<id>` names the fleet of its
  mining or research station; the null id means it has none. The fleet
  lists one ship, orbits the planet through
  `movement_manager.orbit.orbitable.planet`, and names its system in
  `movement_manager.coordinate`, a point beside the planet's, and in
  `combat.coordinate`, which stands at 0,0. Its other coordinates
  (`combat.start_coordinate`, `mia_from`, `movement_manager.target`,
  `target_coordinate` and `last_ftl_jump.from`) have the null origin.
  The ship's `coordinate` and `target_coordinate` both hold the fleet's
  point. The system lists the fleet in `fleet_presence={ }`, written
  after `init_parent`, or `initializer` when there is none, and absent
  when no fleet is there (both samples, all 178 and 323 stations). The
  game does not move a fleet whose planet moved to another system: the
  planet shows as mined while its station stays in the old system. A
  station moved with its planet into another empire's system passes to
  that empire in game (4.5.1).
- An occupied planet moved to a system of its owner, of its occupier or
  of nobody keeps its owner, controller, occupation armies and governor
  through a month. In a third empire's system it passes to that empire
  at the month's turn, with its armies and governor gone and stability
  at 30 (4.6.2).
- A fleet's in-system axes run the way the galaxy's do. For a fleet
  leaving its system, the bearing from the centre to the first node of
  `movement_manager.path` is the galaxy bearing to the next system (all 61
  such fleets in the 3.4, 4.4, 4.5 and 4.6.2 saves measured).
- Any fleet parked at a body names it in
  `movement_manager.orbit.orbitable.planet` and has `state=move_idle`.
  Its `movement_manager.coordinate` stands at a fixed offset from the
  body's point, and its ships' `coordinate` and `target_coordinate`
  stand round it. In a 4.5.2 save, all 3,075 such fleets were
  in their system's `fleet_presence`. Mining and research stations stand
  at (a, a) or (−a, −a) from their body, and a system's starbase at
  (a, −a), whether it orbits the star or a planet (5 starbases orbit a
  planet in the 4.5 sample). An Orbital Ring is a starbase whose station
  fleet stands exactly on its planet's point, with `visual_height=-150`
  added to the coordinate. The planet names that fleet in
  `orbital_defence`.
  `combat.coordinate` is where the fleet last fought, at 0,0 for one
  that never has. A fleet on its way has another `state` (`move_system`,
  `move_wind_up`, `move_galaxy`) and stands wherever it has got to. The
  game does not re-anchor a parked fleet on load: after a body moves in
  its system, its stations and Orbital Ring stay at the old point
  (4.5.2), so the editor moves them with it.
- An idle fleet's `movement_manager` has `state=move_idle`, a `path` that
  holds only `date`, and `target.coordinate` and `target_coordinate` at
  0,0 with the null origin. `orbit` is empty, or names what the fleet
  orbits in `orbitable` as a `planet`, a `starbase` or an `astral_rift`,
  with an `index` that is -1 for a station. The point is in
  `movement_manager.coordinate`, and every ship's `coordinate` and
  `target_coordinate` has the same origin as its fleet's.
- What sends a fleet somewhere is `current_order`, the queued `order`, the
  `auto_movement` of a roaming monster and the `actions` of a guardian's
  script, begun once `properties` (`settings` in 4.4) holds
  `action_initialized=yes`. An Elderly Tiyanki moved to another system
  with its `auto_movement` left in place was given a path home by 4.6.2.
- A fleet missing in action stands at a point of the galaxy, with the null
  origin, `randomized=yes` and a `visual_height`, and is in no system's
  `fleet_presence`. It has a `return_date`, `mia=yes` in its `settings` or
  `properties`, and the point it left in `mia_from`. The 4.4 sample's
  fleet 557 is one.
- A system's `aura_presence` and `ftl_inhibitor_presence` list ships, not
  fleets: those in it with an aura, and the starbases' that stop a fleet
  passing. Both follow `fleet_presence` and are absent when empty. On load
  4.6.2 drops the ids of ships that are gone, and the key with its last id.
- A fleet that follows or merges into a fleet that is gone drops the order
  within a day, as it does when the game destroys that fleet (4.6.2).
- A mobile fleet names its row of the top-level `fleet_template` table in
  its own `fleet_template`, and the row names it back in `fleet`. The
  owner lists the row in `fleet_template_manager={ fleet_template={ } }`,
  whose inner list goes with its last id. A station has no template. The
  game tombstones a fleet's template with the fleet.
- A transport names its army in `army=<id>`, one to a ship. The army names
  the ship in `ship` in place of a `colony`, and is in no colony's `army`
  or `spawned_armies`. A general is the army's `leader`, as an admiral is
  a ship's.
- When 4.6.2 removes an outpost it makes the starbase, its queue, its
  fleet and its ship tombstones, writes the null id over the starbase in
  the system's `starbases` and the owner in a `previous_owner` before that
  list, and drops the star's `orbital_defence`. The first place in
  `starbases` is the owning starbase's: a system with a waystation and no
  owner has `{ 4294967295 63 }`.
- A body with no colony loses `controller`, and its place in the country's
  `controlled_planets`, with its last station fleet. It keeps them while
  either `shipclass_orbital_station` or `orbital_defence` names another.
- An outpost is a row in each of four tables. The starbase has
  `level="starbase_level_outpost"`, a queue in `build_queue`, the null id for
  `shipyard_build_queue`, an empty `orbitals` and its ship in `station`. The
  ship names the `fleet`, and the fleet, of `ship_class=shipclass_starbase`,
  lists the ship. The queue is a row of `construction.queue_mgr.queues` with
  `owner=<country>`, `location={ type=0 id=<ship> }`, `simultaneous=1` and
  `type=starbase`, the same in 4.4, 4.5 and 4.6. A 4.6 starbase also writes
  `design_required_components`, the number of `required_component` lines in
  its design, which is 3 for an outpost.
- An outpost stands at (d, −d) from its star, with d = 11.7 + 0.33 × the
  star's `planet_size`, on all 116 outposts of the 4.4, 4.5 and 4.6 samples
  and a 4.6.2 save. The ship and the fleet repeat the coordinate, and the
  fleet's `movement_manager` is `move_idle` in orbit of the star. The star is
  the first `planet` the system lists. It names the owner in `controller` and
  the fleet in `orbital_defence`, and the owner lists the star in
  `controlled_planets` and the fleet in `owned_fleets` and
  `sensor_range_fleets`.
- The game builds a missing queue on load, but gives a starbase's
  `owner=4294967295` and never corrects it. The outpost's upgrade button then
  says "You are not the owner" for good (4.6.2), so the editor writes the
  queue.
- An outpost's starbase and ship name a `ship_design` row of their own, which
  no country lists. All 116 outposts above have one each. The editor names the
  design in the owner's `ship_design_collection` whose `ship_size` is
  `starbase_outpost`, and 4.6.2 replaces it with a copy on load. The ship
  writes the design's sections, with a `weapon` for each component in no
  utility slot. Nomad empires have no such design in the 4.6 sample, and
  neither does one 4.5 country. The game works out the ship's maximum hull,
  shields and armour on load.
- A nomadic empire doesn't keep a system in 4.6.2, whose scripts say "Nomads
  cannot own systems at all". An AI nomad's outpost with its queue was gone
  within 100 days. The game deleted all four rows and wrote the empire as the
  system's `previous_owner`. One with an ownerless queue was still there after
  150 days. The game paints no border for a nomadic empire.
- A fleet says it is a station in `properties` from 4.5 and in `settings`
  before that. Fleet and ship coordinates end with `randomized=no` in 4.6
  and not in 4.4 or 4.5.
- Fleets orbiting a starbase that goes keep naming it in
  `movement_manager.orbit.orbitable.starbase`. Two did after 3 months in
  4.6.2, without harm, so the editor leaves them.
- An arkship is a ship with a colony aboard and a starbase whose station it
  is. The ship holds `colony`, `build_queue` and `colonize_date` as a planet
  does, and the colony names it in `carrier={ type=ship reference=<ship> }`.
  The colony is in its owner's `owned_planets` and `controlled_colonies`, and
  nothing of it is in `controlled_planets`. The system the ship stands in
  lists it in `ship_colonies`, after `index`, and not in `colonies`. A
  starbase of type `sarkship_capital` is its empire's capital. The others
  are `sarkship_civilian`, `sarkship_military` and `sarkship_scientific`.
- A dig site nobody digs has the null id in `excavator_fleet`, and an
  astral rift nobody explores has it in `explorer_fleet`.
- An astral rift being explored has `status=in_progress`, or `event_choice`
  while a chapter's event waits for an answer, and names the fleet, its
  leader and its country in `explorer_fleet`, `leader` and `explorer`. In
  two games a rift left halfway has `status=waiting_for_explorer` and the
  null id in all three, with its `log`, `clues`, `events` and `event_choice`
  kept. An `aborted` rift keeps `leader` and `explorer`. When the game loses
  the fleet it leaves the rift `in_progress` naming it, and the rift gets no
  further: one stood still from 2406 to 2464. The editor writes the
  waiting shape, which has not been tried in game.
- An astral rift has an `owner` only while `shipclass_orbital_station` names
  a station. In every save here the two are null together.
- Planets, deposits and construction queues are slot tables. An id is
  `slot | generation<<24`, and the table is sorted by slot. A dead slot
  keeps its old id as `<id>=none`. When the game reuses a dead slot, it
  raises the generation by one.
- Two live entries in one slot crash the game while it loads. It reads the
  second entry's `{` as a malformed token and stops reading the table
  there. Tested on 4.6.2 with deposits, planets and megastructures, one
  added a generation on beside a live one. Bypasses do the same on 4.5.2.
  Other slot tables are untested.
- System ids have no generation and no gaps. A gap crashes the game on
  load, so a new system takes `last_created_system`+1.
- A removed system's `<id>=none` is not a gap. Its id must leave every
  `clusters` block's `objects`, or the game crashes on load. Tested on
  4.6.0 only.
- 4.6.0's `remove_system` does not tombstone the system at once. In eight
  saves made the same day, the system and all its planets are still live
  entries. The system has lost its lanes and left its sector and the
  `clusters`, the natural wormhole had lost its bypass row, and colonised
  planets have lost their `colony` key and left their owners'
  `owned_planets`. The starbases, fleets, colonies and megastructures are
  still live. Reloading that state crashes about a month in when a normal
  empire's starbase, stations and owned megastructure are left. Which of
  the three does it is not known. A month on, the system and its planets
  are `<id>=none`, and the game has tombstoned or erased
  the colony and its pops, jobs, districts, armies and queues, every
  starbase with its station ship and fleet, every fleet in the system with
  its ships and their leaders, each megastructure row and its bypass, a
  natural wormhole's bypass and its partner's, and a pre-FTL country whose
  homeworld it held, with that country's leaders, situations and spy
  networks. The owners lose the ids from `owned_planets`,
  `controlled_colonies`, `controlled_planets`, `owned_armies`,
  `owned_fleets`, `sensor_range_fleets`, `owned_megastructures` and
  `owned_leaders`, a council seat loses a gone leader's `leader`, other
  countries lose their `relation` with the gone country, and its sector
  loses the id. A dig site on its planets becomes a tombstone, and a cosmic
  storm's cluster `objects` lose the id (its `path` did not name it).
  Deposits lose their holder; intel, survey lists, `hyperlane_systems` and
  `usable_bypasses` catch up later. Saved event targets naming what went
  stay as they are, and a fleet elsewhere headed there, or whose last jump
  came from it, keeps its course until the game turns it back within the
  month.
- A player reported a save with 1667 systems and
  `last_created_system=4294967295`, the null id. What wrote it is unknown:
  none of 981 saves from 3.4 to 4.5.2 here has it. The game takes the id
  from the table: on a save with 601 systems and the null id, a system
  spawned by script took 601, and the re-save holds
  `last_created_system=601`. A new system takes the number of systems when
  their ids hold no gap.
- When the game removes a deposit, its entry becomes `<id>=none` in
  place, even when it is the table's last entry. The id also leaves the
  planet's `deposits={ }`, and the key goes when its last id does. No
  save holds an empty `deposits`. In 4.x, `deposits` is the last key of
  a planet entry. A station over a removed deposit stays and produces
  nothing.
- A colony's deposits change the same way. Nothing else is rebuilt on
  load: the game catches up on the next month tick (4.5.1). It
  demolishes districts over a cap the deposits lowered, removes zones
  and buildings whose deposit is gone, and drops a construction item
  whose `buildable_clear_deposit_blocker` names a removed blocker, with
  no refund. District caps aren't in the save. A finished terraform
  retypes the planet's deposits in place, added ones too. So the editor
  writes only the entry and the planet's list, on a colony as elsewhere.
- When the game removes a planet (`remove_planet`), its entry becomes
  `<id>=none` in place and its `planet=` line leaves the system. Planet
  57 of the 4.5 sample is one. At load the game strips a deposit's
  `deposit_holder` that names a dead planet, and it plays on with a
  moon whose `moon_of` names one, a parent whose `moons` lists a dead
  moon, and survey lists and orphaned construction queues that name
  one (4.5.1). The editor deletes a planet with the tombstone and the
  line alone. It takes the moons too, and a moon deleted on its own
  leaves its parent's `moons`.
- A planet deleted with its colony still standing crashes the game on
  load. The colony's `carrier` and its pop groups reach the dead planet
  (4.5.1).
- A colony whose planet has lost its `colony` key loads, and the game
  doesn't put the key back. The colony has no amenities or free housing,
  and its stability fell from 97 to 8 in three months (4.6.2). I haven't
  tried a planet whose `colony` names a different colony.
- `destroy_colony` keeps the planet. It loses `owner`, `controller`,
  `colonize_date` and `orbital_defence`. The pop groups, jobs and
  defence armies go, the colony leaves the system's `colonies` and the
  owner's `owned_planets` and `controlled_colonies`, and the planet
  leaves `controlled_planets`. The colony entry itself becomes a
  tombstone at the next month, and the planet's `colony` keeps the id
  (4.6.2). A later colony takes the slot one generation on, and then the
  kept id has no row at all. 8 of 98 local saves have such an id, and none
  has a standing colony that names a district without a row. In
  `4.5-late.sav` planet 4200 has `colony=155` and the slot holds colony
  16777371, and in `4.6-late.sav` planet 3732 has `colony=74` and the slot
  holds 16777290. The editor reads such a planet as uncolonised and leaves
  the line. The owner's queues at the planet get
  `owner=4294967295`. The orbital ring's starbase and its `build_queue`
  become `=none`, and an event then places a ruined ring. When the
  editor removes a colony, it also tombstones the colony, its districts,
  zone slots (4.6), zones and buildings, the ring's ship and fleet, and the construction
  items in the ring's queues, whose `items` list them. It takes the
  planet's `colony` key and the ring out of the system's `starbases` and
  `fleet_presence` and the owner's `owned_fleets`. It writes no ruin. A
  planet's `orbital_defence` can name the system's own starbase instead,
  such as a fallen empire's citadel (4.5 sample, planet 318); that one
  stays and the planet only loses the key.
  Branch offices, faction members, fleets parked at the planet and caches
  are left to the game, which drops the faction members on load and the
  branch offices within a month (4.6.2). See
  [Ids of what is gone](#ids-of-what-is-gone).
- A 4.6 colony can have pop groups of size 0 that its `pop_groups` doesn't
  list, 99 of them in the 4.6.2 save I played. If the colony goes and they
  stay, the game drops them at load and logs an error about scope `colony`
  for one. The editor takes them with the colony. It leaves a group that has
  pops, though none of the saves I read has one its colony doesn't list.
- A colony's `districts` name rows of the top-level `districts`, and its
  buildings hang off those. Up to 4.5 a district lists its zones in
  `zones={ }`. From 4.6 it lists `zone_slots={ }`, rows of a top-level
  `zone_slots` table, and each slot names one zone, as in
  `340={ zone_slot="slot_city_government" zone=243 }`. An empty slot has
  no `zone`. A zone lists its buildings in `buildings={ }` in every
  version.
- `destroy_colony` on two colonies of a late 4.6.2 save turned most of
  their slots, zones and buildings to `<id>=none` within a day. The
  capital district's `slot_city_government` slot and its `zone_default`
  zone were still live after a month, and so were three buildings of one
  colony. No live slot named a dead zone, before or after. That save also
  had 47 live slots that no district names and six live districts that no
  colony holds, so the game leaves some rows behind.
- When the game destroys a colony, its governor stays alive with no
  `location`, and the AI posts them again within a month. A governor whose
  `location` still names the dead colony counts as unassigned at once: the
  leader window offers them a post, and the AI gives them one within a day.
  A general whose army is gone counts as unassigned too. I haven't checked
  whether the AI posts such a general again. If a sector's `local_capital`
  names the dead colony on load, the log gets `Invalid context switch
  [sector_capital]` and the game removes the sector within a day (4.6.2).
- A colony with an Orbital Ring doesn't take the ring along when only its
  planet changes system. After a month the ring's fleet, ship and starbase
  were still in the old system, and the colony kept the ring's housing,
  stability and amenities (4.6.2).
- A country's `capital` is a colony id. A colony names what it builds in
  `construction.item_mgr.items` by `planet=<colony>` inside the item's
  `buildable_*` block, and its queues are the planet's `build_queue` and
  the colony's `army_build_queue`. A queue lists its items in `items`.
  When the capital's colony is destroyed the game makes the colony with
  the highest `num_sapient_pops` the new `capital`, and the `local_capital`
  of the sector it is in. What it does with a sector naming a dead one is
  under [Ids of what is gone](#ids-of-what-is-gone). It does not repair a
  `capital` that
  names a dead colony: two months later the key was unchanged (4.4 save in
  4.6.2). The editor leaves a species' `home_planet` and the items in queues
  it leaves without an owner for the game. In 4.6.2 the `home_planet` stayed
  through a year of play without harm, and such items were gone within a
  month.
- A body's own orbit line comes from its planet class: `orbit_lines = no`
  turns it off, as on a habitat, a ring world segment, a Cybrex world and
  the shielded classes. A star class draws none either, though none says
  so: an off-centre star such as Alpha Centauri B shows no line in game
  (4.6.2), and Stewart's Resolve gives its stars independent lines. A line that stands apart from every body is an
  entry of the top-level `orbital_line` table, which keeps no
  `last_created_*` counter. Ids run from 0 in the order the lines were
  made:

  ```
  orbital_line=
  {
  	0={ orbit=30 moon_of=4294967295 coordinate={ x=0 y=0 origin=4294967295 randomized=no } }
  	3={ orbit=15 moon_of=2793 coordinate={ x=159.19875 y=-211.88605 origin=248 randomized=no } }
  }
  ```

  A line about the system's centre names the null id as `moon_of` and
  stands at 0, 0 with a null origin. A line about a body names it as
  `moon_of`, with the body's coordinate and its system as origin. The
  system lists its line ids after its `planet=` lines, before
  `ambient_object`, `megastructures` and `star_class`:
  `orbital_line={ 3 4 5 }`, left out when it has none. 3.10 to 3.13 and
  4.6 end the coordinate with `randomized=no`, and 4.4 and 4.5 don't.
  3.4 has no table, and the 4.4 sample's is empty. Every line in the
  samples comes from an initializer (`has_independent_orbital_line`, or a
  standalone `orbital_line = { orbit_distance_from_parent = N }`), and no
  effect makes or removes one. No planet entry names a line, so a line
  stays when its planet goes: line 0 of the 4.5 sample is about planet
  57, which the game removed. The editor adds a line at the id past the
  highest the table has held and lists it in ascending order. It removes
  one as a tombstone, `<id>=none`, and drops the system's list with its
  last id, which the in-game check of the orbit line PR is to confirm.
  Moving a body moves a line at its old orbit about what it orbits,
  unless another body shares that orbit, and a line about a moved body
  takes the body's new coordinate.
- A system the game spawns by script is a `galactic_object` entry with
  its keys in this order, and the editor writes an added system the same
  way: `coordinate={ x y origin=4294967295 visual_height }`, `name`,
  `planet=` per body (star first), `star_class`, `hyperlane`,
  `initializer`, `inner_radius`, `outer_radius`,
  `starbases={ 4294967295 }`, `sector=4294967295`, `index=0` and
  `storm=4294967295`. It has no `arm`.
- `inner_radius` is max(150, outermost reach + 30), where a moon
  reaches its own orbit plus its planet's. `outer_radius` is
  `inner_radius` + 100. The three numbers are `NGameplay`'s
  `SYSTEM_MIN_INNER_RADIUS`, `SYSTEM_INNER_RADIUS_OFFSET` and
  `SYSTEM_OUTER_RADIUS_OFFSET` in the install's defines, which mods can
  change. The editor uses the loaded install's values. The game writes some radii with decimals:
  Baxom (system 33 of the 4.4 sample) has `inner_radius=299.11` and
  `outer_radius=399.11`.
- Each body is a `planets.planet` entry. Its deposits are `deposit`
  entries holding `deposit_holder={ type=0 id=<planet> }`. Every body
  the editor adds gets an empty `planet_orbitals={ }` after its orbit and moon keys,
  as the game writes one on every body.
- A blocker deposit may carry `swap_type`, the deposit that clearing it
  reveals. The planet page shows it beside the blocker.
- A layout body's `init_effect` runs after the body's own deposit roll,
  in its written order, and the save lists the deposits in the order they
  ended up. The six Junk Ratlings worlds of the 4.5 sample (planets 4913,
  4914, 4918, 4919, 4921 and 4926) each list 4 to 11 rolled deposits, then
  `d_junk_wastes`, `d_junk_canals` and `d_junk_hollows` last. So the roll
  runs, the script's `random_deposit` removals take three of its deposits,
  and the junk is added after. The roll repeats types, blockers included:
  Lost Encampment (4914) holds `d_radioactive_wasteland` three times, 4919
  holds `d_dangerous_wildlife_blocker` twice, and 100 of the sample's
  6,385 bodies repeat a type.
- The system's name is taken out of `random_name_database.star_names`,
  or out of `black_hole_names` when that pool holds it instead. Body
  names are templates. The star is `STAR_NAME_1_OF_1`, a planet is
  `PLANET_NAME_FORMAT` with a roman numeral, and a moon is
  `SUBPLANET_NAME_FORMAT` with the parent's whole name and a letter.
- A system with belts writes
  `asteroid_belts={ { type="icy_asteroid_belt" inner_radius=120 } }`
  after `hyperlane`, or after `star_class` when it has no lanes, and
  before whichever of `discovery`, `arm`, `flags` and `initializer`
  comes first. It holds one block per initializer `asteroid_belt`, in
  script order, laid out like the `hyperlane` entries. `inner_radius` is
  the script's `radius` as written. The game sizes a new system's
  `inner_radius` by its bodies alone. In the samples, 2 of the 254 4.5
  systems with belts have one past it, and none of the 359 in 4.4. When
  the editor adds or moves a belt, the belt counts toward the reach, so a
  belt put past the inner radius grows it as a body does.

  An asteroid is a body whose class has `asteroid = yes`. Its entry
  looks like a planet's, at the belt's `orbit`, with `planet_size=5`,
  `entity=0` and no moons. It is named `ASTEROID_NAME_FORMAT` with the
  plain variables `prefix` (`"TR44-"`) and `suffix` (`"009"`), and it
  takes no numeral. The planets are numbered I, II, … in list order,
  skipping the asteroids.

  The names come from `random_name_database`. It holds the
  `asteroid_prefix` list, then one `asteroid_postfix` block per prefix
  in the same order. The game takes the suffix it used out of that
  prefix's block. The install's lists repeat names. The suffix list
  holds "863" twice, and the prefixes BT- and M4- each appear twice,
  each copy with its own block. So the game itself repeats asteroid
  names, and taking the second "863" can give a name the save already
  uses. In a save without the lists the editor names an asteroid with the
  key `pc_asteroid`, which the install localises as Asteroid.

  All of this was checked on the 4.5.0 and 4.4.6 samples.
- A fixed system name from a layout, such as `NAME_Trappist`, is
  written like a pool name: `name={ key="NAME_Trappist" }`. A body's
  fixed name is a plain `name={ key="NAME_Vermilion" }`. It takes no
  numeral and uses none up. Its moons are `SUBPLANET_NAME_FORMAT` with
  the plain key as `PARENT`.
- When a layout gives the star as a class (`class = pc_m_star`, not
  `class = star`), the star is named with the system's name key itself
  instead of `STAR_NAME_1_OF_1`.
- A layout's `flags = { unique_system }` becomes
  `flags={ unique_system=62808000 }` on the system, just before
  `initializer=`, with one `name=value` per line. The value is the date
  the flag was set, in hours. Every flag set at generation carries the
  save's `game_started`, so the editor dates an added system's flags
  with it too. The game reads `unique_system` for its "Unique System"
  timeline entry when an empire takes the system.
- A body's `binary_flags` comes after `name`. Its bits are 1 for a name
  the layout fixed, 2 for a model the layout set in `entity_name`, 4 for
  a first survey since the start, 8 for `prevent_anomaly`, 16 for the
  megastructure icon a finished ring world section shows, 128 for an
  empire's capital, 256 for a ring and 512 for a moon. 64 is set
  alongside any of them. A body with none of them writes no
  `binary_flags`. A plain moon is therefore 576, a fixed-name planet 65
  and a ringed planet 320. A country surveys its home system as the game
  starts, and those bodies lack bit 4, usually also after another empire
  surveys them. No 3.x save seen writes `binary_flags` at all; 3.10 to
  3.14 write `surveyed=yes` on the planet in place of bit 4.
- A moved planet gets a new `orbit` and `coordinate` x/y. Each of its
  moons' points moves by the same step, since moon points are
  system-relative, and their own `orbit` stays. A body moved along its
  ring keeps its stored `orbit` and only its point changes.
- A planet made a moon gets `moon_of=<planet>` before `moons` or
  `planet_orbitals`, its id in the parent's `moons={ 588 590 }` in
  ascending order before `planet_orbitals`, and `binary_flags` with 512
  and 64 set, written before `coordinate` when the body had none. A moon
  made a planet loses `moon_of` and its id from the old parent's
  `moons`, which goes with its last id. Its `binary_flags` loses 512 and
  goes when only 64 is left. The system's `planet=` list keeps its
  order, so a moon can come before its planet, which the game itself
  never writes.
- The game writes a planet's first moon at `orbit=15` and each further
  moon 5 further out. 966 of the 4.5 sample's 1,593 moons sit at 15.
- A few bodies the game places by event, such as an astral scar, have
  `orbit=0` but stand far out. The system's `inner_radius` leaves them
  out, and so does the editor when it works out how far a system
  reaches.
- The game scatters a belt's asteroids up to about 7 units either side
  of the belt's radius. A few pairs stand within half a unit and half a
  degree of each other. The overlapping-bodies finding leaves those
  alone.
- A layout's `entity = "…"` is written as `entity_name="…"` after
  `entity=`, and `entity=` is still written. `entity=N` is the index of
  the class's random variant, from 0: `entity=1` draws
  `<model>_02_entity`. On load the game puts a valid index in place of
  one past the class's last model. I found no rule for which it picks.
  Checked in game on 4.6.2 with `pc_toxic` and `pc_molten`.
- Bit 2 of `binary_flags` marks a model an initializer set, not every
  `entity_name`. The effect `set_planet_entity` writes `entity_name`
  without it, as on habitats and arc furnace worlds. The game draws
  `entity_name` whatever bit 2 says, on any class, so the editor writes
  a model without the bit and clears the bit when it removes a model.
  A class change in game, a terraform included, drops `entity_name` and
  leaves bit 2 set. Checked in game on 4.5.1.
- A star takes an `entity_name` as a planet does. The game loads it,
  shows it and saves it again. The star's class still sets its colour and
  its light. Checked in game on 4.6.2:
  - The models of a black hole, a neutron star, a pulsar, a toxoid star
    and the Infernal crisis (`infernal_system_crisis_star_entity`) show
    on a star of another class. In the `.asset` files these are the star
    models with an `attach`. All five show on a G star, and one or two on
    each of A, B, F, K, M, a pulsar, a neutron star and a black hole. A
    black hole's model is larger than the star it goes on. On an Astral
    Scar (`pc_rift_star`) all five show too, in place of its crystals and
    with a dark or empty middle.
  - Another ordinary star's model changes only the star's size, on a G
    star.
  - A brown dwarf (`pc_t_star`) and a protostar show a planet's model as a
    planet does. Both have `star_gfx = no`.
  - Other stars don't show a planet's model. A G star can't be seen with
    one. An M star is a flat pale disc, and a B star and a neutron star
    are glassy balls with a white cap. An Astral Scar is a flat grey disc.
    It has `star_gfx = no` too, with `astral_rift_gfx = yes`. The editor
    refuses a planet's model on every star but one with `star_gfx = no`
    and no `astral_rift_gfx`.
  - The Infernals' events give stars such models. The 4.6 day-one
    sample's star 553648128 has `red_giant_tunnel_faint_class_star_entity`.
- The effect `set_planet_entity = { picture = pc_junkheap }` writes
  `picture="pc_junkheap"` on the line after `planet_size`, before
  `carrier_binary_flags`, and no `entity_name`. The 4.5 sample's Ruinous
  Core (planet 4913, a Junk Ratlings world) has it. A colony has it there
  too, before `colonize_date`. A 3.14 save has it after `entity` and
  `entity_name`.
- `picture` sets the landscape of the planet view, in place of the
  class's `picture`, or of the class's own key where it has none. The art
  is `<key>_sky.dds` in `gfx/portraits/environments`, with up to four
  ground layers, `<key>_l01.dds` at the back to `<key>_l04.dds` in front.
  The planet keeps its class. A key with no art loads and shows black,
  and the game keeps it. Checked in game on 4.6.2.
- The effect `set_carrier_flag` writes its flag among the planet's
  `flags`, dated like a planet flag. Ruinous Core holds
  `ruinous_core_planet=62808000` beside `ratling_planet=62808000`. It
  leaves `carrier_binary_flags` alone: that is 1 on 4,376 of the 4.5
  sample's bodies, Ruinous Core among them, and 3 on its stars.
- The effect `change_pc` writes `planet_class` and removes
  `entity_name` and `picture`, and nothing else. `entity`, `binary_flags` with bit 2,
  deposits, modifiers, flags and the colony stay as they were. A colony
  keeps its districts, zones and buildings, and the game recomputes each
  pop group's `habitability` for the new class by the month tick. The
  editor's class change writes the same, and an `entity_name` for some
  built worlds (below). Checked in game on 4.5.1, and `picture` on 4.6.2.
  I haven't checked `picture` after a terraform.
  It also writes `entity=0` when the index is past the new class's
  models. The count of models comes from the `entity` blocks named
  `<model>_01_entity` on in the `.asset` files under `gfx/models`, from
  every layer. I haven't checked the `entity=0` reset in game.
- A class's `district_set` decides which districts its colony can hold:
  each district's `potential` checks `uses_district_set`. The effect
  `change_pc` turns a district that no longer fits into the first entry
  of its `convert_to` list whose `potential` holds, and removes one with
  no such entry, with its zones and buildings
  (`common/districts/00_DOCUMENTATION.txt`). The editor's class change
  writes the same itself: the new `type`, or `none` for the district and
  its zone slots, zones and buildings, with their ids taken out of the
  colony's `districts` and `buildings_cache`. Checked in game on 4.6.2
  against `change_pc`:
  - A habitat made a Synaptic Lathe (`pc_cosmogenesis_world`) keeps no
    district either way. `change_pc` gives it its own government district
    and capital at once or at the first month turn, and an edited one gets
    both at the month turn, with no housing until then. Its 1602 pops were
    1582 a month on.
  - A Lathe the game builds has size 3 and
    `entity_name="neural_calculator_phase_1_entity"`, with no culture before
    the name. Two of its buildings set `neural_calculator_phase_2_entity`
    and `neural_calculator_phase_3_entity`. One made by `change_pc` has no
    `entity_name` and shows the class's `entity`, a plain station.
  - The editor's class change writes the `entity_name` the new class's
    megastructure sets when it spawns one round a body, so a Lathe gets
    `neural_calculator_phase_1_entity` and a habitat
    `<culture>_habitat_phase_03_entity` for its owner's
    `graphical_culture`, or its system's owner's with no colony. The game
    kept both names a month on, and the Lathe showed the same model as one
    the game spawned. The other built worlds get none. The game sets
    `<culture>_ringworld_habitable_entity_01_entity` on a ring segment it
    builds, the class's own model with a culture in front.
  - An `entity_name` that no `.asset` file defines shows the class's
    `entity`. The game puts a culture in front without checking that the
    model exists: a habitat it spawned for a fallen machine empire has
    `fallen_machine_empire_01_habitat_phase_03_entity` and shows the plain
    station. A Lathe with a culture in front of its name shows it too. The
    editor's class change writes no name in that case.
  - A Lathe made a habitat gets a housing district with a habitat capital
    in the same way. Edited, it had no housing until the month turn, then
    1500, the same as after `change_pc`. Its 1582 pops were 1577 a month on.
  - A shattered ring made a ring segment keeps the same districts at the
    same levels either way. The game's repair decision also sets its size
    to 10 and its nexus to level 1, which the editor leaves alone.
  - A ring segment made a shattered ring keeps no district either way, and
    the game builds none. It had no housing a month on, and no jobs.
  - A colony left with no district and no building loses its defence armies,
    which come from its guard jobs. After `change_pc` in a running game the
    pops keep those jobs until the next month turn, and the armies went at
    the second. Loading a save clears the jobs, so there they went at the
    first, both in the game's own save and in an edited one.
  - The old district's `conversion_ratio`, 1 where it has none, multiplies
    the level of the new one. The result is the nearest whole level, a half
    going up, and never less than 1. With `change_pc = pc_ark` and
    `district_rw_city` at 0.25, levels 1 to 5 became 1 and 6 and 9 became
    2. With `district_rw_hive` at 2, level 3 became 6. The new district's
    ratio does nothing: `district_city` became `district_rw_city`, which
    has 0.5, at the level it had. The editor writes the same level.
  - A building, an upgrade or a zone queued on what goes is dropped within
    a day of loading the edited save and its cost is paid back, as after
    `change_pc`. The 4.5 late sample's habitat 16783487 has such an item:
    3992977419, an upgrade of building 1482. The editor leaves these in
    the queue.
  - A queued district (`buildable_district`) of a type that goes was built
    all the same after the edit, on a class that can't hold it, and was
    gone by the month turn with its cost spent. After `change_pc` some were
    built too and others were dropped without their cost. The editor takes
    the item out of its queue. It leaves one of a type that converts,
    which the game builds and converts.
- A habitat's capital gives its colony room for districts past its size
  only where `is_planet_class = pc_habitat`
  (`common/inline_scripts/buildings/on_all_habitat_capital_buildings.txt`).
  With 11 district levels on size 6, a `pc_habitat` kept 9 and a
  `pc_crystal_habitat` 6. The game tore the others down at the first month
  turn, after its own `change_pc` and after the edit alike (4.6.2).
- A layout's `add_modifier = { modifier = X days = -1 }` becomes an
  item of the planet's
  `timed_modifier={ items={ { modifier="X" days=-1 } } }`, after
  `bombardment_damage`, laid out like the `hyperlane` entries. It
  writes no `planet_modifier`. That key belongs to the game's random
  modifier roll.
- The console's `add_modifier` writes a terraforming candidate
  (`terraforming_candidate`, `frozen_…` or `toxic_…`) the same way, as
  the last item of `items`. A planet without a `timed_modifier` gets
  one after `bombardment_damage`. Removing the last item removes the
  block.
- A `timed_modifier` item's `days` counts down to its end. `days=-1`
  never runs out, and neither does any other negative count. Saves hold
  such counts, as `modifier="living_sea" days=-360` in the 4.4 sample,
  so an edit writes back whatever count it read. A 4.5.2 save given
  `modifier="recent_comet" days=-5` on a planet loaded with the
  modifier shown and kept it for good.
- A rolled planet feature is written twice: a `planet_modifier="pm_X"`
  line just before `entity`, and a permanent `timed_modifier` item
  naming the static modifier `common/planet_modifiers` gives it
  (`pm_mineral_poor` applies `mineral_poor`). Some features in the 4.5
  day-one sample, such as `pm_extensive_moon_system`, have only the
  line. Stellaris 3.4 writes `timed_modifier` after `planet_orbitals`
  and `planet_modifier` after `entity`.
- The effect `set_planet_flag = X` writes `X=<date>` as a line of the
  planet's `flags` block, dated in hours with the day it was set, so the
  editor dates a flag it sets with the save's own date. A planet without
  the block gets it after `bombardment_damage` and any `timed_modifier`,
  before `planet_modifier` and `entity`. A timed flag is a block,
  `{ flag_date=62808000 flag_days=636 }`, as on planet 2 of the 4.5
  sample.
- A habitat has no `megastructure=` key of its own. Its `flags` block
  holds `megastructure=` and `habitat=` instead, and it orbits its
  planet with `moon_of` but without the moon bit (6268 in the 4.5
  sample).
- A planet's anomaly is `anomaly="<category>"`, the category's key in
  `common/anomalies`, written right after `planet_orbitals`. A country
  that has found it lists the planet in its `events.anomalies`, a list
  of planet ids written before `situations`, laid out like `deposits`.
  A country with none has no `anomalies` at all. The 4.5 sample has 12
  anomalies, 3 of them found, and the 4.4 sample 19, with 10 found.
- The game lists an anomaly for a country only when that country's
  survey turns it up. A key alone on a planet the player has already
  surveyed is never listed (4.5.1, in a month of play), so the editor
  lists an added one for the player itself. On a planet the player
  hasn't surveyed it writes the key alone: planet 2090 of the 4.4 sample
  is listed by the country that surveyed it after the key was placed.
- A country's `surveyed_deposit_holders` holds `{ type=0 id=<planet> }`
  for every planet it has surveyed, in `type`, `id` order. After the
  planets come entries of `type=1`, up to 576 of them in a late save,
  and a few of `type=2`. The list stands before `homeworld_name`, or
  before `visited_objects` in a country with no homeworld name. A
  country that has surveyed nothing has no list. Saves of 3.10 to 3.14
  hold the same list. Those of 3.4, 3.7 and 3.9 hold
  `surveyed={ 0 1 2 }` instead, so the editor refuses a survey there.
- A planet's `surveyed_by` names only the first country to survey it.
  The home system's planets are in the player's list from day one
  without a `surveyed_by`. The key comes after `entity_name`,
  `terraform_process` and `orbital_devastation`, and before
  `atmosphere_color` and `deposits`. In 3.10 to 3.14 `surveyed_by` and
  then `surveyed=yes` stand before `prevent_anomaly`, `deposits`,
  `growth` and `favorite_jobs`.
- A country's first survey of a planet adds the list entry,
  `surveyed_by` when the planet names nobody, and bit 4 of
  `binary_flags`. A planet another country already lists usually gets
  the list entry alone. In one 4.5.2 campaign 625 of the 648 planets
  that an empire, a fallen empire, a marauder or a caravaneer listed on
  day one had gained neither by 2300, though other countries listed them
  by then. The 67 bodies that already named the owner lacked bit 4 as
  well. Others gain both, a whole system at a time: home systems with no
  body naming the owner (the other 23 planets), pre-FTL homeworlds, two
  of the nine marauder systems in another 4.5.2 campaign, and in a 3.14
  one all eight marauder systems and two of the empires' home systems.
  What decides it is not known, so the editor writes the list entry
  alone. The console's `survey` differs: it sets bit 4 on these planets
  too.
- The game takes a survey back with `set_surveyed = { surveyed = no
  surveyor = root }`. On the seven moons of Sol (4.6.2) it took out their
  seven list entries and left `binary_flags` as it was, and the editor's
  unsurvey writes the same. Those moons had no `surveyed_by`, so what the
  game does with that key has not been seen. The editor takes it out when
  it names the country.
- `is_surveyed` reads every body of a system the country owns as
  surveyed, whatever the list says, after the editor's unsurvey and the
  game's own effect alike. In a system nobody owns, a planet the editor
  unsurveyed reads as unsurveyed on load and a month later with bit 4
  still set, so the bit alone does not count. Planets the editor surveyed
  read as surveyed and stay so for three months (4.6.2).
- A country's `visited_objects` lists the systems it has visited in the
  order it first did. On load the game builds `terra_incognita`,
  `intel_level` and `highest_intel_level` from it. On 4.6.2, 20 systems
  added to a player's list lost their fog and showed their lanes, and
  the list was unchanged after three months. The same held for an AI
  given all 593 systems. `hyperlane_systems` did not change. The editor
  writes only this list.
- Neither a survey nor a reveal writes a system's `discovery`. In 3.14 it
  lists the countries that surveyed every body of the system, in 4.6.2 the
  countries that visited it.
- Stellaris 3.4 writes `anomaly` the same way but has no
  `events.anomalies`, so the editor refuses anomaly edits before 4.0.
- A dig site is an entry of the top-level
  `archaeological_sites={ sites={ <id>={ … } } }`. The ids run up from 0
  with no counter. While a fleet excavates a site, the site's
  `excavator_fleet` names the fleet and the fleet's
  `current_order={ excavate_archaeological_site_fleet_order={ …
  archaeological_site=<id> … } }` names the site. The 3.4 sample and
  the spike saves show it; nothing else names a site. A site
  nobody has dug holds `location={ type=2 id=<planet> }`,
  `last_excavator_country` and `excavator_fleet` at the null id,
  `type="<site type>"`, `index=0 clues=0 last_roll=0`, `days_left=90`
  (`ARCHAEOLOGICAL_SITE_DISCOVERY_DAYS`) and `difficulty`, its current
  stage's. `index` counts the stages finished. `visible_to` lists the
  countries that see the site, and the game fills it in for a site
  written without one. A dug site adds `completed` and `events`.
  Stellaris 3.4 also writes `locked=no` on each site. An empty table is
  written inline as `sites={ }`, and a new site goes on a line of its
  own. The editor refuses to add a site to a save whose section has no
  `sites` block, because no save seen writes one without it.
- A star-class body other than the star, such as the Great Wound's
  black holes, has `carrier_binary_flags=3`, as the star does. A star
  off centre writes its `orbit` and position like a planet, and the
  planets still orbit the centre. The previously terraformed layout has
  one, at 40.
- The top-level `system_initializer_counter={ count={ 1 2 … }
  initializer={ "ai_system_01" … } }` holds two lists side by side. One
  is the layouts with `max_instances`, and the other is how often
  generation drew each. A layout that was drawn is still counted when
  its system did not survive. When the editor adds a system with a
  capped layout, it adds one to that layout's count, appending the
  entry if it is missing. It takes the one off again when the system is
  removed. A save without the counter is left without one.
- Loading a save builds whatever a new system is missing. This was
  checked on 4.5.0 and 4.4.6, so the editor writes none of these:
  - a construction queue per body, and the planet's `build_queue`
  - an entry in every country's `intel_level` and
    `highest_intel_level`
  - the `terra_incognita` and `visited_objects` entries of countries
    that know every system
  - `randomized=yes` on the coordinate
- A planet or moon the editor adds to a system the save holds is written
  the same way as an added system's bodies. The system lists it after its
  last `planet=`, and a moon's planet lists it in `moons`. On 4.5.1 the
  game gave each such body a construction queue at load, in an owned and
  an unowned system alike, and the body loaded unsurveyed.
- A nebula is a top-level `nebula={ coordinate name radius
  galactic_object=... }`. It is written as `coordinate={ x y
  origin=4294967295 randomized=yes visual_height=3.65056 }`,
  `name={ key="…" }` and `radius=N`, then one `galactic_object=<id>`
  per member in ascending order. Those lines are the membership. The
  game reads "inside a nebula" (the sensor text, the Nebula Refinery)
  from them alone. A name the user typed rather than a key has
  `literal=yes` inside its braces.
- Moving a cloud moves no system. It rewrites the lines to the systems
  the new centre and radius cover.
- A cloud with no members is kept. On 4.5.2 the game loaded one with no
  `galactic_object=` lines, drew it, and wrote it back unchanged in both
  an immediate and a one-month re-save. It did not recompute any cloud's
  members.
- A nebula has no id. It is identified by its index in file order, so
  removing one renumbers those after it. A new one goes at the end of
  the last `nebula=` section. In a save with none, it goes at the line
  start of the first top-level section after `galactic_object`.
- Event `game_start.50` dresses each member once, at game start, and
  nothing runs it again. The member's `timed_modifier` holds
  `{ modifier="nebula_cloaking" days=-1 }` (First Contact only),
  written after `index=` in the planet's `timed_modifier` shape. A
  turbulent member also gets `turbulent_nebula`. These modifiers give
  the numbers only.
- The cloud in the system view is one entry of the top-level
  `ambient_object` table. The system lists it by id in
  `ambient_object={ 318 }`, after its last `planet=`. The entry looks
  like this, wrapped here for reading:

  ```
  318={ coordinate={ x y origin=<system> } data="nebula_1" properties={
  coordinate={ x y origin } attach={ type=10 id=4294967295 }
  offset={ 0 0 0 } scale=1 entity_face_object={ type=10 id=4294967295 }
  appear_state="" } }
  ```

  `coordinate` is the star body's position in the system.
  `properties.coordinate` adds `0.33 * star size + 4.7` to x and
  `0.33 * star size + 8.7` to y. The type follows the star class
  (`nebula_1..4`, `rare_nebula_1..2`, `turbulent_nebula_1..2`). A
  system whose star class the event does not dress gets the modifier
  only.
- A member may list other nebula objects an initializer placed, such as
  Tiyun Ort's `nebula_L3_entity` or a home system's `rare_nebula_1`.
  The member's own cloud is the last one of those types without
  `flags`.
- Ids in the `ambient_object` table use the planets' slot scheme, and a
  dead one is `<id>=none`. `last_created_ambient_object`, after
  `planets`, names the last one created. On 4.5 the game keeps a
  hand-written entry, an unraised counter and a `none` slot through a
  load and save.
- When the editor takes a system into its first nebula, the system gets
  the modifier. Unless it already lists a cloud of its own, it also gets
  one of its star class's first calm type, placed past the table's
  highest slot, and the counter is raised to it if that is higher. A
  system leaving its last nebula loses both, and
  its cloud becomes `<id>=none`. A system that two sections list stays a
  member until neither does.
- `random_name_database.nebula_names` is the pool of unused nebula
  names, laid out like `star_names`. It holds the install's
  `nebula_names` less the names the galaxy's nebulae took. The 4.5.0
  sample holds 46 of the install's 55, and its 9 nebulae hold the rest.
  When the editor adds a nebula with a pooled name, it takes the name
  out of the pool. Removing that nebula, or renaming it to another
  name, puts the entry back where it was.
- `random_name_database.black_hole_names` is the pool of unused black
  hole names, laid out the same way. The 4.5.0 sample holds 55 and the
  4.4.6 sample 44. Neither shares a name with `star_names`. A system the
  editor adds takes its name from `star_names` first, then from
  `black_hole_names`, whatever its star class. Removing or renaming the
  system puts the entry back in the pool it came from. A rename also
  takes the new name out of whichever pool holds it.
- `natural_wormholes` and `bypasses` are keyed tables. A bypass row has
  `type`, `active`, `owner={ type=N id=M }` and
  `linked_to`/`connections`. Its `type` is gateway, lgate,
  shroud_tunnel and so on.
- A bypass's system comes from the system's own `bypasses` list. A
  wormhole's system comes from
  `natural_wormholes.<id>.coordinate.origin`, and the wormhole's
  `linked_to` names its partner bypass id.
- A `natural_wormholes` row is `coordinate`, `bypass` and
  `graphics_entity_name`, and its bypass has `owner={ type=7 id=<row> }`.
  Shroud tunnels use the same table, with bypass type `shroud_tunnel`.
  The coordinate is relative to the star, like a planet's, and there is
  no `orbit`. On 4.5 a wormhole whose `x`/`y` are rewritten draws at the
  new point, and fleets fly there to jump.
- A system lists its wormhole in `natural_wormholes={ <row> }` and its
  bypass in `bypasses={ <id> }`. On load, 4.5 fills in a bypass's
  `connections` and `active_connections` from `linked_to`, the lock
  fields, the system's `bypasses` list and each country's
  `usable_bypasses`. It doesn't fill in the system's
  `natural_wormholes` list: without it the galaxy map shows the icon, but
  the system has no wormhole to explore. A bypass without `active` loads
  as `active=no`.
- The editor adds a wormhole pair at the slot past the highest in each
  table, at generation 0, so the 4.5 sample's first pair takes rows 15
  and 16 and bypasses 23 and 24. Neither sample has a gap or a `none`
  entry in either table. A gateway's bypass takes its id the same way.
- The game reuses bypass slots one generation on. A 4.5.2 save from
  2403 lists bypasses `0, 16777217, 2, …, 532`: slot 1 at generation 1,
  still in slot order. A new bypass at slot 2 or 3 one generation on,
  beside the live 2 and 3, crashes the game while the save loads.
- A pair the game spawns without a random position stands
  about 1 past each system's `inner_radius`, the first end at 180° and
  the second at 90°. The editor puts a new pair there too, at exactly
  `inner_radius + 1`. Every other wormhole in the samples stands between
  `inner_radius` and `outer_radius`.
- `usable_bypasses` on a country is rebuilt on load. It drops removed
  bypasses and adds active new ones. Regular empires have none on day
  one, and add a wormhole once they explore it.
- Removing a wormhole pair needs its rows in both tables and its ids in
  both systems' lists gone. The game doesn't clean up anything less. A
  bypass row left behind, or a system list naming a missing bypass,
  shows a broken wormhole icon on the galaxy map.
- A removed pair may still be named in fleets' `last_ftl_jump`
  (`bypass_from`, `bypass_to`). The game loads it and runs on: in a
  4.5.2 save from 2473, 4 fleets named the removed pair's bypasses.
- The game has no cap on wormhole pairs beyond the setup slider. The
  same save with 28 pairs added, and one region reachable only through
  wormholes, loads and runs.
- System `flags` mark the special kinds of system: `guardian`,
  `enclave`, `marauder_system`, `lgate`, `empire_home_system`,
  `galactic_landmark_system` and `hostile_system`. Every system names
  an `initializer`.
- Galaxy generation gives every system in a precursor's region that
  precursor's flag, such as `precursor_1=62808000`. The flags are in a
  day-one save, a system can have several, and the game never removes
  them. In the 4.5 sample, 11 of 601 systems have none. `precursor_system`
  is unrelated: a Cosmic Storms anomaly sets it.
- `clusters` list their systems with an absolute `position`. `sectors`
  cover only part of the galaxy.
- Waystations (4.4) are starbases. Each is a `starbase_mgr` entry with
  `type="swaystation_<kind>"` and
  `level="starbase_level_waystation_<1-3>"`, listed in the system's
  `starbases`. A system with a waystation and no regular starbase
  writes `starbases={ 4294967295 <id> }`, with the null in the first
  slot.
- The top-level `waystation_networks` table maps a network id to
  `waystations={ <starbase ids> }`. Waylines are never stored. The game
  derives one between two stations of a network when a hyperlane or a
  bypass joins their systems. So cutting the lane ends the wayline, and
  nothing else needs editing.
- A Hyper Relay is in the save twice. Its `megastructures` row has
  `type="hyper_relay"` (or `hyper_relay_restored`) and `bypass=<id>`,
  and its `bypasses` row has `type="relay_bypass"`,
  `owner={ type=6 id=<megastructure> }` and `connections`. The system
  lists both, in `megastructures={ … }` and `bypasses={ … }`. A
  `hyper_relay_ruined` has no bypass. In one late 3.14 save, 534 relays
  each list exactly the relays in their lane neighbours as
  `connections`, and 708 of its 1134 lanes run between two relays.
  Neither sample has a relay. `has_access_to_relay_network=yes` on a
  system is something else: the 4.4 sample sets it on 20 systems.

## Megastructures and starbases

- The top-level `megastructures` table comes after `ship_design` and
  before `bypasses`. A row holds `type`, `coordinate={ x y origin }`,
  `planet` (the body it is tied to, or null), `orbitals`, `build_queue`,
  and in 4.x `dismantle_progress` and `dismantle_finish_date`. `owner`,
  `graphical_culture`, `bypass`, `save_on_death`, `overclock_type`,
  `name`, `flags` and `upgrade` are optional. No row has an `orbit`.
- `type` holds the state as well as the kind: `_ruined`, `_restored`,
  `_permanently_ruined`, or a stage number (`dyson_sphere_5`).
- Ids follow the planet slot scheme, `slot | generation << 24`. A dead
  slot is written `<id>=none`: the 4.5 sample has `14=none` and
  `16777231=none`. There is no `last_created_` counter for this table.
  In a 4.5.1 late-game save every dead slot had been taken by a later row
  of a higher generation, and the old id was logged in
  `dead_mega_structure={ map={ <old id>=<index> } objects={ <index>={
  type solar_system } } }`.
- An upgrade in progress sits on the row:
  `upgrade={ upgrade_to="dyson_swarm_2" progress=461 halted=0
  indefinitely_halted=no }`.
- The game upgrades a row in place: between two autosaves a row kept its
  id, `owner`, `coordinate`, `planet` and `save_on_death`, its `type` went
  from `dyson_swarm_1` to `dyson_swarm_2`, and its `upgrade` block moved on.
  Chains link across types: `dyson_sphere_2` has `upgrade_from = {
  dyson_sphere_1 dyson_swarm_3 }`. What a type's build leaves sits outside
  the row: planet flags on its body (`has_megastructure`), star flags on
  its system (`conduit_excluded`, `dyson_sphere_built`), flags on its owner
  (`built_dyson_sphere`, `built_dyson_sphere_swarm`), a permanent
  `timed_modifier` item on its body (`dyson_swarm_3_mod`) and owner
  variables (`dyson_swarm_counter`, raised when the swarm's build starts).
  The editor's type change takes the old type's off and writes the new
  type's, and drops the `upgrade` block. Whether the game keeps a stale
  `upgrade` block is not yet known. Effects on other bodies, such as
  `dyson_sphere_5` freezing the system's planets, are not replayed.
- A new structure under construction has no row. The build is the
  construction ship's order in `fleet`:
  `current_order={ build_megastructure_fleet_order={ type="hyper_relay"
  coordinate={ x y origin } planet=<id or null> … } }`. `build_queue` on
  rows is null, and `construction` holds no megastructure items. The
  game builds the row at the order's `coordinate`, so a move of the
  planet must carry that coordinate with it.
- The game writes a row tied to a body at that body's coordinate, not
  the body plus the type's `entity_offset`. It adds the offset where it
  draws the model. The 4.5 sample's `orbital_ring_ruined` (row 4) is
  written at planet 936's (47.58375, 115.66625), as are 29 of 29 tied
  rows in a 4.5.1 save. The game keeps whatever x and y a row is given,
  so when the editor moves a body in its system, it moves the body's
  rows by the same step. A
  Dyson Swarm row stands at (0, 0) with `planet=<star>`, and the star
  gets `megastructure=<id>`. The planet's `megastructure=` can name an
  id the table no longer holds (a 4.5.2 save), so the tie is read from
  the row's `planet`.
- From 4.6 a planet lists the rows tied to it in
  `megastructures={ 1 }`, where 4.5.4 and earlier write one
  `megastructure=<id>`, at the same place. The 4.6 sample has three lists
  (stars 511, 569 and 848) and no `megastructure=<id>`. 4.6.0 reads the
  old form: a copy of the sample with `megastructure=15` added to star
  512 came back with `megastructures={ 15 }`, and with `randomized=no` in
  row 15's `coordinate`, and the structure stayed through a month. The
  planet flag `megastructure` is something else.
- The editor keeps the form a planet has, and gives a planet with
  neither the list in a save of 4.6 or later. A list keeps its other ids
  and goes with its last. Galaxy Forge 0.27.8 left the id of a row it
  deleted or moved in the list, so a listed id counts only when a live
  row names the planet.
- A layout's `spawn_megastructure` that names no place writes its row at
  (0, 0) with `planet=4294967295`: the 4.5 sample's ruined Dyson Sphere
  from `dyson_sphere_init_01`. One with `planet = star` or
  `planet = event_target:…` stands at that body's point and names it. One
  at `orbit_angle` stands 180 degrees round from it: rows spawned at 0 and
  90 stand at (−45.20385, 0) and (−0.00045, −45.20385), as system 0 of the
  4.4 sample and Lachium in a 4.5.2 save have their `ring_world_ruined`
  rows.
- The game keeps a tied row's coordinate wherever it is, and draws most
  types there: a Science Nexus tied to an asteroid with its coordinate
  20 units away, and one with its coordinate on the far side of its
  system (x=-115 with the asteroid near x=115), both held after load
  and a month, drawn at their coordinate. A type that wraps its body is
  drawn on the body whatever its coordinate: a ruined Orbital Ring with
  an off-planet coordinate was still drawn round its planet. Tested in
  Stellaris 4.5.2.
- When the editor moves a row within its system, a row at a point of
  its own gets new x and y only, as a moved relay keeps in game. A row
  tied to a body keeps its `planet` and gets new x and y when it moves
  beside its body. On another body it gets that body's `planet`, and its
  coordinate is the body's or the point it was dropped at. The old
  body's `megastructure` key or its place in the list, the flags a
  structure leaves and an Arc Furnace's hiding model go to the new body,
  each flag with its date. A `megastructure` key on the new body that
  names a row the table no longer holds takes the moved row's id.
- A row's `bypass=<id>` and that bypass's `owner={ type=6 id=<row> }`
  agree in all 299 bypass rows of a 4.5.1 save. Natural wormholes and the
  Shroud tunnel have `owner={ type=7 … }`.
- A row with `save_on_death=1` is logged in `dead_mega_structure` when
  it goes, and a row without it is not. In a 4.5.2 late-game save all 378
  live rows of the types the timeline names have it, and all 97 logged
  ids are of those types. The log is a `map` line `<id>=<n>`, in numeric
  order of the ids, and an entry `<n>={ type="<type>" solar_system=<system> }`
  last in `objects`, numbered one past the highest there. The 4.4 sample's
  table is empty, `dead_mega_structure={ }`, and a first log writes both
  blocks.
- When the editor deletes a row, its gateway or relay bypass row is
  emptied, leaving only its indentation, and its id leaves the system's
  `bypasses` and the other bypasses' `connections` and
  `active_connections`. A tombstone in `bypasses` shows a broken bypass
  on the map.
- A built structure sets the planet flag `has_megastructure` on its body,
  and an Arc Furnace also `has_arc_furnace` and swaps the planet's model
  to `entity_name="invisible_turret_entity"`. The furnace's
  `on_dismantle_complete` takes both flags off and gives the planet its
  model back. A ruined orbital ring's planet has the flag
  `ruined_orbital_ring_planet`. A habitat orbital's body has
  `has_orbital`. A body can hold several rows: the 4.5.2 Giga save has
  42 planets with more than one, mostly an orbital beside a swarm, Arc
  Furnace, shredder or artillery, and two pairs without an orbital
  (penrose sphere with ring world; r-square worlds). Both rows carry the
  planet's coordinate, and the type's `entity_offset` keeps them apart.
  Only the spawn events `megastructures.200/210/220` check `has_orbital`,
  so the game keeps one orbital to a body and lets it share with
  anything.
- Each flag belongs to the types whose build sets it: an orbital's
  `on_build_complete` sets the carrier flag `has_orbital` and not
  `has_megastructure`. When the editor deletes or moves a row off a
  shared body, the body loses only a flag the row's type sets and no
  row left sets, and the furnace model likewise. The shell reads each
  type's flags from the install into the op. Without them a shared body
  keeps every flag, and a row doesn't move onto or off one. A flag no
  type is read to set, such as one a scripted effect left, stays.
- 4.5's single `megastructure=` key names the row written last. When the
  row it names goes and others stay, the editor points it at the newest
  row left: the last added since the file was opened, else the one with
  the highest id. Slots are reused one generation on and an upgrade keeps
  its id, so this is a guess until in-game check M3 shows which row the
  game names. A 4.6 list loses only that id, and an add goes last in it.
- An add writes only the body flags the body lacks, and its removal
  takes back exactly those.
- The planet flag `megastructure` is on a body a structure made (a
  cosmogenesis world, a ring world segment, a habitat) and on one under a
  Grand Archive or a Galactic Crucible. From 4.6 a Galactic Hall sets it
  too, with `has_megastructure` and `has_galactic_hall_megastructure`,
  on any colony, a habitat or a segment included, and the game's
  `on_galactic_hall_deleted` takes all three off. No row of a base game
  save names the body it made, because the row goes when the body
  stands. So a deleted row's body and colony always stay. The editor
  takes `megastructure` off only with a Hall's flag, and not with a row
  added since the file was opened, as an add writes neither.
- The table is not sorted by id. In a 4.5.2 late-game save 32 of 375
  rows stand out of numeric order, and 47 are past generation 0. A test
  row added at the slot past the highest, with `owner=0`, no culture and
  no `save_on_death`, was kept unchanged through a month in game. The
  editor adds a row only there, never in a dead slot, because the old id
  of a dead slot may be logged in `dead_mega_structure`.
- On load the game gives every row to the owner of its system, and the
  owners' `owned_megastructures` follow: a row owned by the player in an
  AI's system becomes the AI's, an unowned row in the player's system
  becomes the player's, and a player's row in an unowned system loses
  its owner. Nothing changed a month later. Tested in Stellaris 4.5.2.
- The game never moves a row with its planet. With a planet moved to
  another system and its rows left, the rows still have the old system
  and point a month later. Rows moved with their planet hold too: an
  upgrade under way goes on, and an Orbital Ring's starbase stays with
  the planet. A habitat in the system a major orbital leaves loses one
  district level. Tested in Stellaris 4.6.2.
- An Arc Furnace works on the system its row stands in. One moved with
  its planet went from 57.2 minerals and 55 alloys a month to 5.2 and 5.
  The bodies it left keep its deposit and modifier, and the ones at its
  new place get neither, because the game adds them only as the furnace
  is built or upgraded (4.6.2).
- The debris round a ruined Orbital Ring is two ambient objects,
  `medium_debris_01_object` and `medium_debris_02_object`, whose
  `properties.coordinate` is the ring's point. That is the planet's
  point too in three of the four samples with such a ring. In the late
  4.6 one, planet 677 stands about 1 to the side of its ring.
- Key order, where present: `save_on_death`, `type`, `coordinate`,
  `owner`, `graphical_culture`, `planet`, `bypass`, `orbitals`,
  `build_queue`, `dismantle_progress`, `dismantle_finish_date`. A 4.5.0
  day-one ruin has no `owner` and no `graphical_culture`.
- Where the lists go: a system's `megastructures` right before `claims`
  when the system has one, else before `star_class`, after any
  `ambient_object`. A system's `bypasses` after `hyperlane`, or after
  `natural_wormholes` or `astral_rifts` when it has one, and before
  `asteroid_belts`. A country's `owned_megastructures` right after
  `owned_leaders`, written only when it lists a row (the 4.5 sample:
  country 16 only). A planet's `megastructure=<id>` right before
  `bombardment_damage`, after `planet_orbitals` and any
  `orbital_defence`. A planet's `flags` after `bombardment_damage` and
  any `timed_modifier`, before `planet_modifier` and `entity`.
- `ruined_orbital_ring_planet` is dated the save's day one,
  `62808000` in both 4.x samples, the same as the global flag
  `game_started`. A flag's date counts hours in the game's years of
  twelve 30-day months: 2200.01.01 is 62808000, each day adds 24, and
  2202.09.19 is 62831472. In the 4.5 sample, saved on 2201.03.25, the
  latest flags are dated 62818560, four days before the save's own
  62818656.
- In a 4.5.2 late-game save every working structure tied to a body has
  the planet flag `has_megastructure` on that body, stars included:
  16 of 16 Dyson Swarms and 10 of 10 Arc Furnaces. Ruins don't. A stage
  whose `on_build_complete` runs `set_planet_flag = has_megastructure`
  sets it, and the stages built over it keep it. Gas giants 6267, 6269
  and 6271 of the 4.5 sample have the flag with no row tied to them.
- A relay's bypass row `connections` lists the relay bypasses of the
  systems its hyperlanes lead to, in numeric order, and
  `active_connections` lists the same ids; a relay with none has neither
  block. On load, 4.5.2 rebuilds a relay's `connections` from its lanes:
  after a swap of two relay systems the game's re-save lists each
  relay's new neighbours. A gateway's lists every other gateway bypass.
  Ruined gateways have `active=no` and no `active_connections`. A
  gateway type whose `on_build_complete` runs `activate_gateway` is
  active once built.
  The game fills in `lock_country`, `lock_remaining_days` and
  `is_manual_lock` on load, as it does for wormholes.
- `connection_type` in `common/bypass` says what a gateway type lists.
  With `any_other`, each lists every other of its type and no other
  type, as the base game's `gateway` and Gigastructural Engineering's
  `pgate` do. On load the game fills in a `pgate` row's `connections`
  and `active_connections` when they are missing, and gives an
  inactive one the active ones as `active_connections`. The base
  game's `gateway_ness` has `one_to_one`. The game writes none of its
  rows `connections`, with several in the galaxy, until a script's
  `link_to` joins two: each end then has the other's id in
  `linked_to`, `connections` and `active_connections`.
  `gateway_ness_ruined` has `active=no` and `gateway_ness_restored`
  `active=yes`. When one end goes, the game takes a link left on the
  other out on load. Tested in Stellaris 4.6.2.
- What a structure's construction added stays in the save after its row
  goes, unless its dismantle takes it back. An Arc Furnace leaves
  `orbital_arc_furnace_<n>_mod` as a `timed_modifier` item with
  `days=-1` on the planets of its system that its event picked, 12 of 14
  in one 4.5.2 system. It also leaves `d_arc_furnace_<n>` deposits, and
  its owner's `variables` keep `arc_furnace_counter`. A Dyson Swarm
  leaves `dyson_swarm_<n>_mod` on its star and `dyson_swarm_counter` on
  its owner. The Shroud Seal leaves `shroud_seal_modifier` in its
  system's own `timed_modifier`. A counter at 0 stays written as 0. The
  install's `on_dismantle_complete`, through the scripted effects it
  calls, names what goes: `dismantle_arc_furnace_effect` removes all
  four furnace modifiers and deposits whatever the stage. Types without
  `on_dismantle_complete`, such as the Dyson Sphere and the Science
  Nexus, add no such modifier.
- A country's `variables` lists one `name=value` line per variable,
  sorted by name in all 301 blocks of a 4.5.2 late-game save. The block
  stands after `flags` and before `next_transport_fleet_number` or
  `trade_conversions`; country 16 of the 4.5 sample has none. In 4.6.2
  `set_variable` writes the same form and a variable at 0 keeps its line.
  Variables written by hand in a block the save already had all loaded,
  and `change_variable` raised them from there, before and after another
  save. On an empire without the variable it starts from 0. A block of two
  counters, written into an empire that had none, was unchanged on load and
  after two days of play (4.6.2). The Arc
  Furnace raises `arc_furnace_counter` in its first stage's
  `on_build_start`, not when it is finished. Its stage modifiers and
  deposits come from the events its stages fire, each removing the
  last stage's, so a finished stage 4 leaves only
  `orbital_arc_furnace_4_mod` and `d_arc_furnace_4`. In that save they
  stand on 12 of Soyun's 14 bodies: all but the star and a barren world
  whose `d_society_3` a research station works.
- A ring world is its segment planets (`pc_ringworld_*`, the damaged
  classes too, and `pc_shattered_ring_habitable`) and its `ring_world_*`
  rows, with Gigastructural Engineering's `ringworld_*` rows of its
  larger rings. A section row has `planet=4294967295` and stands at radius
  45.20385, and no row or segment names another. Lachium (203) in the
  4.5 sample is mixed: two `ring_world_ruined` rows, six segments with a
  pre-FTL colony on 2447, and the Interloper at orbit 40, which is no
  segment. The 4.4 sample's fallen machine empire homes are Alpha Refuge
  (246, nine segments and one ruined row) and Gamma and Beta Refuge
  (ruined rows of country 15). The two damaged segments at Ter Meku (100)
  stand at orbit 100. The system gets `ring_world_built` when the site
  finishes and `ring_section_1..3` while sections finish. No vanilla
  ring type has `save_on_death`.
- When the editor deletes a ring world, each segment goes as a deleted
  planet does, its colony first, and each row as a deleted row does. Its
  system loses the flags of the ring's size, told by how far the ring
  stands from the centre: `ring_world_built_one` and
  `giga_has_titanic_ring` within 5 of 90, `_two` and
  `giga_has_behemoth_ring` within 5 of 134, `_three` and
  `giga_has_gargantuan_ring` within 5 of 179, and `ring_world_built`
  and `ring_section_1..3` for any other ring. The ladder flags `ring_NN`
  and the section counters stay. The star loses `has_megastructure`
  when no ring world segment or row is left in the system and no row
  names it. `ruined_ring_system`,
  `galactic_landmark_system`, the debris ambient objects and the
  owners' `has_ring_world` stay. A deleted body a country controls with
  no station leaves its `controlled_planets`, as Alpha Refuge's
  uncolonised segments are listed by their empire.
- A station orbits a body through its fleet's
  `movement_manager.orbit.orbitable.planet`, and the body names the
  station's fleet in `orbital_defence`. At Alpha Refuge three deep-space
  citadels (starbases 23, 24 and 25, fleets 71, 79 and 80) orbit
  uncolonised segments 624, 627 and 630, and the system's citadel
  (starbase 26, fleet 81) orbits the star 622. Nothing else in the save
  names the segment. When the editor deletes the ring, such a fleet stays
  where it stands and its `orbitable.planet` names the star.
- A built habitat's host has the planet flag `habitat<id>` and its
  system `has_habitat`. When the editor deletes a habitat, the host loses
  the flag, and the system loses `has_habitat` once no habitat is left.
  The game's World Cracker leaves a `habitat_central_complex_ruined` row
  in its place. The editor leaves none.
- A finished habitat, as `spawn_habitat_effect` writes it and as the
  editor adds one: `pc_habitat`, size 6, `carrier_binary_flags=1`, name
  key `HABITAT_PLANET_NAME` with the variable
  `prev.solar_system.GetName` holding the system's name,
  `binary_flags=65` (no moon bit and no bit 2 for its model),
  `moon_of=<host>`, planet flags `megastructure`, `habitat` and
  `habitat_level_1`, `entity=0` and
  `entity_name="<culture>_habitat_phase_03_entity"`. It stands at save
  angle −45 from its host, 19.798 out round a star and 9.899 round any
  other body; `orbit` holds that distance. The host lists it in `moons`.
  No owner and no colony. The install defines no
  `habitat_phase_03_entity` without a culture, so the editor writes no
  `entity_name` for a habitat in a system no one owns. The editor writes
  no `build_queue`, as for any body it adds; the game builds one on load.
- A habitat orbital is a `megastructures` row of type
  `habitat_major_orbital` or `habitat_minor_orbital`, spawned by
  `spawn_orbital_effect`: by the restored Habitat Central Complex round
  the habitat's host, by the habitat district events
  `megastructures.200`, `.210` and `.220` round another body of the
  system, and by the Void Dwellers start. Seen in a 4.5.0 save (row
  50331696 at star 114) and a 4.5.2 Void Dwellers save: the row starts
  with `name={ key="TARGET_ORBITAL_NAME" variables={ { key="prevprev.GetName"
  value=<name> } } }`, then `type`, `coordinate` equal to its body's
  (the effect's `orbit_distance = 50` and `orbit_angle = 50` don't show
  in it), `owner`, `graphical_culture`, `planet=<body>`, an empty
  `orbitals`, and no `save_on_death`. Its system lists it in
  `megastructures`, its owner in `owned_megastructures`, and the body has
  `megastructure=<id>` and the planet flag `has_orbital`, which the
  orbital type's own `on_build_complete` sets. In both saves `prevprev`
  is the body, which the events and the start pick with
  `random_system_planet`. The restored complex calls the effect straight
  from the system, so there `prevprev` is the system, and the editor
  fills the variable with the system's name. An orbital added on its own
  takes its body's name. No save has shown a
  restored complex's orbital yet. When the editor deletes a habitat it added
  since the file was opened, its orbital goes too. Deleting one the file
  held leaves the orbital's row and the body's `has_orbital`, a flag no
  4.6.2 script takes off. A body that has `has_orbital` gets the habitat
  without the orbital. One that holds any other megastructure gets both.
- A ring world's quadrants, as the game's build chain leaves them and as
  the editor adds them. Quadrants A to D stand at save angles 180, 270,
  0 and 90, the game's `orbit_angle` 0, 90, 180 and 270. A finished
  quadrant is three planets of size 10 round the system's centre, with
  no `moon_of`: `pc_ringworld_tech` 30° on from the quadrant,
  `pc_ringworld_seam` on it and `pc_ringworld_habitable` 30° back. A
  restored quadrant mirrors that. Tech and seam are named
  `NAME_Ring_Section`, and the habitable sections `NAME_Habitable_Section_A`
  to `_D` in the order they finish. Each has the planet flag
  `megastructure` and `entity_name="<culture>_ringworld_<part>_entity_01_entity"`,
  or no `entity_name` with no culture. `binary_flags` is 65, and 81 on
  the habitable section, whose `trigger_megastructure_icon` sets bit 16
  (Acahuabene in a 4.5.2 save with Gigastructural Engineering). A
  damaged quadrant is the `_damaged` classes at the same angles with no
  model or flag; the editor names them `NAME_Ring_Section`, as Lachium's
  are. A frame quadrant is a `ring_world_2` row with `name={ key=... }`
  first, then `type`, its owner and its owner's culture, and
  `planet=4294967295`. A ruined quadrant is a `ring_world_ruined` row
  with no name and no culture. No owner or colony on any segment.
- The game spawns a ring world's rows at radius 45.20385 and its
  segments with `orbit=45.20385` and points up to 45.41 out: its polar
  maths overshoots, by 0.45% on an axis and less between. Quadrant B's
  row stands at (−0.00045, −45.20385) and its seam at (−0.00226,
  −45.40862) (Acahuabene in a 4.5.2 save). Initializer segments have
  `orbit=45`. The editor adds a ring as the game builds one: rows and
  segments on the base game's angles take the points Acahuabene's ring
  has, scaled to the ring's radius, and segments `orbit=45.20385`.
- When the editor adds a ring world, the system gets the flags the build
  chain leaves (`ring_world_built`, and `ring_section_1` to `_3` while
  some quadrants stand unfinished), and the star the flags the chain
  leaves on it: `has_megastructure` under Gigastructural Engineering,
  none in the base game. The owner's `has_ring_world` and
  `has_built_or_repaired_megastructure` are not written. The editor
  clears the system only when asked: every body that is not a star and
  every belt go as a deleted body and a removed belt do, and the segments
  take the freed slots one generation on. No save shows what the game
  does with a starbase whose planet the frame removes. Acahuabene's
  outpost orbits its star throughout. The editor refuses to clear a
  planet a starbase orbits. A megastructure row that names a planet the
  clearing deletes goes first, as a deleted megastructure does. A ring
  goes in a system that holds other megastructures too, a Dyson sphere
  round the star included: the game runs such a save, though its build
  rules do not allow one.
- A ring world's site (`ring_world_1`) is one row on the star with
  `megastructure=<id>` on the star. Under Gigastructural Engineering the
  site's `giga_set_has_mega_flag` also gives the star `has_megastructure`.
  The base game's site script sets no such flag. No `ring_world_built`
  is set at the site under Giga.
- Gigastructural Engineering's vanilla-size ring world, as it built
  Acahuabene: rows named `"Ring Section A"` to `"D"` (plain text, not
  keys) in `mammalian_01` for any culture outside its ten, segments named
  `"Ring Section"` and `"Habitable Section A"` to `"D"`, models
  `<culture>_vanilla_{tech,seam,gaia_habitable}_entity` for its twenty
  cultures and the base game's `<culture>_ringworld_*_entity_01_entity`
  for others, segment flags `forbid_guillis_planet_modifiers`,
  `megastructure`, `colony_event` (tech and habitable) and
  `giga_ringworld_van` (habitable), system flags
  `giga_forbid_planet_dismantlement` and `ring_01` to `ring_04`, with
  `ring_world_built` set before `ring_04`, and the system variable
  `ring_segments` counting finished sections, back to 0 at the fourth.
  The system's `variables` block stands after `flags`, names in order.
  The editor writes all of that. It leaves out the Bulk Matter Cache
  planet, the `giga_system_bm*` variables, the country's flags and
  counters, and the queues and survey entries the game adds.
- Gigastructural Engineering's titanic, behemoth and gargantuan rings,
  from its scripts unless marked. Each is a site on the star
  (`ringworld_<size>_0`), a stage that spawns four frame rows
  (`ringworld_t_3x_segment`, `_b_`, `_g_`) at `orbit_distance` 90, 134
  and 179, and a stage per row that spawns its three segments, as the
  base game's ring does. The rows are spawned with
  `graphical_culture = mammalian_01` and named "Ring Section E" to "H",
  "I" to "L" and "M" to "P". In a save the titanic ring's rows stand
  at 90.4077, exactly twice the base game's 45.20385 (Ruinam, 792), and
  the behemoth's segments at `orbit=134.60702`, 134/45 of the base
  game's (Davassa, 315), so the editor scales the base game's points to
  the radius. Tech and seam sections are size 10 and the habitable
  section 20, 30 or 40 (30 seen at Davassa). Models are
  `<culture>_<size>_{tech,seam,gaia_habitable}_sector_entity`, with
  `mammalian_01` for a culture Giga lists none for. The habitable
  section has `timed_modifier` `giga_<size>_housing` with `days=-1`,
  written after `bombardment_damage` and before `flags` (Davassa's
  8412). Segment flags are `forbid_guillis_planet_modifiers`,
  `megastructure`, `colony_event` (tech and habitable) and
  `giga_ringworld_tit`, `_beh` or `_gar`; a behemoth's habitable
  section has `giga_ringworld_tit` too (seen at Davassa). The system
  gets `giga_has_<size>_ring` from the site, `ring_world_built_one`,
  `_two` or `_three` when the fourth section finishes, and the variable
  `t_`, `b_` or `g_ring_segments`. The star gets `has_megastructure`.
  Each habitable section takes the next free flag of the system's
  ladder `ring_01` to `ring_32` and is named "Habitable Section" with
  its letter, so beside a base game ring holding `ring_01` to `ring_04`
  a titanic ring's sections are E to H. The editor names them from the
  flags the system holds. Giga's build rules ask for the ring inside it
  first; the editor adds any size round any single star whose rings it
  does not overlap, a radius within 5 of a ring's segments or rows.
  Ruins are `ring_world_<size>_ruined` rows at the frame points (Ruinam
  holds four titanic ruins at 90.4077 beside four base game ones), and
  `ring_world_<size>_restored` is built over one. The game's
  `set_ruined_megastructure` ruins none of the larger rings' rows, so
  the editor adds no damaged quadrant to them. Davassa's damaged
  behemoth sections, size 10 with `behemoth_ruined_*_sector_entity`
  models, come from a fallen empire's setup, not from that effect.
- Every Hyper Relay stands exactly 1.05 × `inner_radius` from the
  system's centre: 330 of 330 rows across three 4.5 saves of one game,
  and every relay build order too. The angle follows no rule: it is the
  player's click or the AI's pick. In a 4.5.1 late-game save, waystation
  starbases stand at the same distance, each at its own angle. A built gateway is probably
  placed the same way, which hasn't been checked in game. A relay,
  gateway or L-Gate added anywhere else in the system works in game (checked
  on 4.5), so the editor adds one where the player clicked.
- `graphical_culture` on a row is the culture its model is drawn in. It
  is missing on ruins, L-Gates and most rows without an owner. Where a
  row has both, it matches its owner country's `graphical_culture`,
  except on Hyper Relays, which keep their builder's. A row with an owner
  that names none is assumed to use its owner's. That hasn't been checked
  in game. A row with neither is drawn with the bare entity its type names.
  Most built types have no such entity, only one per culture:
  `think_tank_3` names `thinktank_phase_03_entity`, and the install defines
  only `<culture>_thinktank_phase_03_entity`, for 21 cultures. An unowned
  `think_tank_3` row with no culture was flat black in 4.6.0. The game
  doesn't give the row a culture on load or over a month, and
  `set_graphical_culture = mammalian_01` in the console gave it its textures.
  Ruins and L-Gates name a bare entity that exists, and the rows of them the
  game writes have no culture.
  Unowned rows written with `mammalian_01` for a Science Nexus, a gateway
  and a Hyper Relay had their textures in 4.6.0, as did an owned Science
  Nexus beside them.
- A starbase's position is its station fleet's
  `movement_manager={ coordinate={ x y origin } }`, reached as
  `starbase_mgr.starbases.<id>.station` → `ships.<id>.fleet` → `fleet`.
  Sol's starport in the 4.4 sample stands at (21.6, −21.6). In a 4.5.1
  late-game save, a system's main starbase stands at (a, −a) with
  a = 11.7 + 0.33 × the star's `planet_size` in 509 of 558 systems. The others are
  in systems with no star body at the centre. Deep-space citadels stand
  wherever they were built.
- An orbital ring is a starbase of level `starbase_level_orbital_ring_tier_<n>` and
  type `sorbital_ring`, or that of its modules, such as `sorbital_habitation`
  on most rings of the late saves, so only the level tells a ring. It is
  listed after the system's main starbase. Its entry names no planet. In a
  4.5.2 autosave its station fleet stands exactly on
  its planet's coordinate, and two links tie the two: the fleet's
  `movement_manager.orbit.orbitable.planet` names the planet, and the
  planet's `orbital_defence` names the station fleet. Every starbase's
  fleet has the same `orbitable` link, a waystation's excepted. A main
  starbase's names a body of its system although the station stands off it
  at (a, −a). The planet's `planet_orbitals` does not list the ring.
- A colony moved with its orbital ring into another empire's system keeps
  its owner, and so does the ring, until the next month tick. Then the
  owner of the system's main starbase takes both. The ring's fleet moves to
  that country's `owned_fleets`, its ship takes the country's culture and
  design, and its queues change owner. The new owner can build on the ring.
  A move between two systems of one owner changes neither owner. Tested in
  Stellaris 4.6.2 on a 4.6.0 save.
- A construction ship keeps building at a planet that has moved to another
  system when its `build_megastructure_fleet_order.coordinate` names the
  new system. It finishes from where it stands in the old one, and the
  structure stands at the planet. An Arc Furnace sets the star flag
  `arc_furnace_construction` when a build or an upgrade starts, and its end
  removes the flag from the system the furnace stands in. So the old
  system keeps the flag for good (4.6.2). The scripts of the Dyson Sphere
  and the Galactic Crucible refuse a build in a system with the flag. The
  Dyson Swarm's reads it only to hide a finished swarm from the outliner.
- An Arc Furnace at stage 3 or 4 gets no income from its
  `d_arc_furnace_<n>` deposits until its row has an `overclock_type`. The
  editor writes none on a change of stage. The game writes the balanced one
  within a day of loading, so the income booked for the first month is low
  and the next month's is right (4.6.2).
- The station ship's `graphical_culture` is the starbase's culture.
  Every station ship in both 4.x samples names one.

## Stored resources

- A country keeps what it has stored in
  `modules/standard_economy_module/resources`, one `<resource>=<amount>`
  line each, in the order of the install's `common/strategic_resources`.
  Nothing else in the save repeats the amounts.
- Zeros are never written. A country with nothing stored has the module
  and no `resources` block.
- Pre-FTL civilisations, marauders and most enclaves have no
  `standard_economy_module`.
- The storage limit isn't in the save. In 4.6.2 an amount over it loads,
  and at the end of the month the game cuts it to the limit and sells or
  loses the rest. A negative amount loads too, and the next income is
  added to it.

## Leaders

- `leaders` holds a row per leader. A dead one is `<id>=none`, but the
  game keeps some whole with a `death_date`. An empire's leaders are the
  ids in its `owned_leaders`, envoys included. `country` on a leader is no
  guide, because a candidate for hire has it too.
- `age` is the age on the leader's own `date`, not today. The real age is
  `age` plus the whole years from `date` to the save's date. A hired leader
  often has `age=0` and a birthday as its `date`, and the game reads both
  forms: in 4.6.2, 34 stored on `2200.01.01` shows 35 in 2202, and `age=0`
  with a birthday 70 years back is 70.
- `days_frozen=<days>`, after `background_planet` and before the traits, is
  on a leader whose ageing stopped for a while. The game takes those days
  off the years since `date`, which it leaves alone, and rounds part of a
  year down, below 0 too: in 4.6.2, 34 stored on `2200.01.01` with 3600
  frozen days is 25 on `2201.12.28`. No sample save has the line.
- `experience` counts within the level, and the line is left out at 0. The
  game's top level is 10. In 4.6.2 a leader of level 12 loads and works.
- A higher `level` alone brings no trait picks. The offer on the table is
  a run of `available_trait="<key>"` lines straight before the traits, and
  `available_trait_selections=<n>`, straight before the offer, counts the
  picks after that one. The line is left out at 0. From level 1 to 5 the
  game writes an offer of two and `available_trait_selections=3`. In 4.6.2
  an offer written by hand was taken as the game's own is, and the game
  rolled the next one, with the veteran classes at the pick for level 4. A
  count with no offer before it is never rolled.
- An offer is two traits the leader has no tier of, or more with a bonus,
  after a higher tier of one they have where there is one. The class's four
  veteran classes are offered alone, and so are three destiny traits. No
  offer in the 4.4 to 4.6 saves read held a negative trait.
- 4.x writes `date=` and `recruitment_date=`, then two tabs, then the
  quoted date.
- A 4.x name is `name={ full_names={ key="%LEADER_2%" variables={ … } }
  use_full_regnal_name=yes }`, a format over two parts, or a single key.
  Some have a `regnal_number` too. A key the install has no text for
  shows as typed. 3.7 and 3.9 saves write a name typed in the
  empire creator with `literal=yes` beside its key. In 4.6.2 a name the
  editor wrote that way shows as typed, on a ruler and on another leader,
  and is still there after a month's play and a save. 3.4 writes `first_name`
  and `second_name` instead of `full_names`.
- A ruler made in the empire creator has a `design`, which repeats the name
  and holds the exact `portrait` with its `texture`, `attachment` and
  `clothes`. 3.4 writes `hair` for `attachment`.
- Traits are `traits="<key>"` lines straight before `level`. A higher tier
  is a key of its own that takes the lower one's place. In 4.6.2 the game
  kept a trait of another class, two that exclude each other and more than
  a leader usually has. 3.4 keeps them in `roles`, a block per
  class with `trait="<key>"` lines, and has other classes (`governor`,
  `admiral`, `general`, `ruler`).
- `council_location` names a seat, a row of
  `council_positions/council_positions` whose `type` is the seat's
  (`councilor_defense`). `location` is the leader's posting: a `type`
  (`ship`, `planet`, `army`, and for envoys `empire`, `federation` and
  others) and an `id`.
- From 4.x a `type=planet` posting's `id` is a colony's, whose `governor` is
  the leader. The same number is often another planet's: in the 4.6 sample
  governor 86 is posted to 553648128, a colony on planet 3 and also the id
  of the system's star. `colony.<id>.carrier={ type=planet reference=<id> }`
  names the planet, and `type=ship` the arkship a nomad colony stands on. A
  3.x save has no `colony` table, and there the `id` is the planet's.
- A country's `ruler` is its ruler, and `government/heir` the heir. Both
  are in its `owned_leaders`, and every leader in that list has the
  country's id as `country`.
- The leaders an empire may hire are in
  `modules/standard_leader_module/leaders`, and in no `owned_leaders`. They
  have `recruitment_date="0.01.01"` and share a `date_added`, the day the
  game last rolled the pool, `LEADER_POOL_REFRESH_TIME` (1,800 days in
  4.6.2) before it rolls the next. The list goes with its last id.
- When an empire hires one, the id goes to the end of `owned_leaders`, the
  pool's last id takes the place left, and `recruitment_date` becomes the
  day. The leader keeps `date_added`, which one the game makes straight
  into `owned_leaders` doesn't have.
- `leaders` is a slot table as planets are. `last_created_leader` is the
  id made last, not the highest.
- A leader's keys keep one order, in 6,500 leaders from 4.4 to 4.6: `name`,
  `species`, `portrait`, `gender`, `country`, `creator`, `class`, `tier`,
  `experience`, `location`, `council_location`, `leader_terms`,
  `leader_flags`, `date_added`, `date`, `death_date`, `recruitment_date`,
  `age`, `flags`, `variables`, `job`, `background_stratum`, `ethic`,
  `background_planet`, `cooldown`, `custom_description`,
  `custom_catch_phrase`, `days_frozen`, `design`,
  `available_trait_selections`, `available_trait`, `traits`, `level` and
  `bonus_skill_level`. `background_stratum` is written from 4.6.
- `background_planet` has `type=ship` for a leader from an arkship, and
  the null id for a paragon. A species with `gender=indeterminable` has
  leaders without a `gender`.
- What names a leader, in six 4.5 and 4.6 saves up to 2473:

  | Where | Without the leader |
  |---|---|
  | A country's `owned_leaders` and pool | The id goes |
  | A country's `ruler`, `government/heir` | The line goes |
  | A council seat's, ship's or army's `leader`, a colony's `governor` | The line goes |
  | `spy_networks/<id>/leader` | The line goes |
  | `foreign_envoys` in a `relation`, a federation's `federation_progression/envoy`, `galactic_community/emissaries` | The id goes, and the list with the last |
  | An ideology's `ideologies/ideologies/<id>/advocates`, from 4.6 | The list goes with its last id |
  | `patron_relations/<id>/leaders` | The null id, since each place in the list is a post |
  | A first contact's `leader` while `status=in_progress` | The null id |
  | An astral rift's `leader` while a fleet explores it | The rift waits for an explorer |
  | The top-level `saved_leaders`, a `<key>=<id>` list for scripts | The null id |

  A `location` of type `first_contact_system`, `empire`, `spy_network`,
  `federation`, `galactic_community` or `shroud` is an envoy's at one of
  these, and `ideology` an advocate's. An ideology without one has no
  `advocates`. In none of them was a leader named who was gone, but for an
  envoy left in a `relation` now and then.
- The game leaves a dead leader's id in a `saved_event_target`, in the
  `scope` of an event under way, in a finished first contact, rift or dig
  site, and in a country's own `saved_leaders`.
- Most leaders who die become `<id>=none`. The game keeps some whole, such
  as those in the top-level `saved_leaders`, with a `death_date` and no
  `country`.
- In 4.6.2 a leader dismissed by hand, as a tombstone out of
  `owned_leaders`, the council seat and the post, left a seat that offers
  candidates. A leader moved to another empire stayed there: a councillor
  got a ship, and an empire whose ruler was moved had a new one on the
  first day.
- In 4.6, two months after the edits, a hired candidate, a moved ruler and
  added leaders all stayed as written. The heir of the empire the ruler
  left took over within a day, and it had a new heir within the two months.
  The added leaders, one of them a paragon, had no
  `leader_pending_negative_traits_unmodified`, and needed none.
- A paragon is a leader the game's scripts make once. The script makes a
  template, and hiring them adds a copy, last in the empire's
  `owned_leaders`, while the template stays. Most templates have no
  `country`, are in no `owned_leaders` and often have a `death_date`. A
  template from the shroud's scripts is in the `owned_leaders` of a hidden
  country named `NAME_leader_country`, with `type="faction"`, a type no
  empire has.
- A template and its copy both have the paragon's `custom_description`.
  Most copies have a leader flag of their own in `flags`, which the template
  lacks, and a top-level `saved_event_target` of the same name points at the
  copy. For Scru and the Oracle, whose copies have no flag, the target names
  the template. The target and the flag in the global `flags` that stops a
  second offer both stay when the paragon dies. A dead paragon the game
  keeps has their flag and a `death_date`, but may have no `country`.
- `leader_flags` is a sum of bits: 1 for an event leader, who never leads a
  faction or wins an election, 2 for an immortal one and 4 for a hidden age.
  A paragon's has 448 beside them, and a paragon with none of the three has
  no such line. Other leaders have the line too: in the 4.4 sample 25 have
  450, 451, 835 or 1472. In 4.6.2 a paragon born in 1476 without the line
  died within a month, and one with `leader_flags=454` lived.
- In 4.6.2 `set_immortal = yes` on a leader without the line wrote
  `leader_flags=450`, and `set_immortal = no` took the line out again. Aged
  200, leaders with the 2 lived through a month and those without it died,
  legendary ones too. An immortal leader's Resilient gave 10% less upkeep in
  place of its 20 years.
- `tier` is a leader's rarity, a key of `common/leader_tiers`. In 4.6.2 one
  written by hand stayed over a month and a save and reload. Legendary leaders
  didn't count towards the leader limit and renowned ones did, which no
  definition says. A tier the game doesn't know went back to
  `leader_tier_default` as the save loaded, with a line in `error.log`. The
  ascension effects give their traits mostly to leaders of the default tier.
- Each paragon has a `species_db` row of their own, named `UNKNOWN`, with
  their portrait and the null id for its `home_planet`. In 4.6.2 a row
  written one past the highest index loaded with `last_created_species_ref`
  left alone, and the game numbered its next species after it.
- In 4.6.2 eleven paragons written by hand loaded with their names,
  portraits and traits. Those with their leader flag got their stories. One
  who had died was added again under a new id, and their old target, pointed
  at that id, found them.
- Gray is made by the event `graygoo.499`: a country with `type="gray"`
  named `NAME_Gray`, whose leader they are until they take a form, and the
  global targets `gray_country` and `gray_owner`. In 4.6.2 the event, left
  waiting on an empire, made them within a day, and the player picked a
  form in Contacts. Seven empires the computer runs picked none in five
  days. A second Gray took over both targets, and the first could no longer
  change form. See [Pending events](#pending-events).
- Hiring Sero (leader flag `nomadic_naturalist`) sets the country flag
  `hired_nomadic_naturalist` and leaves `nomads.1522` waiting for a day,
  which puts a pre-sapient species on the capital. Hiring Seralune
  (`nomadic_princess`) sets `hired_nomadic_princess` and leaves
  `nomads.1585` waiting for 720 days and up to 120 more, which marks three
  places to visit. Both events fired in 4.6.2 from a save written by hand.
- The nomads offer an empire no other paragon while it has a
  `hired_nomadic_*` country flag. `hired_nomadic_princess` also keeps
  Seralune from being dismissed. The end of her story (`nomads.1625`) takes
  it off and sets `princess_can_die`. Her death (`nomads.1630`) does the
  same, but only in an empire without `princess_can_die`. Nothing takes off
  Sero's.
- Hiring Orun Veyth, Unit Solace or Th'aal Hask'Guron (leader traits
  `leader_trait_nomadic_revenant`, `_caregiver` and `_champion`) sets
  `hired_nomadic_revenant`, `_caregiver` or `_champion` and a variable:
  `revenant_oath` at 1, `caregiver_contracts_completed` or
  `champion_trophies_collected` at 0. Orun's and Th'aal's rise only while
  the empire has their flag. The first two multiply effects of the
  leader's trait. The trophies multiply those of the deposit
  `d_trophy_hall`, which hiring Th'aal adds to the capital, and nothing
  of the trait's.
- Tuborek's species is the one the global event target `fallen_4_species`
  names, which the script of a fallen empire saves. The 4.5 and 4.6 samples
  have it and the 4.4 one doesn't. Scru's is of one of eight classes, never
  that of the empire's own species.
- The places in Seralune's story are picked by their distance from the
  capital. An empire with the country flag `princess_poi_every_memory` has
  been to the last of them, or has taken option `nomads.1600.b` at her first
  memory, and a second story there would never end.
- While her story is under way the country's `events` hold an `event_chain`
  block with `event_chain="nomadic_princess_chain"` and a `scope` naming the
  country. The country's three points of interest name the chain too.
- An empire has a fixed number of envoys. In 4.6.2 the game put it right
  within a day: an envoy more and an idle one went, the added one where the
  rest were busy, and each envoy dismissed or moved away got a replacement.
- A fleet exploring an astral rift is missing in action, with
  `mia_type=mia_explore_astral_rift`, `return_date="9999.01.01"`, the
  rift's point in `mia_from` and an `explore_astral_rift_fleet_order`. In
  4.6 the game drops the order when the rift has no explorer, but the fleet
  was still missing two months on. So the editor brings it back.
- Every fleet has `valid_for_combat=yes` in its `properties` (`settings` in
  4.4) but one missing in action. The game leaves `mia_type` on a fleet that
  came back.

## Government

- A country's `government` holds its `type`, `authority`, `civics`,
  `origin`, `heir`, `council_positions` and `picked_council_types`. Nothing
  else in the gamestate or `meta` repeats them, except that
  `timeline_events` keeps the origin as history. Space creatures have no
  `government` and no `ethos`. Enclaves, marauders and pre-FTL
  civilisations have both.
- `civics` is a list of quoted keys, one per line. 3.4 to 3.9 write its
  opening brace on the key's line, as they do every block.
- Ethics are `ethos={ ethic="<key>" … }`, a line each, through 4.4, and
  `ethos={ ethics={ "<key>" … } }` from 4.5.
- An ethic costs 1 point, a fanatic one 2, and an absolute one or the
  gestalt consciousness 3. An empire has 3 points and one ethic per axis
  (`category`). A fallen empire may hold one fanatic ethic alone.
- In 4.6.2 a civic whose requirements fail is kept and is inactive. The
  game raises its "Inactive Civics" alert, and the civic blocks the next
  reform. Three civics in two slots are kept too. The government's `type`
  stays as it was.
- In 4.6.2, policies the new ethics forbid are kept on load, and the game
  moves them to allowed ones later. Pops drift towards the new ethics over
  the years.
- `government_date` is the day the next reform is free, 20 years after the
  last.
- A council seat is a row of `council_positions/council_positions`,
  `<id>={ country type leader }`, with no `leader` line while it is empty.
  The country lists the row's id in `government/council_positions` and the
  type of each seat it picked in `picked_council_types`. The leader's
  `council_location` names the row. 3.4 has no council.
- Some civics bring a seat of their own, `councilor_<name>` for
  `civic_<name>` in most cases, as `common/governments/councilors` says.
- A seat that has gone is `<id>=none` until the game gives its slot to a
  new one, one generation on. In pairs of autosaves from 3.9 and 4.5
  campaigns, a reformed empire's old seats were gone from its list and
  read `<id>=none` or were taken over. No list held a dead id, and no
  leader's `council_location` named one.
- The game leaves out `council_positions` and `picked_council_types` when
  they are empty. In 409 saves from 3.4 to 4.6, no government had an empty
  `civics` list or lacked one.

## Species

- A species is a row of `species_db`. Its traits are `trait="<key>"` lines
  in `traits={ }`, the same from 3.4 to 4.6. A species with a new trait is
  a row of its own, so a trait there is every pop's in every empire. Row
  `0` has no name and an empty `traits`.
- `base_ref=<id>` names the species a row was made from. Many rows of a
  late save have one. In `4.4-early.sav` species 21 names itself.
- The game keeps the list as written, with opposites, two climates or the
  same trait twice, and the pops' output and habitability follow within a
  month. It puts a missing `trait_organic` back at the end, and drops a
  trait it does not know with an error in the log (4.6.2).
- A trait written on a base species stays on that row. The species made
  from it keep their own lists (4.6.2).
- 4.x counts pops as `pop_groups.<id>.size`, with the species in
  `key.species`. Up to 3.14 each pop is a row of `pop` with its own
  `species`, and its `planet` is the planet's id.
- An empire's pops are those on the ids in `country.owned_planets`:
  colonies in 4.x and planets before it. A colony aboard an arkship has no
  planet, so only that list gives its owner.

## Pre-FTL civilisations

- A pre-FTL civilisation is a country with `type="primitive"`, and its age
  written twice: `preftl_age="steam_age"` and a flag of the same name in
  `flags`. The game's scripts read the flag, so a country whose two
  disagree gets the wrong age's content.
- Most have one colony, on their homeworld, and no fleet. In a 4.5.2 save
  one in the early space age has six colonies in one system. In two 4.5.1
  saves one in that age owns a fleet of one `shipclass_military_station`,
  which orbits its homeworld and stands in the system's `fleet_presence`.
  No key of the planet names it. An empire's observation post is that
  empire's fleet, and is the planet's `shipclass_orbital_station`.
- The ages are `common/technology_ages/preftl`, chained by `next_age` from
  `stone_age` to `early_space_age`. `set_pre_ftl_age_effect` in
  `common/scripted_effects/pre_ftl_scripted_effects.txt` sets one. It takes
  the ten age flags off, sets the field, the new flag and
  `recently_advanced`, starts the technology situation, and by age gives
  two civics, an emblem with two colours and new buildings. From the
  machine age on it also adds two blockers, `d_failing_infrastructure` with
  `d_decrepit_dwellings`, or with `d_collapsed_burrows` for a hive mind.
- The government's `type` follows the civics, whatever the authority. In
  four saves from 4.4 to 4.6, 21 of 24 pre-FTL countries have
  `gov_tribal_society` in the stone and bronze ages, `gov_feudal_realms`
  from iron to steam and `gov_fragmented_nation_states` after that. Each of
  the three asks for its ages' two civics in `common/governments`. Two hive
  minds have `gov_hive_mind`, and the Fear of the Dark neighbour has a
  government and civics of its own.
- Of the types of government a country can have, the game gives it the one
  with the biggest `weight`, says `99_README_GOVERNMENT.txt`, and the first
  listed of those that weigh the same.
- Open question: an age the game itself moves a country to does not always
  change its government. Between the 2413 and 2473 saves of one 4.x game,
  two countries went from the stone age to the iron age and kept their
  stone age civics, one of them with `gov_tribal_society`. A third changed.
- Progress to the next age is a `pre_ftl_tech_progress_situation` in
  `situations.situations`, which the country lists in
  `events.situations`. The country has one. In a 4.6.2 test, setting an
  age from the console started a second beside it, with `progress=0` and
  no `flags`. The editor sets the one it has back to that.
- A civilisation that destroys itself runs `nuke_pre_ftls_effect`. The
  planet loses its colony and gains the flags `pre_ftls_nuked_themselves`
  and `nuked_planet_anomalies_disabled`. A natural planet also becomes
  `pc_nuked` with a `d_metal_boneyard`. A month later the country is
  `<id>=none`, and its leaders, situation, spy networks and the other
  countries' `relation` with it are gone. The planet keeps its
  `original_owner` and, in the game's own save, a `colony` naming the
  tombstone, which the editor takes out.
- The game clears two things itself in the first month, so the editor
  leaves them. An empire's `espionage_manager.spy_networks` still lists its
  network in a removed civilisation: 38 such ids in an edited 4.6.2 save
  were all gone a month later. A colony's `final_designation` names the old
  age, `col_pre_ftl_steam`, until the month turns, and the planet's window
  shows it as the heading until then.

## Flags

- The galaxy, a system, a planet and a country each keep their flags in
  a `flags` block, and every level writes the same two shapes. A plain
  flag is `name=<date>`, the hour the flag was set
  (`precursor_3=62808000` on system 0 of the 4.5 sample). A timed flag
  is a block, as on planet 2 of the 4.5 sample:

  ```
  3_year_owner_change_flag=
  {
  \tflag_date=62808000
  \tflag_days=636
  }
  ```

- No flag carries a value. Numbers live in `variables`.
- A script's `name@scope` is saved as the name with the scope's id
  appended: the 4.5 sample's planet flag `prospected_by16777222=62815104`
  is `prospected_by@<country 16777222>`.
- The game keeps a timed flag past its days, and ignores it when a
  script tests it. A late 3.14 save held 56 of its 161 timed flags past
  expiry. Neither day-one sample has one yet.
- `leader_flags` and a country's `policy_flags` are not flags.
- Where each level's block stands:
  - The galaxy's is the top-level `flags=` after `galaxy_radius` and
    before the first `saved_event_target`. It always holds
    `game_started`.
  - A system's comes just before `initializer`.
  - A planet's comes after `bombardment_damage` and any
    `timed_modifier`, before `planet_modifier` and `entity`.
  - A country's comes after its `timed_modifier`, or after
    `default_planet_automation_settings` when it has none, and before
    `variables` or `trade_conversions`. Country 5 of the 4.6 sample has
    no flags and no block, so its `timed_modifier` runs straight into
    `trade_conversions`.
- A system, planet or country with no flags has no `flags` block. The
  editor takes a block away with its last flag, but leaves the global
  block in place even when it is empty.

## Global flags

- The top-level `flags={ ... }` block holds the galaxy's global flags,
  one per line, in the shapes under "Flags". `game_started=62808000` is
  always present, and the 4.6 sample holds the timed
  `asteroid_sighted_pre_ftl_global` with `flag_days=3600`.
- Event `distar.8000` in `events/distant_stars_events_3.txt` fires only
  from `on_game_start`. It rolls the L-Cluster outcome and sets at most
  one of these:
  - `gray_goo_crisis_set` with `active_gray_goo`, for the Gray Tempest
  - `dragon_season`, for the L-Drakes
  - `gray_goo_empire_set`, for the Dessanu Consonance

  When none of them is set, the cluster is empty. `active_gray_goo`
  only drives the Tempest's scripted text. The outcome flags carry the
  same date as `game_started`.
- `distar.10950` reads those flags when a gate first opens and sets
  `l_cluster_opened`. Once that flag is set, the outcome has spawned.
  The game's own test events `graygoo.25`, `graygoo.29` and
  `graygoo.30` (`events/gray_goo_events.txt`) switch outcomes only by
  removing and setting these flags.
- The 4.5 sample rolled the Gray Tempest, and its two flags close the
  block. The 4.4 sample has L-Gates and none of the outcome flags.

## Pending events

- An event waiting to fire for a country is a `delayed_event` in the
  `standard_event_module` that opens its `modules`. Those stand first in
  the module, ahead of its `accumulated_anomaly_spawn_chance`, and a module
  with neither is an empty block:

  ```
  delayed_event=
  {
  \tevent="graygoo.499"
  \tdays=1
  \tscope=
  \t{
  \t\ttype=country
  \t\tid=0
  \t\topener_id=4294967295
  \t\trandom={ 0 3926413510 }
  \t\trandom_allowed=yes
  \t\tfrom=
  \t\t{
  \t\t\ttype=country
  \t\t\tid=0
  \t\t\topener_id=4294967295
  \t\t\trandom={ 0 1150170284 }
  \t\t\trandom_allowed=yes
  \t\t}
  \t}
  }
  ```

- In saves from 3.4.5 to 4.6.2 every empire has the module, fallen empires
  included. Space creatures and hidden countries may have none. 3.4 writes
  no `opener_id`.
- In 4.6.2 an event written by hand fired on the day due, whether it went
  first, last or into an empty module. It needs a `scope` with `type` and
  `id`: without one the game drops it and logs that it was fired on
  `no_scope`. `days`, `random` and `from` may be left out, and any 32-bit
  number does for `random`.

## Precursor intros

- A precursor's intro is the event `on_survey_planet`'s `random_events`
  may fire whose trigger tests the precursor's region flag:
  `precursor.1`, `.500`, `.1000`, `.1500` and `.2000` for the Vultaum,
  Yuht, First League, Irassian and Cybrex, and `ancrel.2000`,
  `ancrel.1`, `cstorms.100` and `cstorms.200` for the other four.
- Each of the five classic intros, fired from the console on a 4.6.2
  day-one save, wrote the same shape on the empire:
  - the country flag `<x>_intro`, dated the save's date;
  - an `event_chain` record in the country's `events`, with
    `event_chain="<x>_chain"` and a `scope` naming the country
    (`type=country`, even where the script begins the chain on ROOT,
    the ship), with `root`, `from` and `prev` naming the ship and the
    planet surveyed;
  - two `delayed_event`s, `story.5` in 30 days and `tutorial.1337` in 5,
    and the artifacts the option grants.

  None of the five sets a global flag.
- A chain record whose scope is the country alone is written as the 4.4
  sample's `survey_habitable_worlds_chain`:

  ```
  event_chain=
  {
  \tevent_chain="vultaum_chain"
  \tscope=
  \t{
  \t\ttype=country
  \t\tid=0
  \t\topener_id=4294967295
  \t\trandom={ 0 2696463898 }
  \t\trandom_allowed=yes
  \t}
  }
  ```

  A chain that has gone on carries `counter={ <name>=<n> }` after its
  scope, and a completed one leaves `completed_event_chain="<x>_chain"`
  in `events`. The records come after the special projects and before
  the completed chains.
- An empire that already has a precursor holds an intro flag, a chain
  record or completed chain, or, for a Lost Makers origin, the
  `lost_makers_<region flag>_selected` its intro's trigger asks for.
- A chain's progress shows first in the country flags its events set,
  and only later in its counter: `precursor.1505` sets `irassians_1`
  before the Irassian counter rises. The flags are read from the events
  whose `event_chain` names the chain, so they need not share the intro
  flag's stem (`irassians_1`, `league_world_found`). An empire holding
  one counts as having a precursor. The events those fire are not
  read: they are shared, and `forceofwill.3400` would make
  `lost_maker_knowledge_restored` a mark of three precursors.
- `AddPrecursor` writes the intro flags, the intro's global flags and a
  chain record scoped to the country alone. It leaves out the delayed
  events, the artifacts and anything aimed at the ship or the planet.
  Whether a chain begun this way runs as one the survey began is not
  yet checked in game. Undoing `RemovePrecursor` writes back the flags
  and the record as the save held them, `root`, `from` and `prev`
  included, in the places they stood.
- No sample save writes an empty `events` on one line (`events={ }`):
  4.4 to 4.6 write `events=` with the braces on lines of their own, and
  3.4 writes `events={` with the closing brace on its own line. A record
  written into a one-line block opens it onto lines of its own.
- The other four begin no chain at their intro. Each sets the empire's
  `<x>_intro` and the global `<x>_started`, which their trigger needs
  unset, so only one empire of a galaxy gets each. Fired from the
  console on a 4.6.2 day-one save, each also wrote on the planet
  surveyed (Baol `baol`, Zroni `zroni`, Jinxon `inetian`, Adakkaria
  `adakkaria`):
  - Baol: a site entry `type="grunur_digsite_1"` with `difficulty=2`,
    `index=0 clues=0 last_roll=0 days_left=90` and null excavators, and
    the star flag `first_grunur_site<country>` on the planet's system.
  - Zroni: a `zroni_digsite_1` site with `difficulty=1`, the star flag
    `first_zroni_site<country>`, the country flag
    `zroni_arc_chain_<planet>`, a new deposit `d_zro_deposit_2` last in
    the planet's `deposits`, and `binary_flags=72`, the
    `prevent_anomaly` bit with 64, written after `name` on a planet that
    had none. Its `carrier_binary_flags` also went from 1 to 3; why is
    not known, and the editor leaves it.
  - Jinxon and Adakkaria: `anomaly="STORMS_PREC_WM_ONE"` or
    `"STORMS_PREC_ONE"` after `planet_orbitals`, the planet in the
    empire's `events.anomalies`, and `surveyed_by=<country>` after
    `entity` or `entity_name`. Baol and Zroni, fired the same way, wrote
    no `surveyed_by`, so it comes with the anomaly's target, not the
    survey.
- The game shows a dig site only once its planet is surveyed: a site
  the editor placed on an unsurveyed planet stayed hidden in game. A
  real intro always fires on a survey, so `AddPrecursor`
  writes `surveyed_by=<country>` for a site as it does for an anomaly,
  on a planet that names nobody. Since `surveyed_by` names only the first
  surveyor, it also puts the planet in the empire's
  `surveyed_deposit_holders`, in its place in the list's order, unless
  the empire lists it already. Whether the game reads that list to show
  a site to a second surveyor has not been checked in game.
- An anomaly an event adds does not run its category's `on_spawn`: after
  the Jinxon intro and two game days on 4.6.2, the save held no
  `precursor_world` anywhere. The editor writes none of it.
- The research Zroni grants, `add_monthly_resource_mult`, shows only as
  progress in the empire's `tech_status`, so `AddPrecursor` leaves it
  out with the other grants.
- `AddPrecursor` places these on the planet the player chooses. A removal
  takes the anomaly, and the planet out of every empire's
  `events.anomalies` unless the empire listed it before the add. It takes
  `surveyed_by`, the planet's place in `surveyed_deposit_holders` and the
  `prevent_anomaly` bit only when an add made since the file was opened
  set them, and puts `binary_flags` back to the value it had (`64` stays
  `64`). They stay while another added start on the planet needs them,
  and `surveyed_by` then names that start's empire if it still lists the
  planet. A survey the player sets after the add stays, a survey of the
  whole system among them. A start the file held keeps all three, since
  the planet may have had them before the intro.
- A Lost Makers origin that chose one of the four holds
  `lost_makers_<region flag>_selected`, and the game sets `<x>_started`
  at the start. The intro's trigger still lets that empire through
  (`OR = { NOT = { has_global_flag } owner = { has_country_flag } }`), so
  the editor gives it that precursor, leaves the global flag as the
  origin set it, and refuses the precursor to any other empire as
  reserved.
- Not yet checked in game: that the Baol and Zroni chains begin when
  their first site's stage completes, and the Jinxon and Adakkaria
  chains when their anomaly succeeds, for a start the editor wrote.

## Saved event targets

- `save_global_event_target_as = name` in a script becomes a top-level
  `saved_event_target=` block, one per name. The blocks follow the
  global `flags=` block and end at `ship_design=`, in the 3.4, 4.4 and 4.5
  samples alike:

  ```
  saved_event_target=
  {
  \ttype=galactic_object
  \tid=24
  \topener_id=4294967295
  \tname="shroud_tunnel_nexus"
  }
  ```

- `type` is `country`, `galactic_object` (a system), `planet`, `fleet`,
  `ambient_object`, `species`, `leader` or, in 4.4, `ship`. `id` is that
  entity's id. The 4.x samples give every block `opener_id=4294967295`, the
  null id.
- 3.4 writes the block with the brace on the key's line and no
  `opener_id`: `saved_event_target={`, then `type`, `id` and `name`.
- The core writes only the 4.x form, for a planet, a system, a country or
  a paragon. It adds a block after the last one the save holds, or after
  `flags=` when it holds none, and indents it like the section it follows.

## Static galaxy scenarios

- The game reads scenarios only from `map/setup_scenarios/*.txt`, and
  there is no `static = yes` flag. The top-level keyword decides the
  kind. `setup_scenario = { … }` is a dynamic galaxy shape (`tiny` to
  `huge`, `num_stars`, `radius` 200 to 450).
  `static_galaxy_scenario = { … }` is a fixed layout, and that is the
  kind this editor writes.
- A mod that ships a static scenario empties the vanilla dynamic ones
  with 0-byte files of the same name.
- The header holds these scalars: `name`, `priority`, `default`,
  `num_empires = { min max }`, `num_empire_default`, `fallen_empire_*`,
  `marauder_empire_*`, `nomad_empire_*`, `advanced_empire_default`,
  `num_nebulas`,
  `colonizable_planet_odds`, `primitive_odds`,
  `num_wormhole_pairs(_default)`, `num_gateways(_default)`,
  `num_hyperlanes_default`, `random_hyperlanes = no`, `core_radius`,
  `crisis_strength`, `extra_crisis_strength = { 10 25 }` and an
  optional `supports_shape`. `name` is the string the game lists the
  scenario under, while Galaxy Shape shows "-" for it.
- The game applies an optional `coordinate_transform = { x = { add sub
  mul div } y = { … } z = { … } }` before placing systems. The editor
  shows positions untransformed and warns.
- A position can use an `@name` variable, on an axis or as a range's
  `min` and `max`. The variable is defined above the block, inside it, or
  in `common/scripted_variables`. The game reads the file once from the
  top, so a variable defined below its use counts as undefined. A repeated
  name keeps its first value and the game logs "Variable name … is already
  taken". The file's own value beats one in `common/scripted_variables`.
  An undefined variable gives 0, with nothing in the log on an axis and
  "Malformed token" on a range's `min` or `max`. A name in quotes and
  inline maths on an axis, even `x = @[ 3 + 4 ]`, give 0 too. A variable
  defined as another one, `@b = @a`, or by inline maths,
  `@b = @[ 3 + 4 ]`, makes the game drop the whole scenario with "Invalid
  template name in settings.txt" (all checked on 4.6.2).
- The vanilla shapes in `map/galaxy/galaxy_shapes.txt` are
  `elliptical`, `ring`, `spiral_2`, `spiral_3`, `spiral_4`, `spiral_6`,
  `bar`, `starburst`, `cartwheel` and `spoked`. A scenario is listed
  only while a shape it names is selected, so Forge's export names all
  ten.
- `#` comments are legal anywhere, including before the block. Forge's
  export opens with a few. They say where the file came from, its
  counts, which DLC or mods its initializers need, and what the save had
  that the file does not (wormhole pairs). The scenario index ignores
  them.
- A system statement looks like this:

  ```
  system = { id = "2" name = "Coruscant" position = { x = 0 y = -56 }
  initializer = canon_coruscant_system_initializer spawn_weight = {
  base = 0 modifier = { add = 10000 has_country_flag = galactic_empire }
  } }
  ```

  A `spawn_weight` modifier takes `add` or `factor`, beside the
  triggers that gate it. The statement can also have `spawn_design`,
  `effect = { … }`, `z`, and range positions such as
  `x = { min max }`. Ids are quoted decimal strings.
  They are arbitrary and non-contiguous, unlike the save's contiguous
  `galactic_object` ids.
- The game loads a scenario when one system has no number. With no `id`,
  `id = ""` or `id = "alpha"` on one of seven systems, the new game had
  all seven, each with the same position, lanes and place in
  `galactic_object` as when that system was numbered. It logged no error
  (checked on 4.6.2). The save numbers systems by their order in the file.
  The system had no `add_hyperlane` in the file, and two such systems in
  one file are untested.
- A seat on one of the game's random empire starts
  (`random_empire_init_0N`) gets a homeworld built before the game knows
  the species. On a plain map most empires on one start at 30 to 50%
  habitability (checked on 4.5). Forge's plain export and Prepare give
  such a seat one of the game's ordinary systems instead:
  `basic_init_01`, `02`, `03`, `05` or `06`, at the game's own odds of
  20, 20, 10, 6 and 4, keyed by a hash of the system's id or drawn from
  Prepare's seed. `basic_init_04` is left out because its last body can
  be an ice asteroid. On an ordinary system the game builds a homeworld
  for the empire's own class. Paint a Galaxy maps keep the random
  empire starts ([paint-a-galaxy-integration.md](paint-a-galaxy-integration.md)).
- An ordinary system lacks what a random empire start sets, so a plain
  seat on one also gets this effect:

  ```
  effect = { set_star_flag = empire_home_system if = { limit = { NOT = {
  any_system_planet = { has_planet_flag = starting_deposit } } }
  generate_home_system_resources = yes every_system_planet = { limit = {
  is_capital = yes planet_size < 18 NOT = { is_planet_class = pc_habitat }
  owner = { NOT = { has_origin = origin_void_dwellers has_origin =
  origin_toxic_knights has_origin = origin_arc_welders } } }
  set_planet_size = 20 } } }
  ```

  The flag is what vanilla checks to keep turbulent nebulae and some
  specials off a home system. On 4.5 (round 7), the flag with an
  unguarded `generate_home_system_resources = yes` gave a `basic_init`
  seat vanilla's starting deposits and left the capital's own alone.
  Where an origin's own start system replaced the seat's initializer,
  that start had already generated them, and a second run left fewer
  deposits. The `if` guards against that, checked on 4.5: an origin
  with its own start system keeps that system's deposits, and the effect
  does not run a second time.
- On a `basic_init` seat the game makes the system's last body the
  homeworld and keeps its size, which ranged from 9 to 30 over rounds 6
  to 8 (4.5). A random empire start makes it 18 to 21
  (`@homeworld_min_size` and `@homeworld_max_size` in
  `empire_initializers.txt`), and each point of size is one district
  (`NUM_DISTRICTS_FROM_PLANET_SIZE = 1`). The `every_system_planet` line
  raises a capital under 18 to 20. It never shrinks one, and it skips
  habitats and the origins that set a small capital on purpose: Void
  Dwellers (6, a habitat), Toxic Knights (6) and Arc Welders (15). The
  origins that set their own size otherwise run their own start system,
  which the guard skips: Life-Seeded 30, Remnants 22, Synthetic Fertility
  20, Wilderness 18. Checked on 4.5 (round 9): every small capital came
  out bigger, the ones above 21 were left alone, and a resized capital
  looks like a normal start. A `random_list` inside a scenario effect
  gave 20 on all 8 resized capitals, so a random pick there is not drawn
  per system, and the size is a fixed 20. The exclusions for Void
  Dwellers, Toxic Knights and Arc Welders are untested, since none was
  rolled.
- `position = { x y z }` parses, but the game ignores `z`. A scenario
  with `z` from -50 to 1000 on 780 systems started a game whose day-one
  save has `visual_height=3.65056` on every system (4.5.1). Height can
  only be edited in a save.
- Positions are absolute. They are integers in practice, and decimals
  are legal. There is no per-system `radius`, and the orientation
  matches the save's `coordinate`.
- `add_hyperlane = { from = "0" to = "9" }` is undirected. Files list
  both directions, and exact duplicates, as the save does.
  `prevent_hyperlane` blocks a lane the generator would otherwise add.
- `nebula = { name = "NAME_N_Heart_Galaxy" position = { … } radius = 60 }`
  has no member list. Membership goes by radius, and where radii overlap
  the nearest centre wins. A new nebula statement goes on the line
  before the closing brace.
- A system's `name` is a literal display string or a loc key. A
  nebula's `name` is always a `NAME_N_*` loc key. `initializer` names a
  block under `common/solar_system_initializers/**` in the install or
  an enabled mod ([game-data-notes.md](game-data-notes.md)).
- `#` comments appear anywhere, and a comment line can contain tabs,
  braces and quotes. The files use LF and tabs and are ASCII with no
  BOM. Trailing spaces occur.
- A system's `effect = { … }` runs when the game makes the galaxy. Of
  two or more, the game logs "Duplicate effect" and runs only the last,
  so the editor reads and writes the last one. These come from spikes on
  4.5.4.
- The editor places ruins, ambient objects and modifiers with four
  statements, each written at the end of the last block (the system
  gains one when it has none):

  ```
  spawn_megastructure = { type = "gateway_ruined" orbit_distance = 100 orbit_angle = 0 random_pos = no }
  spawn_megastructure = { type = "gateway_ruined" planet = star }
  create_ambient_object = { type = "derelict_ship_object" location = this }
  last_created_ambient_object = { set_location = { target = prev distance = 120 angle = 90 } }
  add_modifier = { modifier = "pulsar_radiation" days = -1 }
  ```

  The first is a ruin at a point of its own, the second one on the
  system's main star, the next two an ambient object and its point, and
  the last a modifier for ever. A `spawn_megastructure` with no
  `planet` and `random_pos` other than `no` lands where the game picks,
  and `coords_from` ignores an orbit. A `create_ambient_object` with no
  `set_location` after it lands where the game picks. The editor edits
  a statement in place only when it reads back in one of these shapes,
  quotes and number spelling aside. Anything else, such as a spawn with
  an `owner`, stays as written (4.5.4).
- A written angle is the editor's angle plus 180 degrees, where the
  editor measures `atan2(y, x)` in the save frame. A ruin placed 100 out
  at editor angle 180 is written `angle = 0`, and is saved at
  (-100.45, 0). Distances come out 0.45% long on the axes (120 is saved
  as 120.54), which is the game's own (4.5.4).
- A ruin at a point is measured from the system's centre. An ambient
  object is measured from the system's main star, which stands off the
  centre in a binary (4.5.4).
- Two ruins spawned on the same star are both drawn on it, stacked one
  over the other, so the editor allows one per star (4.5.4).

## Relations

Id-keyed tables cross-reference each other, often in both directions.

- `planet.deposits={ ids }` ↔ `deposit.<id>.deposit_holder={ type=0 id=<planet> }`.
- `planet.colony=<id>` ↔ `colony.<id>.carrier.reference`. 4.x moved pops, districts,
  buildings and jobs from planets into `colony`.
- `colony.pop_groups` ↔ `pop_groups.<id>.planet`, and
  `pop_groups.<id>.planet` holds the colony id, not the planet's.
- `colony.districts` points into `districts`, and
  `colony.buildings_cache` into `buildings`.
- A planet's pop count is `colony.<id>.num_sapient_pops`, the sum of
  its `pop_groups` sizes. `colony.<id>.species_information` has an
  entry per species with its `num_pops`, which stays as it was on a
  colony that lost its pops, and the species' name is
  `species_db.<id>.name`.
- `colony.<id>.final_designation` is the designation the colony has.
  `designation` is written too only when the player chose one by hand.
- `galactic_object.planet=<id>` ↔ `planets.planet.<id>.coordinate.origin`.
- The star type is in two places, `galactic_object.star_class="sc_g"`
  and the star's planet row `planet_class="pc_g_star"`. Binary and
  trinary classes have several star planets. The install's star class
  lists its star bodies in order, one `planet = { key = pc_… }` each.
  Nothing else in the save caches the class.

  A save loads in 4.5.0 with every single-star system rewritten to
  `sc_black_hole` and `pc_black_hole`. These load too:
  - a pulsar or neutron star in place of a G star
  - a pulsar at the player's capital
  - a black hole under a ruined Dyson sphere or ring world
  - one binary class swapped for another

  A single-star class left with two star bodies also loads, and the
  system shows both stars as their bodies say. I haven't tried working
  megastructures or starbase modules that need a certain star.
- `planets.planet.<id>.planet_size=25` is a bare integer on every
  planet row, star bodies included. In the 4.4 sample, system 1's G
  star is 25 and two of its barren worlds are 28 and 19. I haven't
  tried a size outside the range the planet class generates with.
- A country's flag is `country.<id>.flag={ icon={ category file }
  background={ category file } colors={ ... } }`. `colors` lists bare
  entries. 4.4 writes the four flag colours. 4.5 writes two more, the
  map border colour and then the map fill colour.
- `flag.use_map_color=yes` sits beside the list only when the empire
  was created with Independent Map Color on. Only then does the game
  paint its territory in the fifth and sixth entries. Otherwise the
  border and fill are the first two flag colours, and 4.5 copies them
  into the fifth and sixth anyway.
- A flag edit writes the primary colour to the first entry and the
  secondary to the second. The third and fourth are left alone. With
  map colours off, a fifth entry that matched the old primary takes the
  new one, and a sixth that matched the old secondary does too. A
  `"null"` there stays. With map colours on, the fifth and sixth are
  left alone.
- `meta` holds a copy of the player's flag as a top-level `flag={...}`
  of the same shape. The load screen draws it. In the 4.5 sample it
  matches the player country's flag. Editing the player's flag rewrites
  both.
- The top-level `used_color` and `used_symbols` lists steer the random
  flags the game gives new empires. A flag edit leaves them as they
  are.
- Primitives and fallen empires write `"null"` for every entry past the
  ones they use, as in
  `{ "red_orange" "black" "null" "null" "null" "null" }`.
- A fleet whose `ships` names only ships that are gone crashes the game
  within a day of play (4.6.2). A gone ship's id beside a live one does no
  harm and stays in the list. A fleet with no `ships` whose ship still
  names it is deleted within three months.
- **Fleets have no owner field.** Ownership is in
  `country.<id>.fleets_manager.owned_fleets={ { fleet=N } ... }`.
- Leviathans are countries whose `type` is `guardian_dragon`,
  `guardian_fortress`, `tiyanki`, `voidworms`, `crystal`, `amoeba`,
  `cloud` or the like. They are located through
  `galactic_object.fleet_presence`.
- To find a system's owner, follow `galactic_object.starbases` to
  `starbase_mgr.starbases.<id>.station`, then to `ships.<id>.fleet`,
  then to the owning country. Sectors are not territory.
- A polymorphic reference is `{ type=N id=M }`, and what a code names
  depends on the field. `deposit.<id>.deposit_holder` writes `type=0`
  for a planet. `archaeological_sites.sites.<id>.location` and
  `ambient_object.<id>.properties.attach` write `type=2` for a planet.
  `attach` and `entity_face_object` write `type=10` with the null id on
  an object attached to nothing, which is nearly all of them. 4.5 writes
  `attach={ type=3 id=<n> }` on ten objects. I have not worked out what
  type 3 names. The numbers are places in the game's own lists, so the
  editor writes the one the save's rows hold for a deposit on a planet, and
  for a bypass whose `owner` is a megastructure or a natural wormhole. With
  no such row it writes 0, 6 and 7, as every sample does. A row counts only
  when what it names names it back. A planet doesn't name its dig site, and
  a site can stand on a ship or a megastructure, so the editor always
  writes 2 for a site.
- What one country holds of another is a `relation` block in its
  `relations_manager`, one each way: `country` is the other, and
  `communications=yes` is there once the two have met. 4.5 and 4.6.2 write
  pacts on both sides, as `defensive_pact`, `non_aggression_pledge`,
  `commercial_pact`, `research_agreement`, `migration_access`, `embassy`, and
  `alliance` between members of a federation. Some are written `yes` and
  some `1`. `guarantee` and `is_rival` stand only with the country that gave
  or declared it.
- `relation.truce=<id>` names a row of `truce`, and stays after the truce is
  over and its row gone. The two are at truce only while the row is there.
- An overlord is the `owner` of an `agreements.agreements.<id>` and its
  subject the `target`.
- Many fields are caches the game recomputes: `produces`, `profits`,
  `stability`, `buildings_cache`, `military_power` and `economy_power`.

## Ids of what is gone

`crates/sgf-core/src/validate/links/` lists the places that name a row of
another table by its id. Each one says what an edit that deletes the row
does with the id there. `sgf links <save>` prints the places a save uses.

- The game leaves many such ids itself. A 4.6.2 save of the year 2300 that
  nobody edited names gone rows at 39 of these places: 2678 countries in
  `intel_manager.intel`, 1215 ships as weapon targets, 987 countries in
  `ai.attitude`, 25 planets in the `location` of a construction queue.
- I compared saves the editor had made with an untouched one, both loaded
  in 4.6.2 and played for a month, and one of them for a year.
  - Gone on load: `hyperlane_systems`, `usable_bypasses`,
    `sensor_range_fleets`, `ai.strategy`, a deposit's `deposit_holder`, a
    faction's `members` and a pop group's `planet`.
  - Gone within a month: `visited_objects`, `holding_planets`,
    `pops_ethics_on_colonies`, a faction's `last_month_colony_pops`, an
    ideology's `emitters`, a removed colony's construction items, and a
    fleet's path, target, last jump and orbit of a starbase.
  - Kept, without harm: `surveyed_deposit_holders`, `seen_bypasses`,
    `terra_incognita.systems`, `starting_system`, an ambient object's
    `origin` and `attach`, a system's `init_parent`, a leader's
    `background_planet` and `location`, a species' `home_planet` and a
    storm's `storm_influence_groups`.
- Some ids do harm when a delete leaves them, so an edit clears them:
  - a fleet's `current_order` that leads to a deleted system. The game
    drops the order within a day and sends the fleet home. It takes out one
    that has no home, with its country: the Champions Forge Arena went that
    way, and lives when its order is gone.
  - the step a patrol is in, `actions.repeat.current`, when the fleet is in
    orbit of the deleted planet. With it the fleet stands still for good.
    A fleet still on its way to the planet moves on within a month.
  - the `carrier` and `coordinate` of a special project in progress or
    completed. The project stays at the dead planet for ever. The game's
    own delete moves both to the empire's capital planet, and takes the
    project out when the capital is aboard an arkship. An empire that loses
    its last colony has no capital to move it to, so an edit leaves the
    project. It loses its `status` within a day and was still there after
    six months. The game's own delete ends such an empire within a day.
  - a deleted fleet in another fleet's `incoming_merges`. It stays there
    without harm, but the game's own delete takes it out.
  - the dead `local_capital` of a sector. The game keeps the sector only
    when the empire's new capital is in it, and makes that its
    `local_capital`. It drops any other within a day, whatever colonies are
    left there: the row turns to `none`, the country's `sectors.owned` loses
    the id, and the systems' `sector` holds the null id. Within the month it
    makes a new `normal_sector` of the systems with colonies left, under the
    most populous one. An empire whose capital moves out of its
    `core_sector` still had none a year later.
  - The editor keeps a `normal_sector` under its most populous colony. That
    is the editor's choice, because the sector keeps its name and settings,
    and the game played a year with one. A sector with no colony left goes,
    and so does a `core_sector` the empire's new capital is not in. With
    such a core sector left under another colony, the game kept it for a
    month beside the capital's own sector.
- The rest an edit leaves to the game. I played saves with 20 to 30
  deletes each for a day and a month, and one for six months, in 4.6.2.
  - Gone on load: a country's `location`, the `source` of a ship's `auras`
    and the `home_base` of a fleet template.
  - Gone within a day: the starbase a construction item or an order names,
    the planet an order or `auto_move_target` names, the fleet, the system
    or the colony an order is aimed at, and `ai.last_diplo_actions`. The
    fleet stays and gets a new order, or goes on to the next in its queue.
  - Gone within a day, in a fight: the deleted fleet in `in_combat_with`
    and the deleted ship in a `targeting_module`. The other fleet fights on
    against what is left. With nobody left it stops fighting.
  - Gone within a day, with the row: a project whose `species` names a
    removed colony, even one in progress.
  - Gone within a day, with the row: a contract whose `location` is a deleted
    system. It ends as it does after the game's own delete, and the operator's
    event chain with it. A contract type that looks into the system, such as
    `contract_clear_blockers`, logs `Wrong scope for trigger` once on load.
  - Gone within a month: a special project nobody has begun.
  - Kept, without harm: `rim_galactic_objects`, `restricted_systems`, a
    cluster's `position`, a debris field's `coordinate`, a fleet's
    `mia_from` and the `coordinate` of its combat until it is back, the
    `battles` of a war, a situation's `target`, a planet's `delayed_event`,
    the planet and the fleet a queued order names, a country's `astral_rifts`,
    `detection_intel` and `decloaked_nonallied_fleets`, the `capital` of a
    country that doesn't own the colony, and the `scope` of a mission, a
    special project, a fleet's action, an astral rift's events or a first
    contact. `last_created_army`, `last_created_fleet`,
    `last_created_leader`, `last_created_ship` and `last_created_system`
    stay until the next one is made.
  - Kept, with a mark: the `orbital_line` of a deleted system. The game's own
    delete adds `killed=yes` to it. An edit leaves it as it is, and the game
    played on for a year without harm.
- The game never hands out a deleted id again. The next thing made in the
  slot of an `<id>=none` row gets the id plus 16777216, systems included.

## Content the game doesn't have

What 4.6.2 does on load with a key from a mod that is no longer there. Each
was tested in an added system, in a save of its own, played for a month:

- A deposit type or a modifier: the game drops it, with a planet feature
  the same way, and logs it (`Repaired savegame, cleared 1 invalid
  deposits!`, `Invalid timed modifier found`).
- A planet class: the body stays in its place with no class and no model,
  so it can't be seen. The game's own save writes it back without a class.
  A star's body goes the same way, and its light with it.
- A star class: the system becomes `sc_t`. Its star keeps its own model,
  but the galaxy map shows a brown dwarf.
- An asteroid belt type: the belt shows as a rocky one, and is saved with
  `type=""`.

## 4.5 (Cygnus)

These are the shape changes seen in the 4.5 sample save
(`testdata/4.5-day-one.sav`), besides the flag colours above. The save
loads, validates and round-trips byte-identically with no change to the
reader.

- `galactic_object.<id>.arm=<0..2>` names the system's spiral arm. 590
  of the sample's 601 systems have it. It comes after `hyperlane` and
  `bypasses` and before `flags`. The 11 without it are the
  script-spawned systems 590 to 600. A swap trades two systems' `arm`
  values, because the arm belongs to the place.
- The `galaxy.design` block is gone.
- `fleet.<id>.station` and `mobile` move from `settings` to a new
  `properties` block. `is_boss`, `garrison` and `spawn_debris` stay in
  `settings`. 3.4 has `station` on the fleet itself.
- `pop_groups` is restructured.

## 4.6 (Willpower)

These are the shape changes in the 4.6 sample save
(`testdata/4.6-day-one.sav`).

- A district lists `zone_slots` in place of `zones`, and the slots are a
  new top-level table. See the colony notes under [Galaxy](#galaxy).
- 39 of the sample's 101 districts hold only `type`, `level` and `killed`,
  and no colony lists them.
- Most coordinates end with `randomized=no`. In 4.4 and 4.5 the key is only
  on those that say `yes`.
- A planet lists its structures in `megastructures={ }` in place of
  `megastructure=<id>`.
- A starbase has `design_required_components=<n>`.
- A leader has `background_stratum`.
- `ideologies={ ideologies={ } }` is a new top-level table, empty on day
  one. Its rows name their leaders in `advocates`. The `galaxy` block has
  `ideologies_enabled` and `ideology_reach_scaling`.

The game reads some keys wherever they stand in their entry. With
`megastructures`, `colonies` and `timed_modifier` moved to the end of every
system, and `moons` and `deposits` to the end of every planet, a late save
read the same, and the game wrote each key back in its usual place (4.6.2).
Keys that repeat, such as `planet`, were not tried.

Two systems 4 units apart load and play for a month. Their names overlap on
the map and both can be clicked (4.6.2).

## Save locations

- Windows: `%USERPROFILE%\Documents\Paradox Interactive\Stellaris\save games\<empire>_<id>\`
- macOS: `~/Documents/Paradox Interactive/Stellaris/save games`
- Linux: `~/.local/share/Paradox Interactive/Stellaris/save games`
- Steam Cloud mirrors saves and can overwrite a newer local file. Edit
  with Steam closed, or with cloud sync off for Stellaris.
- Cloud copies live under
  `<Steam>/userdata/<account>/281990/remote/save games/<campaign>/`,
  one tree per Steam account. 281990 is the game's app id. A file
  counts as a cloud save by its path prefix, before it is written.
- The install, definition files, localisation and mod registration are
  covered in [game-data-notes.md](game-data-notes.md).
