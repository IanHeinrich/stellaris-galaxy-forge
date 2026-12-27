# Game data and mod notes

Notes on the Stellaris install, its definition files, its localisation
and how the launcher registers mods. The save itself is covered in
[format-notes.md](format-notes.md).

## What the save references, and where it is defined

Each editable vocabulary is a set of top-level `key = { … }` blocks in
`common/<dir>/*.txt`, written in the same Clausewitz syntax as
`gamestate`.

| Save field | `common/` dir | Vanilla count | Attributes worth reading |
|---|---|---|---|
| `planet.planet_class="pc_…"` | `planet_classes/` (12 files) | 78 | `climate`, `initial`, and the star and gas-giant flags. These group the dropdown. |
| `galactic_object.star_class="sc_…"` | `star_classes/` (2 files) | 36 | `planet = { key = pc_g_star }` maps `sc_` to `pc_`, which a star-class change needs. Binary and trinary classes have several `planet=` blocks. |
| `deposit.type="d_…"` | `deposits/` (26 files) | 587 | `is_for_colonizable`, `station`, and `resources.category`, which points into `deposit_categories/`. Together they tell orbital, planetary and blocker deposits apart. |
| `planet.planet_modifier="pm_…"` | `planet_modifiers/` (1 file) | 71 | Spawn rules only. The display name comes from localisation. |
| `planet.timed_modifier.items[].modifier="…"` | `static_modifiers/` (37 files) | hundreds | Effects. Some `pm_` keys are defined here too. |
| `anomaly` on a planet | `anomalies/` | | The category and its `spawn_chance`. The page offers the categories that can be added to a body. |
| a site in `archaeological_sites` | `archaeological_site_types/` | | The stages. The page offers the types a site in a save can stand for. |
| a colony's `designation` | `colony_types/` | | The designation's name and icon. |
| `asteroid_belts` of a system | `asteroid_belts/` | | The belt kinds the system view draws. |
| `entity` of a planet (its model) | `gfx/models` and the scripts | | Not a `common/` dir. The entities come from the `.asset` files under `gfx/models`, and the models a planet may take from the initializers' `entity` and from every `set_planet_entity`. |

Vanilla `common/` is 27 MB, and the English localisation is 16 MB. Mods
extend every one of these vocabularies. A large content mod can add
hundreds of star classes and ship more localisation than vanilla does.

The files don't say which definition dir a save field maps to, so that
mapping is a hand-maintained table of about 30 rows. It only changes
when the save format does.

A planet class is look-only when a `set_planet_entity`'s `picture` (or
an effect's `PICTURE` parameter) names it, its `spawn_odds` are 0, and
nothing makes a planet one or lets a species live on one: no `class`,
`change_pc`, `planet_class`, `habitability_preference`, terraform link
`to`, other parameter in capitals or planet list. A value with a
`$parameter$` in it, such as `pc_$class$_star`, counts for every class
it could spell. A value that is all parameter apart from `pc_`, such as
Planetary Diversity's `change_pc = pc_$climate$`, could be any class, so
it counts for none. Planetary Diversity's classes are look-only: it keeps
a planet's vanilla class and only sets the picture. A class draws nothing
when the first of `<entity>_01_entity`, `<entity>_entity` and `<entity>`
that the `.asset` files define has no `pdxmesh`, `meshsettings`,
`attach`, `particle` or `state`, or only `clone`s an entity like that,
as Gigastructures' `giga_hidden` does.
Neither kind is offered as a class, and vanilla 4.5 has none of either.

A star class is a placeholder when its definition writes only a `class`
and `spawn_odds = 0`, as the 194 in Gigastructures'
`0000_giga_placeholder_star_classes.txt` do
(`sc_k_super = { class = sc_empty_space spawn_odds = 0 }`). They keep a
key valid for scripts that name it, and have no star body. A star class
with `spawn_odds = 0` lists alternatives when it has more `planet`
entries than any vanilla class: three in 4.5.0, four once the game
added Stewart's Resolve (`sc_quaternary_1`, never rolled), which 4.6.0
has.
Gigastructures' Dyson binary and trinary have seven. The count comes
from the install's own `common/star_classes` files, read even when a
mod's file of the same name replaces one, so mods' classes don't change
it and no vanilla class is read as alternatives. The
list of such a class is the stars a system of it may have, not one entry
per star. A system's stars fit such a class when each is one of them, and
a class that lists no star fits any. Vanilla has neither kind.

An initializer's `class` can name a list of star classes instead of one.
`common/star_classes` writes a list either as `rl_x = { stars = { sc_a sc_b } }`
or as `random_list = { name = "rl_x" stars = { sc_a sc_b } }`, and the game
reads both. Hypothetical Stars uses the second form for its three lists, and
Gigastructures for one. For a name written both ways the editor takes the
`random_list`; which one the game keeps is untested.
`common/planet_classes` writes its planet lists only the second way.

## Syntax the save never uses

`gamestate` has no comments, variables or operators. Definition files
add these:

- `#` line comments, anywhere. A comment can trail the key line, as in
  `sc_binary_1 = { # X-ray Binary …`.
- `@name = value` variables at the top of a file, and `@name`
  references to them. A reference can point into another file. For
  example, `planet_classes/00_planet_classes.txt` uses
  `@planet_standard_scale`, which is defined in
  `scripted_variables/00_scripted_variables.txt`. Listing the keys
  doesn't need the values.
- Comparison operators `>`, `<`, `>=`, `<=` inside `potential` and
  `modifier` blocks.
- Typed literals `hsv { 0.59 0.45 0.95 }` and `rgb { … }`.
- `inline_script = { … }` template expansion, in a few `deposits/`
  files. In vanilla it only appears inside bodies, not at top level, so
  listing the top-level keys isn't affected. Check this again on each
  version.

The save lexer already handles everything else: duplicate keys,
whitespace-separated statements, quoted and bare values, and nested
blocks.

Quoted text escapes as it does in a save: `\"` is a quote and `\\` a
backslash. `events/origin_events_forceofwill.txt` passes a block as text
holding `variable_string = \"[this.GetAdj]\"`, and mods nest scripts
deeper with `\\\"`. A backslash before anything else is part of the text.
Read this way, every script in the install and in the Workshop mods
tried that balanced its braces before still does.

## Localisation

Localisation lives in `localisation/<lang>/*_l_<lang>.yml`. English has
134 files and 109,625 keys. Despite the extension, the files are **not
YAML**.

- They are UTF-8 with a BOM (`EF BB BF`).
- Each line reads ` key:0 "text"`. The `:0` version number is optional.
- Strings can contain unescaped quotes, for example
  `"… the "§HGhost Signal§!," as it has been dubbed …"`. A YAML library
  fails on these. Parse line by line instead, with a regex anchored on
  the first `"` and the last `"`.
- `$other_key$` is a reference, and it has to be resolved recursively.
  Star-class names use it to point at their star planet:
  `sc_g:1 "$pc_g_star$"`.
- `£energy£` is icon markup, as in `d_energy_1:0 "£energy£ +1"`.
  `§H…§!` is colour markup. Strip both before display.
- Files in `localisation/replace/` win over every other file, whatever
  the load order.
- A name can vary by grammar, as `localisation/99_README_GRAMMAR.txt`
  explains. `Солнце|||gen:Солнца` has a variant for the genitive, which a
  longer name asks for with `$1&gen$`. `Тина&!fem` carries a tag that the
  name around it picks its own variant by. Every language has some, and
  Russian has thousands. `loc/grammar.rs` picks the variants, and text
  shown on its own takes the first.
- Mods use the same layout. They have a subfolder per language, and can
  have `random_names/` subfolders too.
- The game picks the files for a language by their first line, the
  `l_<lang>:` header after an optional BOM. It ignores the
  `_l_<lang>.yml` part of the name. A mod can ship
  `localisation/english/l_english_pf_misc.yml` and the game loads it.
  Opening every file to read its header is slow. So when a file's name
  follows the convention, the editor matches it by name, and it opens
  only the other files to check their header.
- The user folder holds the game's language twice: `language="l_english"`
  at the top of `settings.txt`, and `value="l_english"` in the
  `"language"` block of `"System"` in `pdx_settings.txt`. The language is
  picked in the Paradox launcher, which writes only `pdx_settings.txt`, at
  once. Both its Language setting for the game and its own language menu
  at the top of the window do so. The game starts in the language
  `pdx_settings.txt` names and writes both files when it closes, so
  `settings.txt` is out of date in between. The editor reads
  `pdx_settings.txt` first and `settings.txt` after it. (Checked on 4.6.2
  with launcher 2026.15.)
- The launcher writes `"language"={` on one line, where the game puts the
  brace on the next.

## Map art

- Star art sits on opaque black. `gfx/map/star_classes/a_star.dds`, for
  example, has an opaque black edge and an opaque white centre. The game
  draws star sprites additively instead of alpha blending them. The
  editor's map uses an additive blend too when game data is loaded.
  Without game data it draws a procedural glow.
- Mods can ship fully transparent overrides. An interface mod may
  replace `gfx/interface/system/map_gui_frame.dds` with a texture whose
  alpha is 0 everywhere. That texture is the `GFX_type_frame` sprite in
  `interface/icons.gfx`, and it draws the map icon frame
  (`quadTextureSprite = "GFX_type_frame"` throughout
  `interface/mapicons.gui`). With a mod like that enabled, the frame has
  to be drawn some other way.
- Resource sprite names don't follow one pattern. These come from
  `interface/resources.gfx` and `interface/texticons.gfx`:
  `GFX_resource_energy`, `GFX_resource_physics` for `physics_research`,
  `GFX_text_trade_value` for the resource id `trade`, `GFX_text_zro`
  and `GFX_resource_sr_dark_matter_large`. Deposits produce `trade`,
  not `trade_value`, so `trade` is the id to look up.
- `nanites` has a texture (`gfx/interface/icons/resources/nanites.dds`)
  but no sprite of its own. So a sprite lookup for a resource tries
  these names in order:
  1. `GFX_resource_<id>`
  2. `GFX_text_<id>`
  3. the same with the `sr_` prefix and the `_research`/`_value` suffix
     stripped
  4. the `_large` variants
- Map icons are defined in `interface/mapicons.gfx` and used from
  `star_mapicon` in `interface/mapicons.gui`. Their sheet frames are
  numbered from 1.
- `GFX_colonizability` and `_shadow` are 14-frame sheets, coloured by
  the player species' habitability. The editor has no species, so it
  uses frame 7, the neutral blue-grey one.
- `GFX_fleet_presence_icons` is a 16-frame sheet. Frames 10, 11 and 12
  are the yellow, blue and red fleet chevrons.
- `GFX_map_icon_bg` and `_bg_capital` are the owner name-plate
  textures. They fade out over 15 px at each end, and those ends are not
  stretched. `GFX_map_icon_flag_capital_decoration` has 2 frames.
- Bypass icons are frames of `GFX_ship_class_small`. Each bypass picks
  its frame with `icon_frame` in `common/bypass/00_bypasses.txt`.

  | Bypass | Frame |
  |---|---|
  | gateway, quantum catapult, shroud tunnel | 25 |
  | wormhole | 12 |
  | starlit wormhole | 59 |
  | L-Gate, relay bypass | 30 |

- The game draws white segments around an owner-built starbase's icon.
  A bypass gets a dashed green frame, and an L-Gate also sits on a dark
  red disc. Anything that merely exists in the system gets a solid blue
  frame: megastructures, archaeology sites, pre-FTL worlds, and enclave
  and marauder stations.
- Gateways and L-Gates appear in the save twice. Each has a `bypasses`
  entry (`type="gateway"` or `type="lgate"`) and a `megastructures`
  entry (`type="gateway_ruined"` or `type="lgate_base"`).
- A lane between two Hyper Relays is drawn twice as thick.
  `common/defines/00_defines.txt` has `HYPERLANE_THICKNESS_DEFAULT = 1.0`
  and `HYPERLANE_THICKNESS_RELAY = 2.0`. A wayline's band lies over it
  and the lane under the band stays thick. The editor draws it 3.5 px
  against its 1 px lanes, since twice a hairline barely shows.
  `hyper_relay` and
  `hyper_relay_restored` in `common/megastructures/14_hyper_relay.txt`
  set `bypass_type = relay_bypass`, and `hyper_relay_ruined` sets none.
- A planet class's surface map takes three steps to find. The class
  names a model family, `entity = "continental_planet"`, and the models
  are the `entity = { … }` blocks named `continental_planet_01_entity`,
  `_02_entity` and so on in `gfx/models/planets/**/*.asset`. The editor
  draws `_01_` for the whole family, then tries `<entity>_entity` and
  the bare name. Each block has several `meshsettings`, and the surface
  is the one named `planet_geosphereShape`. The others are the poles,
  the clouds and the clouds' shadow. Its `texture_diffuse` is a bare
  file name. The file sits beside the `.asset` file, or in
  `gfx/models/planets/` when it isn't there. An entity with no mesh of
  its own can `attach = { "planetloc" = "<entity>" }` other entities,
  as More Arcologies' city worlds do. The editor takes the surface of
  the first attached entity that has one, trying `planetloc` first.
  Planetary Diversity's tidally locked worlds attach theirs at `tiltLoc`. Some entities name no
  surface map, and those planets keep a plain tinted disc. The vanilla
  maps are 2048x1024 DXT1 with 12 mip levels, and the disc is baked
  from level 3, 256x128. A class's `atmosphere_color` is written as
  `hsv { h s v }` with each value from 0 to 1.
- A gas giant's ring is `gfx/models/planets/ring_tiling_diffuse.dds`, a
  32x1024 radial strip wrapped round a flat ring mesh. Row 0 (v = 0) is
  the outer edge and the last row the inner one. The ring spans 1.39 to
  2.12 planet radii.
- A star's sphere has no surface map of its own. The lettered stars,
  the neutron star and the pulsar all use `base_star.mesh`,
  `neutron_star.mesh` or `pulsar.mesh`, whose material is the
  `PdxMeshStar` shader with `nospec.dds` in every slot. That shader
  (`PixelPdxMeshStar` in `gfx/FX/pdxmesh.shader`) draws veins of lava
  over stone from three maps and three colours, then turns towards the
  planet class's `atmosphere_color` at the limb and brightens the limb.
- The maps and colours live in `gfx/worldgfx/*.txt`, one `gfx_settings`
  block per lighting class. Its `world` is the star class's `class`
  (`world = k_star` in `star_k_class.txt`). It names
  `tex_lava_noise`, `tex_lava_diffuse` and `tex_stone_diffuse`, and
  gives `lava_bright_color`, `lava_hot_stone_color` and
  `lava_cold_stone_color`, each with an `_intensity` that multiplies
  it. The colours are `hsv { … }`, and the intensities run up to 10.
  The noise map (`gfx/worldgfx/lava_noise.dds`) is a DXT1 cube map,
  six 1024x1024 faces with no mips. The brown dwarf's world uses its
  own maps, and the black hole's and `system_view.txt` give no lava colours.
  `default.txt` is `world = default`, the settings a class without its
  own falls back on.
- A body in a binary or trinary is lit by the `class` inside its own
  `planet = { key = … class = … }` block. `sc_binary_1`, class
  `a_star`, has a pulsar lit as `pulsar`.
- A star class whose planet class says `star_gfx = no` is not drawn
  with the star shader. In vanilla that is `pc_t_star` (the brown
  dwarf), `pc_rift_star` and `pc_protostar`. `pc_rift_star` also says
  `astral_rift_gfx = yes` and has a drawing of its own.
- The brown dwarf is drawn as a planet is. Its entity,
  `t_star_class_star_entity`, is in
  `gfx/models/planets/distant_stars_planets/_distant_stars_star_entities.asset`
  beside the M giant's. It uses `planet_clouded_mesh` with a
  `planet_geosphereShape` override of `brown_dwarf_01_diffuse.dds` and
  the `PdxMeshPlanetEmissive` shader. The neutron star's and pulsar's
  entities and their polar outbursts are only in `_star_entities.asset`.
- The rest of a star's look in the system view comes from particles
  (`gfx/particles/stars_and_planets/<class>_class_star.asset`, named
  from the entity's `particle`) and, for the neutron star and pulsar,
  the attached outburst meshes, additive and UV-animated over
  `neutron_core_outburst.dds` and `pulsar_core_outburst.dds`. The editor
  bakes the sphere from the shader and draws the glow, beams, jets and
  wisps itself.

## Megastructure and starbase models

- Each type in `common/megastructures` names `entity` and
  `construction_entity` without a culture prefix. The model is
  `<culture>_<entity>`, for example `mammalian_01_thinktank_phase_03_entity`
  for `think_tank_3`. `common/graphical_culture` gives each culture a
  `fallback`, and the chains end at `mammalian_01`. `orbital_ring` has
  `entity = ""` and draws no model of its own.
- `entity_offset = { x y }` moves the model from the row's coordinate,
  in save units. The Science Nexus has (0, −20), written through the
  file's `@entity_x` and `@entity_y`. Screenshots of a 4.5.1 game show it
  20 units above its planet. Other offsets: Sentry Array (−15, −5) at
  stage 0 then (−15, −15); Art Installation, Strategic Coordination
  Center, Interstellar Assembly and Mega Shipyard (−27, −27); Matter
  Decompressor (−20, −20); habitats under construction (−7, −7).
- `scales_with_planet = yes` is set on `orbital_ring`, its ruined and
  restored types and every `orbital_arc_furnace_*` stage. In game these
  grow with their planet. By how much hasn't been measured. A structure
  on a star stays the same size whatever the star's size.
- `construction_scale` sizes the construction model and defaults to 1.
  The Arc Furnace uses 1.02 so the two models don't overlap.
- `build_type` is `inside_gravity_well`, `outside_gravity_well` or
  `around_planet`, the default. The older `build_outside_gravity_well =
  yes` means `outside_gravity_well`: `hyper_relay` still uses it, and
  `gateway_0` uses `build_type`.
- `bypass_type` names the `common/bypass` type a row stands for, and
  `upgrade_from = { … }` lists the types a stage is built over.
  `place_entity_on_planet_plane`, `scale_offset`, `rotate_to_center` and
  `plane_offset` are undocumented. The README in the folder documents
  only `construction_scale`, `scales_with_planet` and `build_type`.
- A starbase level's model takes four steps to find. The level names a
  `ship_size`. The ship size lists its `section_slots`, and the first
  (`"core"` on a starbase) holds the station. Every block in
  `common/section_templates` is a `ship_section_template`, named by its
  own `key`. The one that lists the size in `ship_size` and that slot in
  `fits_on_slot` names the station's `entity`, again without a culture
  prefix: `starbase_outpost_section_entity` to
  `starbase_citadel_section_entity`. Module sections fit the same sizes
  in slots `"1"` to `"6"`. The editor takes the template latest in load
  order when several fit, as a mod's override would win. Which one the
  game takes hasn't been checked in game.
- Which faces of a mesh the game draws and how it blends them is set by
  its shader's `Effect` in `gfx/FX/pdxmesh.shader`. A mod that ships its
  own `pdxmesh.shader` replaces the game's. Back faces are culled unless
  the effect names `RasterizerStateNoCulling`, as `PdxMeshPlanetRings`
  and `PdxMeshExtraDimensionalShip` do, and Gigastructures'
  `OmniMeshED`, `OmniMeshEDSphere` and
  `PdxMeshAlphaBlendPlanetNoEmissiveMult`. The line in
  `PdxMeshTerraConstruction` is commented out, so it culls. No `.asset`
  or `.gfx` key makes a mesh double-sided.
- A mesh's triangles are wound counter-clockwise about its vertex
  normals, so that is the front face. Of 1215 megastructure and starbase
  meshes in 4.5 and Gigastructures 3.40, 13 have more than one triangle
  in twenty wound the other way. The editor reverses the test for a part
  placed with a negative scale. I haven't checked whether the game does.
- `AlphaBlend_00`, `AlphaBlendNoDepth`, `PdxMeshTerraAlphaBlend`,
  `PdxMeshShipDiffuseEmissiveAlpha`, `PdxMeshPlanetRings` and the clouds
  shaders blend at the diffuse map's alpha. So does Gigastructures'
  `PdxMeshAlphaBlendPlanetNoEmissiveMult`, whose blend state also tests
  alpha. `PdxMeshAlphaBlend` does not blend, whatever its name says: it
  defines `ALPHA_TEST`, draws only where the diffuse alpha is 1 and is
  opaque there. Gigastructures' `OmniMeshMegaAlpha` adds its colour onto
  what is behind it.
- `PdxMeshExtraDimensionalShip` blends too, and Gigastructures'
  `OmniMeshED` and `OmniMeshEDSphere` add. Their pixel shaders build the
  colour in ways the editor doesn't draw yet, so it draws them opaque
  with both faces, as before. `PixelPdxMeshExtraDimensionalShip` reads no
  specular map. It adds the diffuse map twice, unlit, on the faces towards
  the camera, and only a faint rim on the others. `PixelOmniMeshED`
  builds its colour from a rim light and the specular red, both in the
  owner's colour.
- The ship pixel shader tints what the specular map's red marks in the
  owner's colour, and the see-through shaders that run it do too:
  `AlphaBlend_00`, `AlphaBlendNoDepth` and
  `PdxMeshShipDiffuseEmissiveAlpha`. `PixelPdxMeshStandard` does that
  only with `ADD_COLOR`, which none of the see-through shaders that run it
  define. The glass of Gigastructures' Yggdrasil Orchid is
  `AlphaBlendNoDepth` over a neutral grey diffuse whose specular red is
  255, so it shows in its owner's colour at 92% alpha. Its `.asset` and
  `.gfx` set no tint.
- Gigastructures' Macroengineering Testing Station (stages 3 and 4)
  attaches the game's shattered planet mesh as a hologram. The mesh's
  inner sphere is an opaque orange `PdxMeshAlphaBlend` with its faces
  outwards. The idle animation `hologram_explode.anim` keeps that sphere
  at scale 0 and the whole hologram at 0.06. The editor draws the bind
  pose, so the sphere shows as an orange ball over the station.
- Waystations draw the starport, starhold and starfortress sections.
  Marauder, caravaneer, swarm, AI and voidworm nest levels draw
  `empty_section_entity`. In 4.5 no template fits `starbase_fe_outpost`,
  `starbase_hatchery` or `military_arkship_champions_forge`.

## Megastructures defined through inline scripts

- Gigastructural Engineering defines most of its star-class types as
  `inline_script = { script = … class = a entity = … }`, and those
  scripts call further scripts (`dyson_sphere_1` calls
  `dyson_sphere_template`). The registry reads each call in place, four
  scripts deep, with `$NAME$` and `$NAME|default$` put in and `[[NAME]`
  blocks settled. The initializer reader shares the code, one level deep.
- A parameter's quotes are taken off before it is put in. Vanilla relies
  on this: `PREREQUISITE = "tech_thrusters_2 tech_thrusters_bio_integration"`
  goes into `prerequisites = { $PREREQUISITE$ }` as two techs, and
  `TRIGGER = "… = no"` goes in as script. A script that needs one token
  writes the quotes itself (`name = "$KEY$_a"`).
- With Giga 3.40 (for 4.5), 878 types come from the mod. Read as written,
  410 of them name no model. Read through their scripts, 223 do. 151 of
  those have no localised name either: compatibility dummies such as
  `uf_hyperlane_a` and `wg_fm_gateway_01`.
- `potential = { always = no }` marks a type the game makes only from
  script, such as the Groik Nexus (`think_tank_4`).
- Giga's star-class rows come about two ways. Dyson Sphere and Matrioshka
  Brain stages are built over the base game's site (`dyson_sphere_0_a_star`
  has `upgrade_from = { dyson_sphere_0 }`). The Star Lifter site's
  `on_build_complete` spawns the star class's type and removes itself
  (`spawn_megastructure` beside `remove_megastructure = fromfrom`).
- A Dyson Sphere stage can also be built over a finished Dyson Swarm
  (`dyson_sphere_2` lists `dyson_swarm_3_basic` second in
  `upgrade_from`). Only the first `upgrade_from` is the chain a stage
  belongs to.
- A type that changes the class or size of its planet in its
  `on_build_complete`, under `fromfrom.planet` or through a scripted
  effect called there, is added with that change when the construction
  walk keeps it as a plain `change_pc` or `set_planet_size` on the
  structure's own planet, outside any condition: strip mines, the
  S.U.C.C., the Crystal Megabore, the Planetary Seeder Nexus and the
  Orchid Project. The add is one batch, class first, since the class op
  refuses a planet that has a megastructure. The walk only reads the
  first `upgrade_from` of each stage, so a stage the type can also be
  built over from another chain doesn't count. A change on a condition
  (the Lunar Speculorefractor, the Asteroid Artillery, the Maginot World),
  one with `inherit_entity` (the Macroatmospheric Stabilizer), a size
  that is not a number (the Stellar Ring Habitat), and one to a class no
  planet is given (the Planetary Computer) stay refused. A model change
  alone doesn't count, since the base game's Arc Furnace hides its planet
  that way. Planet flags and `set_planet_entity` in the same stage are
  not written.
- The editor doesn't add a type that builds more rows or planets
  whatever happens: Alderson disks, Giga's larger ring worlds, Birch and
  Square worlds. The base game's Cosmogenesis World spawns its planet
  too, and the editor adds it as a row as before.

## Megastructure layouts

`construction::layout` replays a type's build chain from the install to
find what finishing it leaves in its system. It runs each stage's
`on_build_start` and `on_build_complete`, through the scripted effects
they call, and judges each `if` against the flags set so far.

- It reads `spawn_megastructure` (`type`, `orbit_angle`,
  `orbit_distance`, `name`, `owner`, `graphical_culture`,
  `coords_from`) and `spawn_planet` (`class`, `location`,
  `orbit_location`, `orbit_angle`, `orbit_angle_offset`,
  `orbit_distance`, `orbit_distance_offset`, `size`). In a planet's
  `init_effect` it reads `set_name`, `set_planet_entity`,
  `set_planet_flag`, `set_carrier_flag` and
  `trigger_megastructure_icon`.
- It also reads `remove_megastructure`, `set_star_flag`,
  `remove_star_flag`, planet flags set on the host through
  `fromfrom.planet` or a saved event target, and `flag@scope` flags,
  which write the id of what the scope names after the flag.
- `every_system_planet` with `limit = { is_star = no }` and
  `remove_planet = yes` clears the system. `set_asteroid_belt = {
  radius = 0 }` removes every belt.
- Without `orbit_location`, a planet's angle and distance offsets add
  to its location's, round the system's centre. That puts a ring
  world's segments 30° either side of their quadrant row. With
  `orbit_location = yes` the planet orbits its location and the offsets
  count from game angle 0, so a habitat stands at game angle 135 from
  its host whatever the host's own angle.
- `planet = star` on `spawn_megastructure` links nothing. Every quadrant
  row in the saves has `planet=4294967295`, so a quadrant's
  `fromfrom.planet` is nothing and its `has_megastructure` flag goes
  nowhere. Any other `planet` is listed as not laid out. The star's
  `has_megastructure`, which the saves show from the site on, is set by
  no script the walk reads.
- A number written as something the walk cannot read, such as a range,
  a script value, an undefined `@variable` or an unfilled parameter,
  skips its spawn and is listed. A missing one counts as 0.
- `has_star_flag` is judged only for a flag that a script the walk
  reaches sets or removes. Any other flag may already be in the save, so
  a branch behind it runs neither way and is listed.
- Each row a stage spawns is a section, and each section is taken to its
  own stage: left as spawned (a frame quadrant), built through every
  stage that upgrades it (finished), ruined, ruined then restored, or
  damaged.
- Nothing in construction spawns a ruin. The game places
  `ring_world_ruined` from initializers. The walk puts a `_ruined` type
  with no `upgrade_from` where a row of its working type stands, the
  working type's key starting with the ruin's minus `_ruined`. Restoring
  builds `ring_world_restored` over the ruin, which spawns the segments
  mirrored.
- Damaged runs `set_ruined_megastructure` on the row. For a ring world
  it spawns `pc_ringworld_tech_damaged`, `_seam_damaged` and
  `_habitable_damaged` at +30°, 0 and −30° with no name, model or flag,
  and removes the row.
- The habitable sections are named from the system flags
  `ring_section_1` to `_3`, so the order the sections finish names them
  A to D. The fourth takes the flags off again.
- Effects in the owner's scope are not part of a layout. Anything else
  the walk does not lay out is listed: an event, an effect on a scope it
  does not track, a spawn key it does not read, or a branch behind a
  condition it cannot judge. The cosmogenesis world comes out as its
  planet, with its colony (`set_owner`, `create_pop_group`) and
  `plane_offset` listed.

## Where mods are registered

These files all sit in the user data dir, beside `save games/`. By
default that is `Documents/Paradox Interactive/Stellaris/` on Windows
and macOS, and `~/.local/share/Paradox Interactive/Stellaris/` on Linux.

A player can move it. The game then reads it from `"gameDataPath"` in
`launcher-settings.json` in the game root. On Windows 4.5.2 the stock
value is `"%USER_DOCUMENTS%/Paradox Interactive/Stellaris"`.
`%USER_DOCUMENTS%` stands for the documents folder and
`$LINUX_DATA_HOME` for `~/.local/share`, and a value without a token is
a path as written.

The app looks for the folder in this order:

1. The folder the player chose in the app.
2. `gameDataPath`, when it names a folder that exists.
3. The default above.

Tokens match in any letter case, and an empty `gameDataPath` counts as
none. A `gameDataPath` with an unknown token, a relative path, or one
that names no folder is reported (`game_data_path_ignored`) and the
default is read instead.
The stock value is not reported when the default folder is missing,
because it names that folder. A load with mods reports a folder that is
missing, or holds neither `dlc_load.json` nor `mod/`, as `no_playset`.

| File | Contents | Trust |
|---|---|---|
| `dlc_load.json` | `enabled_mods: ["mod/ugc_….mod", …]` in load order, plus `disabled_dlcs`. It holds what the game last launched with. An empty list means vanilla. | This is what the game will load. |
| `mod/ugc_<steamId>.mod` | One descriptor per installed mod, with `name`, `path`, `supported_version`, `version` and `tags`. `dependencies` and `replace_path` are optional. | The first place to look for a mod's directory. |
| `mods_registry.json` | The launcher's registry, keyed by uuid, with `dirPath`, `displayName`, `gameRegistryId` (the `.mod` file), `steamId`, `requiredVersion` and `status`. | `dirPath` goes stale when mods move between Steam libraries. |
| `launcher-v2.sqlite` | `playsets(id, name, isActive)` and `playsets_mods(playsetId, modId, enabled, position)`. `mods` mirrors the registry. | Has every playset and its order, including the inactive ones. |

To find a mod's directory, try the `.mod` descriptor's `path` first,
then the registry's `dirPath`, then
`<steam library>/steamapps/workshop/content/281990/<steamId>`. Check
that the directory exists before using it. The app loads the mods
`dlc_load.json` enables.

Finding the install starts with Steam's `libraryfolders.vdf`, which
lists every library. The game is app `281990`, under
`steamapps/common/Stellaris`. `launcher-settings.json` in the game root
has `"rawVersion": "v4.5.0"`, which can be compared with the save's
`meta.version="Cygnus v4.5.0"`. Always offer a manual path as a
fallback, for GOG, the Paradox launcher and unusual layouts.

## The save records DLCs, not mods

`meta.required_dlcs` lists DLC names only. Neither `meta` nor
`gamestate` names a mod. The only way to tell which mods a save was made
with is to infer it. Collect every `pc_`, `sc_`, `d_`, `pm_` and
modifier key the save uses, take away the vanilla ones, and match what
is left against each installed mod's definitions. The mismatch warning
works this way. When the mod that defines a key the save uses is not in
the active playset, the warning names the key and the mod.

## Override semantics

The game loads vanilla first, then each enabled mod in `dlc_load.json`
order. Within a `common/` dir it processes files in filename order.

- A mod file with the same filename as an earlier one replaces that
  whole file.
- When the same key turns up in a file with a different name, the last
  one loaded wins in most `common/` dirs. A few dirs keep the first one
  or treat duplicates as errors. That matters for attributes. The set of
  keys is the same either way.
- Of the dirs the editor reads, `common/solar_system_initializers` and
  `common/scripted_variables` keep the first definition. The game logs
  each later one in `error.log`: "An initializer called … already
  exists" and "Variable name … is already taken", against the file that
  lost. The wiki's table of folders agrees. Mods name their override
  files to sort first for this reason: Planetary Diversity's
  `!vanilla_sol_initializers_ow.txt`, Gigastructures'
  `giga_overwrite_initializers.txt`, NSC's `!nsc_scripted_variables.txt`.
  Every other dir the editor reads keeps the last. The one table of
  first-wins dirs is `FIRST_WINS` in
  `crates/sgf-gamedata/src/install/script.rs`.
- `replace_path = "common/xyz"` in a descriptor discards every earlier
  file directly in that folder, and none in its subfolders. In 4.5.2 a
  mod with `replace_path="common/random_names"` lost vanilla's empire
  names, while vanilla's `common/random_names/base/00_random_names.txt`
  still gave the stars their names.
- For a localisation key, the last file loaded wins. Files in
  `replace/` win over all of them.
- The end of a `.gfx` or `.asset` file closes every block still open.
  Vanilla's `gfx/models/effects/nomads.gfx` has one more `{` than `}`
  and loads. The editor reads `gfx/worldgfx` the same way, and reports
  any other script file that ends inside a block.

`Layout::files_in` applies those rules to a `common/` dir. The code walks
other folders by rules of their own:

- Texture folders such as `flags/<category>` are read one level deep, and
  match the extension in any case. A `replace_path` of that folder
  discards the earlier files, as in `common/`; one of a folder above it
  does not. No `replace_path` on a texture folder has been checked in
  game.
- The `.asset` and `.gfx` files under `gfx/models` are read at any depth.
  A later layer's file of the same path, in any case, replaces the earlier
  one, and `replace_path` is not applied. The game finds a model through
  those registrations: in 4.5.2 a mod with
  `replace_path="gfx/models/ships/starbases"` left starbases looking as
  before.
- `interface/*.gfx` and `fonts/*.asset` are read from every layer with no
  file replacement. Where two layers define the same name, the later one
  wins.

To apply this, build a `filename → winning path` map for each dir across
the layers. Then parse the files in filename order and let later keys
replace earlier ones, except in the first-wins dirs. In practice, mods only add to the planet-class,
star-class, deposit and planet-modifier dirs. The layering still has to
be right there for the names.

## Rereading after a file changes

The app watches the roots the game data was read from. A settled change is
sorted by its path below its layer root into a kind of registry
(`RegistryKind` in `reload.rs`), and that kind is read again through the
whole layout, so override and `replace_path` rules hold as in a full
load. A path no loader reads is ignored. A test records every folder a
full load walks and fails when none of the kinds names one.

| Kind | What it watches | What it rereads |
|---|---|---|
| `initializers` | `common/solar_system_initializers` | The initializers, and the script index, which holds their definitions |
| `scripts` | `common/scripted_effects`, `events`, `common/on_actions`, `prescripted_countries`, `common/fallen_empires`, and the folders whose scripts name planet classes | The script index |
| `country_types`, `bypasses` | Their own definition folders | That registry |
| `colors`, `flags` | `flags/`, where `colors.txt` files are the colours and the rest the emblems and backgrounds | That registry |
| `localisation` | `localisation/*.yml` | The localisation |
| `variables` | `common/scripted_variables` | Everything, since every definition can name a variable |
| `definitions` | The folders the generator, the planet page and the map read: deposits, star and planet classes, modifiers, anomalies, colony types, dig sites, asteroid belts, ship sizes, starbase levels, section templates, megastructures, graphical cultures, scripted triggers, defines, random names, precursors, terraform links and game rules, and `common/inline_scripts` | Everything, since these feed one another |
| `galaxy_options` | `map/galaxy` and `map/setup_scenarios` | The galaxy shapes and sizes. Galaxy Forge saves scenarios into `map/setup_scenarios`, so these are reread on their own |
| `graphics` | `gfx/models`, `gfx/worldgfx`, and the `.gfx` files of `interface` | The model files, the star lighting and the sprites, and what is worked out from them |

The megastructure types, their offers and swaps, and the planet classes the
scripts and models mark (`GameData::derive`) are worked out from other
registries. They are worked out again whenever the scripts or the graphics
are reread. A reread that finds nothing where the old registry held
something is dropped, the old one stays in use, and the load's
diagnostics gain a `rebuild_failed` entry. The app keeps its textures
through a rebuild, and drops them when the rebuild names `graphics`.

The shader files in `gfx/FX` are not read. How a shader draws is in the
tables of `mod_compatibility/`.

## The model cache

A `model:` texture is baked to a PNG on first use (ADR 0007). The PNG is
kept in the platform cache directory under
`stellaris-galaxy-forge/textures`, named by a hash of the key, the roots of
the layers, the `.mesh` files of the model and every texture its meshes
draw with, and the bake version. A file or texture counts by its path,
length and modification time. A model request reads the model's `.mesh`
files to find the textures their materials name, even when the PNG is
cached, because those textures are part of the name.

A cached PNG nobody has asked for in 30 days is deleted when the app
starts, and a hit renews a file that is a day old. Raising `BAKE` in
`textures/mod.rs` gives every texture a new name, which is how a change to
the baker bakes them all again.

## Facts kept by hand for particular mods

`crates/sgf-gamedata/src/mod_compatibility/` is the only place that names a
mod. It holds what the mods' files do not say, as facts any mod could have,
one file per source: `vanilla.rs`, `giga.rs` and `paint_a_galaxy.rs`.

- The megastructure families the add dialog holds back, each by its first
  stage's key with the reason. The families after the first stage and the
  ruins go with it. Types hidden by what their files say need no entry.
  Among Gigastructural Engineering's, Orbital Elysium is held back: its
  completion puts one planet in the orbit of its body and removes the
  row, a shape not checked in game.
- The shader tables of the model baker: which shaders blend at their
  alpha, add onto what is behind them, test alpha, leave the specular map
  alone, or draw both faces.
- The Workshop items the app links to for Paint a Galaxy.
- The key prefixes that identify a mod, which the test
  `crates/sgf-gamedata/tests/mod_names.rs` looks for. It fails when a
  string literal in production code outside this folder holds a prefix or a
  Workshop id. The one exception is the Paint a Galaxy scenario format in
  sgf-core, which names the mod it needs and cannot read sgf-gamedata.

A new mod gets a file here, and its prefixes join the list.

## What definitions cannot give us

Definitions tell us which keys exist. They don't give us the rules for
using them. Whether a deposit may sit on a given planet is decided by a
`potential = { … }` trigger block. That is arbitrary script. The editor
compiles it and judges what it can, and a condition it cannot judge
leaves the answer unknown (ADR 0002). The deposit picker offers every
type, and puts first the types the game's roll could place on the planet:
those whose `potential` holds and whose `drop_weight` is above zero. A
type whose `potential` cannot be judged is not among them. The game is
still the oracle for whether a combination loads.

A terraforming candidate's required techs and ascension perks are the
set most of its `common/terraform` links ask for in `condition`, and
the first set seen wins a tie. An `OR` of techs and perks is one
requirement, shown as its alternatives joined with "or", and "another
condition" stands for an alternative that is neither, such as a
country flag. Checks under `NOT` or `NOR` don't count. This is a rule
of thumb: in vanilla, a few links behind a perk or an origin ask for
less.

## Rolling deposits and weights

- A deposit without `is_for_colonizable` is not for colonisable bodies:
  the game reads the missing key as `no`
  (`common/deposits/99_README_DEPOSITS.txt`). A deposit is orbital when
  its `station` names a station class. `none`, or no `station`, means the
  colony works it.
- A habitable world is topped up to `MIN_BLOCKED_DEPOSITS` and
  `MIN_UNBLOCKED_DEPOSITS` only from deposits with
  `use_for_min_max_adjustments = yes`, as the same README says. In 4.5 all
  52 flagged deposits are non-blockers, so vanilla has no blocker top-up.
  The two sample saves have 7 of 80 and 9 of 79 unowned habitable worlds
  with no blocker. `DEPOSIT_USED_CATEGORY_WEIGHT` is not part of that rule
  and is not read.
- A weight `modifier` that writes both `factor` and `add` multiplies first,
  then adds. No vanilla modifier writes both. I haven't checked the order
  in game. `FACTOR_BEFORE_ADD` in `crates/sgf-gamedata/src/weight.rs`
  holds it.

## Ownership and borders

- `galactic_object.sector` is often null (`4294967295`). A system with
  no sector is still owned by whoever runs its first starbase. That is
  how marauder clans and enclaves hold territory.
- To find that owner, follow `galactic_object.starbases` to
  `starbase_mgr.starbases.<id>.station`, then to `ships.<id>.fleet`,
  then to the country whose `fleets_manager.owned_fleets` lists that
  fleet. In the sample save, system 12 "Quiet Dark" has
  `starbases={ 44 }`, station 683, fleet 143, and country 20, of
  `type="dormant_marauders"`.
- `common/country_types/00_country_types.txt` sets
  `generate_borders = no` for `enclave`, `primitive`,
  `caravaneer_fleet`, `faction` and `nice_faction`. `caravaneer_home`
  has `generate_borders = yes`, so the Caravaneer citadel gets a
  territory.
- `is_space_critter = yes` marks the fauna types (`tiyanki`, `amoeba`,
  `crystal`, `cloud`, …) and every `guardian*` type. The marauder types
  are `dormant_marauders`, `awakened_marauders` and `ruined_marauders`.
- `NGraphics` in `common/defines/00_defines.txt` sets how far borders
  reach: `BORDER_SYSTEM_RADIUS = 35`, `BORDER_HYPERLANE_THICKNESS = 20`,
  `BORDER_OWNERLESS_SYSTEM_RADIUS = 30` and
  `BORDER_OWNERLESS_HYPERLANE_THICKNESS = 20`.
  `BORDER_INFLUENCE_MAX_DISTANCE_FACTOR` and
  `BORDER_OWNERLESS_INFLUENCE_MAX_DISTANCE_FACTOR` are both 1.88.
- Territories come from an influence field. Every owned system, every
  lane whose two ends have the same owner, every unowned system and
  every lane between two unowned systems is a source. A lane between
  two owners, or between an owned and an unowned system, is not. At a
  point, a source gives s = d / r, where d is the distance to the system
  or lane and r is its radius or thickness from the defines above. A
  source reaches no further than r times its max distance factor.
- Each owner's influence at a point is −k·ln Σ exp(−s/k) over its
  sources, with k = 0.155. All unowned sources count as one owner. The
  point goes to the owner with the lowest value. It is that owner's
  territory if the owner is a country that draws borders and the value
  is at most 0.80. k and that level were fitted to screenshots of the
  2330 save of 4.5.1. Open-space edges and holes measure 0.79 close up
  and 0.82 zoomed out, about a world unit apart, so the editor keeps one
  level. The border shader's `vMid` of 0.47 to 0.53 times the 1.88 reach
  would give 0.88 to 1.0, which the screenshots do not show.
- The fill deepens as the camera pulls back. The band widens in world
  units the same way, from about 2.3 to 5.4, so it is about 16 px wide
  close up and 7 px zoomed out. The shader blends both by camera distance
  over 1600.
- The map takes the `map` rgb as light. On screen a channel is
  255 · (k · a · c / 255 + h) ^ (1 / 2.2), with k 0.455, 0.495 and 0.545
  for red, green and blue. So `black` (27) reads about 64 and `white`
  about 185, and vivid colours look greyer than their rgb. The opacity a
  is 1 for a band at every distance. For a fill it climbs from about 0.15
  close up to 1 at 0.57 of the shader's distance, on a smoothstep. The
  haze h is light from the dust clouds over a territory. It is about 0.03
  at 0.61 of the distance and close to 0 at both ends. This was fitted to
  all 72 colours of `flags/colors.txt`, most on two empires or more, in
  screenshots of 4.6.2 at five distances. It lands within about 6 in rgb
  distance on average. The clouds themselves move a spot by about 6,
  and the glow of the galactic core brightens everything within 150 units
  of the centre.
- `flags/colors.txt` names the `flag`, `map` and `ship` rgb of each
  empire colour, and the map uses the `map` rgb. The map outlines a
  territory in the country's first flag colour. It fills it with the
  second or the third, whichever has the `map` rgb further from the
  first's. The comment above `randomizable_combo` in the same file says
  the fill is "the most visually distinct secondary swatch relative to
  slot0". Side by side with the game on a 4.5.1 save, straight-line
  distance in rgb picks the fill of all ten empires on screen that
  have no map colours of their own.
  Chimm Enterprises (`black` `red_orange` `orange`) fills in `orange`.
  Qix'Lufran Combine (`turquoise` `dark_brown` `black`) fills in
  `black`. The Chosen (`burgundy` `purple` `black`) fills in `purple`.
  Comparing brightness instead gets the Sirgogg and Nagyarian fills
  wrong, and comparing the `flag` rgb gets the Vissanan fill wrong.
- An empire with `flag.use_map_color=yes` (4.5) is painted in its
  fifth and sixth `colors` entries instead, the map border and fill
  ([format-notes.md](format-notes.md)).
- From screenshots of a 4.5.1 save, each territory has, from the
  inside out, a see-through fill that brightens towards its edge, a
  line about 2 px wide of the fill colour, and a band in the
  border colour. The band lies inside the territory, so two
  neighbours' bands sit side by side. The band stays 16 to 19 px wide
  on screen while a one-system pocket grows from 90 to 840 px, so it
  gets thinner against the map zooming in and thicker zooming out.
- An unowned system an empire surrounds is a hole in its territory,
  with the empire's band round the hole's edge. In the 2330 save of
  4.5.1, Chinorr Combine has holes round Iswyria, Terebellum, Wollaeus,
  Hazra and Jolun. None of them has a starbase. Each hole is an
  irregular oval, pushed away from the empire's nearer systems, so the
  star sits off-centre. The holes, the enclaves of one empire inside
  another, the rounded one-system pockets and the corridors along lanes
  all come out of the influence field. None of them is a special case.
- The bands show no tint of the fill under them, so they are opaque.
- A border in a flag colour is sometimes shifted in saturation and value,
  by steps from `COUNTRY_BORDER_COLOR_RANDOM_SATURATION_OFFSETS` and
  `_VALUE_OFFSETS` in `NGraphics`. On a 4.6.2 save where 45 empires had a
  first flag colour each, 14 borders were shifted. They included all eight
  whose colour was also the first of a hidden country, such as an enclave,
  `black` aside. What picks the other six and the steps is unknown. No
  fill was shifted, and neither was any border with `use_map_color=yes`,
  even with 47 empires in one colour.
- The fill colour's line along the inside of the band is a hairline,
  1 px at every zoom. Over Chimm's fill it reads about half way between
  the fill and the `map` rgb.
- `gfx/FX/border.shader` draws all of this from a distance field of the
  borders. Its band is `0.025 + 0.35 * f` wide in field units, with `f`
  the camera distance over 1600, capped at 1. So the band widens in
  world units as the camera rises and stops widening at 1600. The
  shader also darkens the outer quarter of the band by up to a quarter,
  more so the further out the camera is. On screen that quarter is about
  14% darker than the rest of the band.
- The band's inner edge comes from the influence field too. Take φ as
  the owner's influence less the nearest other owner's, or less the
  0.80 edge, whichever is larger, so φ is 0 on the outline and negative
  inside. The inner edge is where φ = −W·max(|∇φ|, 1/r), with r the
  35 of `BORDER_SYSTEM_RADIUS` and W the band width in world units.
  Where φ falls at least as steeply as round a lone system, the band is
  W wide. Where it falls slower, as across a neck between two lobes of
  one empire, the band covers a fixed range of φ instead. It widens
  there, and the two lobes' bands meet in an X. A piece too narrow to
  have an inner part is all band.
- W is 1.6 + 4.3·f world units, with f the shader's camera factor
  above. Close up on Chinorr Combine in the 2330 save, the band measured
  2.55 world units across 31 places, all within 4% of each other. Round
  a Sirgogg hole zoomed out, the band is about 5 world units where |∇φ|
  is 0.03 to 0.05 a world unit, and 9 to 10 where the field is
  shallowest. A band of fixed width in world units fits the first and
  not the second.
- Corners are round where two empires' borders meet, or a border meets
  open space. The editor rounds the max and min in φ over 0.2 of
  influence, which gives a corner of about 5.5 world units radius where
  two empires and an unowned system meet. A tighter radius read as a
  point beside the game's zoomed-out band. Two neighbours both near the
  edge of their influence then leave a hairline gap between them.
- Where three empires meet, the game leaves a soft dark spot. On a 4.6.2
  save with 75 empires, mostly in `black` borders, its darkest point reads
  about 37 and the border 64. The editor's rounder corners leave a larger
  gap, so it draws a rim of the darkened border colour under every
  territory to fill it.
- A sparse ring of one empire's systems can leave the band's inner
  edge closing round a patch that is still territory. The editor drops
  any such band piece unless it surrounds a real hole, as the game
  shows no band there.

## Empire names on the map

- The map writes empire, sector and nebula names in the bitmap fonts
  `map_name_border`, `map_name_sector` and `map_name_nebula`, defined in
  `interface/fonts.gfx`. All three use `path = "gfx/fonts/orbitron"`
  with `color = 0xffffffff`. Russian and Polish switch to `cg_34`, and
  Chinese, Japanese and Korean to TrueType header fonts.
- `gfx/fonts/orbitron.fnt` is a BMFont text file over `orbitron.tga`, a
  512x512 RGBA atlas rendered at 36 px. Its `info` line says
  `face="Orbitron"`. `fonts/fonts.asset` maps the face `Orbitron` to
  `gfx/fonts/Orbitron-Regular.ttf`, so the same face ships as TrueType.
  The editor follows that chain (`.gfx`, `.fnt`, `.asset`) through the
  install and enabled mods, and loads the TrueType file as a web font.
  Without an install it falls back to a light system face.
- The atlas has white glyphs with a dark, half-transparent halo baked
  round them. That halo is the soft glow round a name.
- `gfx/FX/mapname.shader` draws the names alpha-blended with no tint.
  Its `IS_NEBULA` guard is commented out, so the `vColor.a *= 0.25`
  inside it applies to every map name.
- `NCamera` in `common/defines/00_defines.txt` fades names and flags
  out as the camera rises: `BORDER_NAMES_FADEOUT_ZOOM = 600`,
  `BORDER_FLAG_FADEOUT_ZOOM = 600`, each with a `_SPEED` of 4.0.
  `NEBULA_NAMES_FADEOUT_ZOOM` is 250. The galaxy zoom steps are
  `{ 100 200 400 600 900 1500 3000 }`.
- `NGraphics` sizes them: `BORDER_FLAG_SCALE = 0.6`,
  `MAPNAME_BORDER_SCALE = 1.0`, `MAPNAME_BORDER_MIN_SIZE = 100`,
  `MAPNAME_BORDER_OFFSET_MUL = 0.75`, `MAPNAME_BORDER_OFFSET_ADD = 4.0`,
  `MAPNAME_NEBULA_SCALE = 0.8` and `MAPNAME_SECTOR_SCALE = 3`.
  `BORDER_MIN_SIZE_FOR_SYMBOL = 16` is commented "the border blob must
  be able to fit a square of x pixels" to show a symbol. The defines
  don't say what unit `MAPNAME_BORDER_MIN_SIZE` is in. Side by side
  with the editor at the same zoom, the game writes the names on
  one-system pockets about half as wide as 100 world units: "Chimm
  Enterprises" about 150 px against 280 px, "Caravansary Caravan
  Coalition" about 140 px against 280 px. So the editor writes a name
  at least half of `MAPNAME_BORDER_MIN_SIZE` wide, in world units.
  `GALAXY_SPACE_SCALE_MULT = 2.0` in `NCamera` may be why, but that is
  a guess. Large names already matched: "Qix'Lufran Combine" is about
  560 px in the game and 585 px in the editor. Nothing in the defines
  sets the emblem's colour or alpha.
- `NCamera` shows star names from `GALAXY_SHOW_STARNAME_ZOOM = 800`
  and fades empire names at 600, so empire names last until the camera
  is a third closer than where star names appear.
- From top-down screenshots of one save (a 4.5.1 game in 2330) in game
  and in the editor: every separate piece of an empire's territory gets
  its own emblem and name, however small. A vassal is labelled as its
  own country. The label is a T: a wide, short name, with the emblem
  centred on top of it.
- The name sits halfway down its piece, under the piece's centre of
  area. It is as wide as the piece's width at that row allows, so a
  narrow middle gets a small name even when a wider part of the piece
  lies elsewhere. If the centre is nearer one edge, the name slides
  away from it just far enough to use the whole width. An end of the
  name may reach over the border by about half a letter: the "H" of
  "Hissman Consciousness" and the "T" of "Test Empire" both do, by
  about 1–2% of the name's length. The game moves a label off that row
  only when the row doesn't reach the centre's x, or the room there is
  below the narrowest name.
- The table compares candidate rows for the name with the game's, each
  measured as a share of the territory's height from the top. The game's
  rows come from top-down screenshots of a 4.5.1 game in 2330. The
  candidates come from the editor's territories for the same save.
  "+ label" centres the whole emblem-and-name label on the point
  instead of the name.

  | Territory | Game | Box middle | Centre of area | + label | Pole | + label | Hull centre | + label |
  |---|---|---|---|---|---|---|---|---|
  | Hissman Consciousness | 0.49 | 0.50 | 0.54 | 0.59 | 0.80 | 0.85 | 0.53 | 0.58 |
  | Test Empire | 0.56 | 0.50 | 0.54 | 0.56 | 0.83 | 0.85 | 0.53 | 0.55 |
  | The Chosen, north-west piece | 0.68 | 0.50 | 0.38 | 0.44 | 0.53 | 0.60 | 0.38 | 0.45 |

  The box middle has the smallest total miss, and it is what the editor
  uses. None of the candidates explains The Chosen. Chinorr Combine is
  left out because the game leaves holes in its territory for unclaimed
  systems, which the editor's territories don't have yet.
- A piece too small for the narrowest name, such as a one-system Chimm
  Enterprises pocket, has its emblem on its centre with the name hanging
  below it, overflowing onto the next territory. No two empires' labels
  overlap. The emblem is flat white and partly see-through, about three
  to four times the name's cap height. Names are in world units, so
  they grow and shrink with the zoom.

## System radii

`NGameplay` in `common/defines` sets how far out a system's inner and
outer radii lie: `SYSTEM_MIN_INNER_RADIUS` (150),
`SYSTEM_INNER_RADIUS_OFFSET` (30) and `SYSTEM_OUTER_RADIUS_OFFSET` (100).
A mod can change any of them, and the last file to set one wins. The
editor reads them from the install and the enabled mods. Until game data
loads it uses vanilla's values.

## Names

The save stores a name as a template of the shape
`name = { key = "…" literal = yes variables = { … } }`.

- `PLANET_NAME_FORMAT` is `"$PARENT$ $NUMERAL$"` and
  `SUBPLANET_NAME_FORMAT` is `"$PARENT$$NUMERAL$"`. Both are in
  `localisation/english/main_1_l_english.yml`.
- `STAR_NAME_1_OF_2` is `"$NAME$ A"`, in
  `localisation/english/distant_stars_l_english.yml`.
- Country names use `AofB` and `AofBpfx` templates from
  `common/random_names/00_empire_names.txt`, for example
  `"{AofB{<imperial_mil> [This.GetCapitalSystemNameOrRandom]}}"`.
- Species name lists are in `localisation/english/name_lists/*.yml`.

## Nebulae

Each top-level `nebula` block lists its member systems explicitly, as
`galactic_object=<id>` entries. The game never works membership out
again from positions. `radius` is typically 30.

## Precursors

`common/precursor_civilizations/*.txt` holds one block per precursor.
Its key, such as `precursor_1`, is the star flag galaxy generation sets
on every system of that precursor's region (`flags={ precursor_1=… }`),
and the localisation key of its name. The flags are there on day one
and are never removed, and a system can be in more than one region.
Vanilla has nine. Its `possible` block puts Baol and Zroni behind
Ancient Relics, and Inetian and adAkkaria behind Cosmic Storms. The `precursor_system` flag is unrelated: a cosmic storms
anomaly sets it. Scenarios carry no system flags, so the Precursors
layer is for saves only.

## What the editor copies from the game

Some ids, names, defines and tables are copied by hand instead of read
from the install, such as the clouds of the start event `game_start.50`
in `crates/sgf-core/src/format/save/write/game_tables.rs`.
`crates/sgf-gamedata/tests/copied_from_game*.rs` compares the copies with
the install, so a game update that changes one fails a test.

## Scenario files

`map/setup_scenarios/*.txt` is layered the same way as `common/`.
Vanilla ships one grammar-reference file, and all of it is commented
out. A mod adds its own scenario files. It can also empty a vanilla
dynamic scenario with a 0-byte file of the same name. The grammar, and
the dispatch between `setup_scenario` and `static_galaxy_scenario`, are
in [format-notes.md](format-notes.md).

If two differently named files define a galaxy size under the same
name, both are kept. The "too many systems" warning uses the higher star
count of the two. I haven't checked in-game which of the two
definitions the game takes.

A scenario's `system.initializer` names a block under
`common/solar_system_initializers/**`. It is resolved like any other
vocabulary here, from the install first and then from the enabled mods
in load order. `usage` sorts the vanilla set:

| `usage` | Vanilla count |
|---|---|
| `misc_system_init` | 196 |
| `origin` | 14 |
| `custom_empire` | 9 |
| `nomad_init` (marauders) | 7 |
| `fallen_empire_init` | 7 |
| `empire_init` | 6 |

An initializer's category comes from its `usage`. Its defining file and
mod come from where it was read. There is no hand-kept list of them.

A scenario stores no positions, so a scenario system's bodies are laid
out from its initializer. Each block adds its `change_orbit` to a
running orbit, then each instance adds its `orbit_distance`. Each
instance turns its `orbit_angle` on from the body before, and the
first from 180°. A planet's moons do the same about the planet,
starting from a running orbit of 0 and an angle of 180°. System 217
of the 4.4 sample is Sol, and it matches this within a unit of radius
and a tenth of a degree, moons included. The 180° start is fixed. In
the two sample saves and the saves of one longer game, 242 systems have
a first planet with a fixed count and angle, and every one of them
starts from 180°. A ranged distance or angle shows as a range, and so
does every body after it. A ranged `count` is laid out as its rounded
midpoint. A star block's `count` is read as 1, in the layout and in
the roller. Previously Terraformed writes one to two, and Eliathion in
the 4.5 sample has one star. I haven't checked this in game beyond that
one system. A body with no `orbit_angle` can be anywhere on its orbit,
and the bodies after it turn on from it by 0.

A body with no `orbit_distance` lies 10 to 20 past the running orbit,
and the running orbit moves out to it. Every body after it moves out by
the same amount, as if the block had said
`orbit_distance = { min = 10 max = 20 }`. A moon with no
`orbit_distance` lies 10 to 20 past its planet's running orbit in the
same way. Only one planet in the saves has two such moons, and the
second lies 10 to 20 past the first. The two sample saves and the saves
of one longer game have 285 such bodies, 17 of them moons, and each
lies between 10.08 and 19.98 past the running orbit. The next body with
a distance lies exactly that distance past it, in all 55 cases. An
astral scar is the exception. It takes the place of a body and sits at
another orbit. The layout draws such a body as a band 10 to 20 past the
running orbit, and the bands add up like ranged distances. A distance
that names an undefined `@variable` is laid out the same way.

The add-system roller walks the same way. The star and planets turn on
from 180°, as in the game's saves. Each moon turns on from the moon
before, and a planet's first moon turns from 180°. The two sample saves
and the saves of one longer game have 537 planets with two or more
moons that state an `orbit_angle`. In all 970 pairs of neighbouring
moons, the second lies within its `orbit_angle` of the first. Measured
instead from one direction for the whole planet (0°, 180°, the planet's
own angle or its first moon), at most 672 of the 970 fit. Every first
moon lies within its `orbit_angle` of 180°. The roller draws a body
with no `orbit_distance` 10 to 20 past the running orbit, and the
bodies after it move out with it. It draws a random angle for a block
with no `orbit_angle`, as the game does. Barnard's Star
(`sol_neighbor_t1`) gives its planets none, and in the 4.4 sample
(system 614) they sit at scattered angles about the star.

The system view draws a scenario system from one example roll of that
walk. Gamedata draws each range with a generator seeded by the system's
id and a roll number, so the same system and roll always land the same
way. The details keep the ranges, and the roll gives the one orbit and
angle each body is drawn at.

Some scenario systems have planets that only the game can place: an
initializer that is `random`, empty or not in the install, or one that
places its bodies only through an `inline_script`. For those the roll
holds placeholder planets instead. The add-system generator rolls them
for the system's star class, or for any class when no layout makes that
one. They are then drawn in about the star until the outermost fits
inside the smallest inner radius a system has, `NGameplay`'s
`SYSTEM_MIN_INNER_RADIUS` (150 in vanilla).

## Fallen empires in a scenario

`common/fallen_empires/*.txt` has one entry per kind of fallen empire.
Its `initializer` names the home system's initializer. Galaxy Forge
also reads the `name`, `type`, first `ethos.ethic` and `flag` of the
`create_country` in its `create_country_effect`. Vanilla writes
`name = random` and `flag = random` in every entry, so a territory is
named by the entry's localisation (`fallen_machine_empire`) or by its
ethic with `fanatic_` dropped ("Materialist Fallen Empire"). It has no
colours of its own. When two files define the same entry, the last one
read is kept. I haven't checked that against the game.

The home initializer writes `set_owner = root` on its planets. The
systems it spawns call `create_fe_outpost`, a `create_starbase` with no
owner. The game gives both to `root`, the country it creates in the
home system. A fallen empire's territory is its home system and every
system its chain spawns, up to four spawns deep, that plants a starbase
with no owner or `owner = root`, or sets an owner through `root`.
`fallen_1_2` has `usage = fallen_empire_init` too, but no entry names
it, so it is a member and not a home.

Every vanilla fallen empire spawn writes `distance = { min max }`,
measured from the system that spawns it. A member has to stand within
the sum of those `max` values along its spawns, plus a quarter, of the
home system. That is 50 for an outpost the home spawns and 100 for a
colony spawned by one of those outposts. A `spawn_system`'s
`max_distance` counts the same way. A spawn bounded only by
`hyperlane_jumps`, or by nothing, puts no limit on the distance. In the
4.4 sample the farthest member stands 58 from its home.

When two fallen empires of the same kind could hold a system, it goes
to the nearer home. The owners are cached until an initializer or a
statement's `effect` changes, and moving a system changes neither, so
the nearer home is the one at the last change, not after the move.

The 4.4 sample's scenario has three fallen empires. In the save,
country 15 holds `fallen_machine` (246) and the four systems it
spawns: 0, 64, 672 and 774. The materialist empire holds `fallen_1`
(58) and its seven spawned systems. The spiritualist empire holds
`fallen_2` (521) and six spawned systems, and also three plain systems
(63, 641 and 721) that no initializer gives it. The holy worlds
(`fallen_holy_01` to `04`) build nothing for it and are unowned.

A scenario system's megastructures and starbase are placed from its
initializer too. A `spawn_megastructure` with `orbit_angle` and
`orbit_distance` stands at that distance and at the written angle plus
180°, the same start the bodies' walk uses. The L-Gate written at 225°
stands at 45° in the 4.4 sample, and the fallen machine empire's ring
quadrant written at −90° stands at 90°. A ranged distance or angle is
placed at its midpoint. Every ring quadrant written at 45 stands at
45.20385 in the saves, in four systems. I can't explain the extra 0.2, and
the editor places it at 45. A spawn with no position stands at the
centre.

`planet = star` ties a structure to the system's star, and `planet =
event_target:X` to the body whose block saves `X`, the last copy when the
block spawns several. A tied row stands on its body in the save.
`coords_from` puts it at a body's point without tying it. A spawn written
in a body's block, through `solar_system = { … }`, is spawned once per
copy of that block, and `planet = prev` there names the body. A target
the initializer doesn't save, such as one an event saves, leaves the
structure with no point.

`random_pos = yes` leaves the point to the game. Five vanilla spawns use
it: a ruined gateway, a ruined Ness gateway, two derelict gateways and a
ruined Hyper Relay. A gateway lands at a random distance between the
system's `inner_radius` and `outer_radius`, at any angle. In a fresh
4.5.2 game the `abandoned_gateways_01` gateways stood at 0.82, 0.20 and
0.16 of the way from the inner to the outer radius, and 24 gateways in
four older sample saves at 0.04 to 0.97. The editor shows a stand-in in
the middle of that band and sends the band with it. It shows a relay at
1.05 × `inner_radius`, where every built relay stands. No relay placed
at random has been checked in game.

The main starbase stands at (a, −a), with a = 11.7 + 0.33 × the star's
size. 509 of the 558 starbases in the saves checked fit this. A fallen
empire's citadel comes from `create_fe_citadel = yes`, a scripted effect
with no parameters whose body is one `create_starbase`. The editor reads
the spawns and starbases of such an effect when an initializer's own
effects call it, one level deep. Effects that take parameters are not
read.

A spawn or starbase with an `owner = event_target:X` belongs to the
territory that token makes. One with no owner belongs to the territory
the system joins. Fallen empire ring quadrants name no owner, and the
saves show them owned by the fallen empire. A fallen empire's systems
join its territory (see Fallen empires in a scenario), so their
quadrants and citadels take the fallen empire as owner.

## References (for edge cases, never for bundling)

- `jomini` (Rust) parses this dialect including comments and operators.
- CWTools' config rules document each `common/` dir's schema.
- Irony Mod Manager is a working implementation of the layering rules.
