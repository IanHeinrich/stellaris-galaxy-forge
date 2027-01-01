"""Counts what a save's text holds of each list the app shows.

    python scripts/sample_counts.py testdata/4.6-day-one.sav [more.sav ...]

Prints a column for each save, in the form of the table in
crates/sgf-core/tests/sample_counts.rs, which compares it with what our readers give.
testdata/README.md says how to add a sample.

The numbers are only worth having while they come from somewhere else than our code: this
file has its own parser and must not call sgf, `sgf shape` or anything built from crates/.
When the game moves a key, both this and the reader have to learn it.
"""

import re
import sys
import zipfile
from collections import Counter
from pathlib import Path

NULL = "4294967295"
RING_BIT = 256
MOON_BIT = 512
TOKEN = re.compile(r'"(?:[^"\\]|\\.)*"|[{}=]|[^\s{}="]+')


class Block(list):
    """A `{ }` as (key or None, value) pairs in file order; a value is a str or a Block."""

    def all(self, key):
        return [value for name, value in self if name == key]

    def get(self, key, default=None):
        return next((value for name, value in self if name == key), default)

    def at(self, *keys):
        found = self
        for key in keys:
            if not isinstance(found, Block):
                return None
            found = found.get(key)
        return found


def parse(text):
    root = Block()
    above = []
    here = root
    key = None
    # A scalar that is a key if `=` follows it.
    held = None
    for match in TOKEN.finditer(text):
        token = match.group()
        if token == "=":
            key, held = held, None
            continue
        if held is not None:
            here.append((None, held))
            held = None
        if token == "{":
            block = Block()
            here.append((key, block))
            above.append(here)
            here, key = block, None
        elif token == "}":
            here = above.pop()
        else:
            value = token[1:-1] if token[0] == '"' else token
            if key is None:
                held = value
            else:
                here.append((key, value))
                key = None
    if held is not None:
        here.append((None, held))
    if above:
        raise SystemExit(f"{len(above)} blocks are never closed")
    return root


def items(block):
    """The pairs of `block`; none when the key is absent or not a block."""
    return block if isinstance(block, Block) else []


def rows(block):
    """The living rows of a table, by id: a dead one is `<id>=none`."""
    return {key: value for key, value in items(block) if key and isinstance(value, Block)}


def ids(block):
    return [v for key, v in items(block) if key is None and isinstance(v, str) and v != NULL]


def real(value):
    return value not in (None, "", NULL)


def named(row, *keys):
    return isinstance(row, Block) and real(row.at(*keys))


def flagged(fleet, key):
    """3.x writes the mark on the fleet, 4.x in `settings` or `properties`."""
    blocks = (fleet, fleet.get("settings"), fleet.get("properties"))
    return any(isinstance(block, Block) and block.get(key) == "yes" for block in blocks)


def total(lists):
    return sum(len(each) for each in lists)


def held(id_list, table, key="type"):
    """The rows of `table` that `id_list` names and that say `key`."""
    return [table[i] for i in id_list if i in table and table[i].get(key)]


def count(save):
    out = {}
    systems = rows(save.get("galactic_object")).values()
    bodies = rows(save.at("planets", "planet"))
    countries = rows(save.get("country")).values()

    out["systems"] = len(systems)
    lanes = [lane for s in systems for lane in rows_listed(s.get("hyperlane"))]
    out["lane ends"] = len(lanes)
    out["relay lane ends"] = sum(lane.get("bridge") == "yes" for lane in lanes)
    out["belts"] = total(rows_listed(s.get("asteroid_belts")) for s in systems)
    lines = rows(save.get("orbital_line"))
    out["orbit lines"] = sum(i in lines for s in systems for i in ids(s.get("orbital_line")))
    out["ambient objects"] = total(items(s.get("ambient_object")) for s in systems)
    out["system flags"] = total(items(s.get("flags")) for s in systems)
    nebulae = save.all("nebula")
    out["systems in a sector"] = sum(named(s, "sector") for s in systems)
    out["nebulae"] = len(nebulae)
    out["nebula members"] = total(n.all("galactic_object") for n in nebulae)

    count_bodies(out, save, bodies, systems, countries)
    count_colonies(out, save, bodies)
    count_fleets(out, save, systems)
    count_structures(out, save, systems)
    count_empires(out, save, countries)
    return out


def rows_listed(block):
    return [value for _, value in items(block) if isinstance(value, Block)]


def bit(body, mask):
    return bool(int(body.get("binary_flags") or 0) & mask)


def timed(body):
    """4.x lists the modifiers in `items`; 3.x writes `modifier` and `days` pairs."""
    found = []
    for block in body.all("timed_modifier"):
        if block.get("items") is None:
            found += zip(block.all("modifier"), block.all("days"))
        else:
            found += [(i.get("modifier"), i.get("days")) for i in rows_listed(block.get("items"))]
    return found


def count_bodies(out, save, by_id, systems, countries):
    bodies = by_id.values()
    out["bodies the systems list"] = sum(p in by_id for s in systems for p in s.all("planet"))
    out["bodies"] = len(bodies)
    out["moons"] = sum(b.get("is_moon") == "yes" or bit(b, MOON_BIT) for b in bodies)
    out["bodies around another"] = sum(named(b, "moon_of") for b in bodies)
    out["rings"] = sum(b.get("has_ring") == "yes" or bit(b, RING_BIT) for b in bodies)
    table = rows(save.get("deposit"))
    deposits = [d for b in bodies for d in held(ids(b.get("deposits")), table)]
    out["deposits"] = len(deposits)
    out["deposits that swap"] = sum(bool(d.get("swap_type")) for d in deposits)
    out["planet modifiers"] = total(b.all("planet_modifier") for b in bodies)
    modifiers = [m for b in bodies for m in timed(b)]
    out["timed modifiers"] = len(modifiers)
    out["permanent modifiers"] = sum(float(days) < 0 for _, days in modifiers)
    out["anomalies"] = sum(bool(b.get("anomaly")) for b in bodies)
    out["anomalies found"] = total(ids(c.at("events", "anomalies")) for c in countries)
    out["bodies naming a surveyor"] = sum(named(b, "surveyed_by") for b in bodies)
    # Type 0 is a planet. A country keeps one that the game has since removed.
    surveys = [
        ids(c.get("surveyed"))
        + [h.get("id") for h in rows_listed(c.get("surveyed_deposit_holders")) if h.get("type") == "0"]
        for c in countries
    ]
    out["bodies surveyed, by country"] = sum(i in by_id for each in surveys for i in each)
    out["body flags"] = total(items(b.get("flags")) for b in bodies)
    out["orbital stations"] = sum(named(b, "shipclass_orbital_station") for b in bodies)
    out["bodies with a model"] = sum(bool(b.get("entity_name")) for b in bodies)
    out["bodies with a picture"] = sum(bool(b.get("picture")) for b in bodies)
    queued = rows(save.at("construction", "item_mgr", "items")).values()
    out["blockers being cleared"] = sum(
        isinstance(i.get("buildable_clear_deposit_blocker"), Block) for i in queued
    )
    out["dig sites"] = len(rows(save.at("archaeological_sites", "sites")))
    out["bodies with an owner"] = sum(named(b, "owner") for b in bodies)


def zone_ids(district, slots):
    """4.6 has a slot between a district and its zone, which may be empty."""
    if district.get("zone_slots") is None:
        return ids(district.get("zones"))
    found = [slots[i].get("zone") for i in ids(district.get("zone_slots")) if i in slots]
    return [zone for zone in found if real(zone)]


def count_colonies(out, save, bodies):
    """The colonies that stand on a planet; an arkship's are on no planet's page."""
    colonies = rows(save.get("colony"))
    districts = rows(save.get("districts"))
    slots = rows(save.get("zone_slots"))
    zones = rows(save.get("zones"))
    buildings = rows(save.get("buildings"))
    pops = rows(save.get("pop"))
    names = ("colonies", "pops", "species on colonies", "designations")
    names += ("designations set by hand", "district types", "district levels", "zones", "buildings")
    n = dict.fromkeys(names, 0)
    for body in bodies.values():
        # 3.x has no `colony` table: a planet with an owner holds all this itself.
        here = colonies.get(body.get("colony")) if named(body, "colony") else body
        # A planet can keep the id of a colony that is gone, and the table has no row for it.
        if here is None or (here is body and not named(body, "owner")):
            continue
        n["colonies"] += 1
        n["designations"] += bool(here.get("final_designation"))
        n["designations set by hand"] += bool(here.get("designation"))
        if here is body:
            living = [pops[i] for i in ids(body.get("pop"))]
            n["pops"] += len(living)
            n["species on colonies"] += len({p.get("species") for p in living})
            n["district types"] += len(set(body.all("district")))
            n["district levels"] += len(body.all("district"))
            n["buildings"] += len(held(ids(body.get("buildings")), buildings))
            continue
        n["pops"] += int(here.get("num_sapient_pops") or 0)
        n["species on colonies"] += len(rows(here.get("species_information")))
        built = held(ids(here.get("districts")), districts)
        n["district types"] += len({d.get("type") for d in built})
        n["district levels"] += sum(int(d.get("level") or 0) for d in built)
        stood = [z for d in built for z in held(zone_ids(d, slots), zones)]
        n["zones"] += len(stood)
        n["buildings"] += total(held(ids(z.get("buildings")), buildings) for z in stood)
    out.update(n)


def ship_size(ship, designs):
    """4.x builds a ship to a growth stage of its design; 3.x names the design."""
    design = designs.get(ship.get("ship_design") or ship.at("ship_design_implementation", "design"))
    if design is None:
        return None
    if design.get("growth_stages") is None:
        return design.get("ship_size")
    stage = int(ship.at("ship_design_implementation", "growth_stage") or 0)
    return rows_listed(design.get("growth_stages"))[stage].get("ship_size")


def order_body(fleet):
    """The planet a fleet's order is aimed at, in any of the four ways an order says so."""
    order = next((v for _, v in items(fleet.get("current_order")) if isinstance(v, Block)), None)
    if order is None:
        return None
    if named(order, "planet"):
        return order.get("planet")
    if order.at("deposit_holder", "type") == "0":
        return order.at("deposit_holder", "id")
    if order.at("target", "type") == "planet":
        return order.at("target", "reference")
    return order.at("orbitable", "planet")


def count_fleets(out, save, systems):
    table = rows(save.get("fleet"))
    ships = rows(save.get("ships"))
    designs = rows(save.get("ship_design"))
    fleets = [table[i] for s in systems for i in ids(s.get("fleet_presence")) if i in table]
    out["fleets"] = len(fleets)
    out["ships"] = total(ids(f.get("ships")) for f in fleets)
    out["ships with a size"] = sum(
        bool(i in ships and ship_size(ships[i], designs)) for f in fleets for i in ids(f.get("ships"))
    )

    # 3.x has no `ship_class`. A fleet that is no station, civilian or troop transport is the same
    # thing, which the saves that have both confirm.
    def fights(fleet):
        sizes = {ship_size(ships[i], designs) for i in ids(fleet.get("ships")) if i in ships}
        return not (flagged(fleet, "station") or flagged(fleet, "civilian") or "transport" in sizes)

    classed = ("shipclass_military", "shipclass_military_special")
    military = [f for f in fleets if fights(f)]
    if any(f.get("ship_class") for f in fleets):
        by_class = [f for f in fleets if f.get("ship_class") in classed]
        if len(by_class) != len(military):
            print(f"{len(by_class)} military by class, {len(military)} by rule", file=sys.stderr)
        military = by_class
    out["military fleets"] = len(military)
    out["military power"] = round(sum(float(f.get("military_power") or 0) for f in military))
    out["fleets with an order"] = sum(bool(items(f.get("current_order"))) for f in fleets)
    out["orders at a body"] = sum(real(order_body(f)) for f in fleets)
    out["station fleets"] = sum(flagged(f, "station") for f in fleets)
    out["guardians"] = sum(flagged(f, "is_boss") for f in fleets)


def count_structures(out, save, systems):
    table = rows(save.at("starbase_mgr", "starbases"))
    starbases = [table[i] for s in systems for i in ids(s.get("starbases")) if i in table]
    out["starbases"] = len(starbases)
    out["starbase modules"] = total(items(b.get("modules")) for b in starbases)
    out["starbase buildings"] = total(items(b.get("buildings")) for b in starbases)
    out["starbases with a type"] = sum(bool(b.get("type")) for b in starbases)
    ships = rows(save.get("ships"))
    stations = [ships[b.get("station")] for b in starbases if b.get("station") in ships]
    out["starbase hull points"] = round(sum(float(s.get("max_hitpoints") or 0) for s in stations))
    megastructures = rows(save.get("megastructures")).values()
    out["megastructures"] = len(megastructures)
    out["megastructures at a body"] = sum(named(m, "planet") for m in megastructures)
    kinds = Counter(b.get("type") for b in rows(save.get("bypasses")).values())
    out["gateways"] = kinds["gateway"]
    out["L-Gates"] = kinds["lgate"]
    out["wormhole ends"] = kinds["wormhole"]
    out["shroud tunnels"] = kinds["shroud_tunnel"]
    out["natural wormholes"] = len(rows(save.get("natural_wormholes")))
    networks = rows(save.get("waystation_networks")).values()
    out["waystations"] = total(ids(n.get("waystations")) for n in networks)


def leader_traits(leader):
    """3.x keeps them under the role of the leader's class."""
    role = leader.at("roles", leader.get("class"))
    return role.all("trait") if isinstance(role, Block) else leader.all("traits")


def count_empires(out, save, countries):
    out["countries"] = len(countries)
    out["colonies owned"] = total(ids(c.get("owned_planets")) for c in countries)
    out["country flags"] = total(items(c.get("flags")) for c in countries)
    out["global flags"] = len(items(save.get("flags")))
    # 4.5 writes one `ethics` list where earlier saves repeat `ethic`.
    ethics = [
        ids(e.get("ethics")) + e.all("ethic")
        for e in (c.get("ethos") for c in countries)
        if isinstance(e, Block)
    ]
    out["countries with ethics"] = sum(bool(each) for each in ethics)
    out["ethics"] = total(ethics)
    out["civics"] = total(items(c.at("government", "civics")) for c in countries)
    out["council seats"] = total(items(c.at("government", "picked_council_types")) for c in countries)
    # A country with the module and no `resources` has none in store.
    stores = [c.at("modules", "standard_economy_module") for c in countries]
    stores = [each for each in stores if isinstance(each, Block)]
    out["countries with a store"] = len(stores)
    out["resources stored"] = total(items(each.get("resources")) for each in stores)

    statuses = [c.get("tech_status") for c in countries]
    statuses = [each for each in statuses if isinstance(each, Block)]
    out["technologies researched"] = total(each.all("technology") for each in statuses)

    table = rows(save.get("leaders"))

    def living(id_list):
        return [table[i] for i in id_list if i in table and not real(table[i].get("death_date"))]

    leaders = [each for c in countries for each in living(ids(c.get("owned_leaders")))]
    out["leaders"] = len(leaders)
    out["leader traits"] = total(leader_traits(each) for each in leaders)
    out["leaders with a design"] = sum(isinstance(e.get("design"), Block) for e in leaders)
    out["leaders on a council"] = sum(named(e, "council_location", "id") for e in leaders)
    out["leaders posted"] = sum(named(e, "location", "type") for e in leaders)
    pools = [c.at("modules", "standard_leader_module", "leaders") for c in countries]
    out["leaders for hire"] = total(living(ids(pool)) for pool in pools)
    species = rows(save.get("species_db")).values()
    out["species"] = len(species)
    out["species traits"] = total(
        s.get("traits").all("trait") for s in species if isinstance(s.get("traits"), Block)
    )


def main(paths):
    columns = []
    for path in paths:
        with zipfile.ZipFile(path) as archive:
            text = archive.read("gamestate").decode("utf-8", "replace")
        columns.append((Path(path).stem, count(parse(text))))
    print(f"{'':27}", *(f"| {name:12}" for name, _ in columns))
    for row in columns[0][1]:
        print(f"{row:27}", *(f"| {counts[row]:<12}" for _, counts in columns))


if __name__ == "__main__":
    if len(sys.argv) < 2:
        raise SystemExit(__doc__)
    main(sys.argv[1:])
