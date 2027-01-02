//! What events and the stories they tell hold on to.

use super::After::{Left, Taken};
use super::{GAMES_OWN, KEPT, Place, Table, WITHIN_A_DAY, WITHIN_A_MONTH, by_type, key, one};

/// The word in the `type` of an event's scope, for the table its `id` belongs to.
const SCOPES: &[(&str, Table)] = &[
    ("ambient_object", Table::AmbientObject),
    ("archaeological_site", Table::Site),
    ("astral_rift", Table::Rift),
    ("colony", Table::Colony),
    ("country", Table::Country),
    ("espionage_operation", Table::Operation),
    ("first_contact", Table::FirstContact),
    ("fleet", Table::Fleet),
    ("galactic_object", Table::System),
    ("ideology", Table::Ideology),
    ("leader", Table::Leader),
    ("planet", Table::Planet),
    ("ship", Table::Ship),
    ("situation", Table::Situation),
    ("species", Table::Species),
    ("spynetwork", Table::SpyNetwork),
    ("storms", Table::Storm),
];

/// What was seen of a special project at a planet that is gone.
const PROJECT: &str = "the game drops a project nobody has begun within a month, and keeps one begun, \
    at a standstill, whose empire has no capital left (4.6.2)";

pub(super) const PLACES: &[Place] = &[
    by_type(
        "archaeological_sites/sites/#/events/[]/scope/../id",
        SCOPES,
        Left(GAMES_OWN),
    ),
    by_type(
        "archaeological_sites/sites/#/completed/[]/events/[]/scope/../id",
        SCOPES,
        Taken,
    ),
    by_type(
        "astral_rifts/rifts/#/event/scope/../id",
        SCOPES,
        Left(GAMES_OWN),
    ),
    by_type(
        "astral_rifts/rifts/#/events/[]/scope/../id",
        SCOPES,
        Left(GAMES_OWN),
    ),
    one("country/#/events/anomalies", Table::Planet, Taken),
    one("country/#/events/missions", Table::Mission, Taken),
    one("country/#/events/situations", Table::Situation, Taken),
    by_type(
        "country/#/events/event_chain/scope/../id",
        SCOPES,
        Left(GAMES_OWN),
    ),
    by_type(
        "country/#/events/poi/[]/scope/../id",
        SCOPES,
        Left(GAMES_OWN),
    ),
    by_type(
        "country/#/events/special_project/scope/../id",
        SCOPES,
        Left(GAMES_OWN),
    ),
    one(
        "country/#/events/special_project/planet",
        Table::Planet,
        Taken,
    ),
    by_type(
        "country/#/events/special_project/carrier/reference",
        &[("planet", Table::Planet), ("ship", Table::Ship)],
        Left(PROJECT),
    ),
    one(
        "country/#/events/special_project/ambient_object",
        Table::AmbientObject,
        Taken,
    ),
    one(
        "country/#/events/special_project/debris",
        Table::Debris,
        Taken,
    ),
    by_type(
        "country/#/events/special_project/coordinate/id",
        &[
            ("2", Table::Planet),
            ("0", Table::Ship),
            ("1", Table::AmbientObject),
            ("5", Table::Debris),
        ],
        Left(PROJECT),
    ),
    one(
        "country/#/events/special_project/species/[]/planet",
        Table::Colony,
        Left(WITHIN_A_DAY),
    ),
    one(
        "country/#/events/special_project/species/[]/species",
        Table::Species,
        Taken,
    ),
    one(
        "country/#/events/special_project/convert_to",
        Table::Species,
        Taken,
    ),
    by_type(
        "country/#/modules/standard_event_module/delayed_event/scope/../id",
        SCOPES,
        Left(GAMES_OWN),
    ),
    by_type(
        "espionage_operations/operations/#/events/[]/scope/../id",
        SCOPES,
        Taken,
    ),
    one("first_contacts/contacts/#/country", Table::Country, Taken),
    one("first_contacts/contacts/#/owner", Table::Country, Taken),
    one(
        "first_contacts/contacts/#/leader",
        Table::Leader,
        Left(GAMES_OWN),
    ),
    by_type(
        "first_contacts/contacts/#/event/scope/../id",
        SCOPES,
        Left(GAMES_OWN),
    ),
    by_type(
        "first_contacts/contacts/#/events/[]/scope/../id",
        SCOPES,
        Left(GAMES_OWN),
    ),
    by_type("fleet/#/actions/../scope/../id", SCOPES, Left(KEPT)),
    one("ideologies/ideologies/#/origin", Table::Country, Taken),
    one("ideologies/ideologies/#/custodian", Table::Country, Taken),
    one("ideologies/ideologies/#/advocates", Table::Leader, Taken),
    one(
        "ideologies/ideologies/#/adopting_countries",
        Table::Country,
        Taken,
    ),
    one(
        "ideologies/ideologies/#/affected_systems",
        Table::System,
        Left(KEPT),
    ),
    key(
        "ideologies/ideologies/#/affected_empires/#",
        Table::Country,
        Taken,
    ),
    one(
        "ideologies/ideologies/#/affected_empires/#/faction",
        Table::PopFaction,
        Taken,
    ),
    one(
        "ideologies/ideologies/#/emitters/[]/emitter/id",
        Table::Colony,
        Left(GAMES_OWN),
    ),
    one(
        "ideologies/ideologies/#/emitters/[]/emitter/owner",
        Table::Country,
        Taken,
    ),
    one(
        "ideologies/ideologies/#/low_priority_emitters/[]/emitter/id",
        Table::Colony,
        Left(GAMES_OWN),
    ),
    one(
        "ideologies/ideologies/#/low_priority_emitters/[]/emitter/owner",
        Table::Country,
        Taken,
    ),
    one(
        "ideologies/ideologies/#/systems_within_reach/[]/system",
        Table::System,
        Left(WITHIN_A_MONTH),
    ),
    one(
        "ideologies/ideologies/#/systems_within_reach/[]/emitter/id",
        Table::Colony,
        Left(GAMES_OWN),
    ),
    one(
        "ideologies/ideologies/#/systems_within_reach/[]/emitter/owner",
        Table::Country,
        Taken,
    ),
    by_type("leaders/#/delayed_event/scope/../id", SCOPES, Taken),
    one("missions/#/issuer", Table::Country, Taken),
    one("missions/#/operator", Table::Country, Taken),
    by_type(
        "missions/#/location/id",
        &[("4", Table::System)],
        Left(WITHIN_A_DAY),
    ),
    by_type("missions/#/scope/../id", SCOPES, Left(KEPT)),
    one("contracts/available", Table::Mission, Taken),
    one("contracts/in_progress", Table::Mission, Taken),
    one(
        "country/#/modules/standard_shroud_module/patron_relations",
        Table::PatronRelation,
        Taken,
    ),
    one("patron_relations/#/owner", Table::Country, Taken),
    one("patron_relations/#/leaders", Table::Leader, Taken),
    by_type(
        "planets/planet/#/delayed_event/scope/../id",
        SCOPES,
        Left(GAMES_OWN),
    ),
    one("player_event/country", Table::Country, Taken),
    by_type("player_event/scope/../id", SCOPES, Left(KEPT)),
    by_type("saved_event_target/id", SCOPES, Left(GAMES_OWN)),
    one("saved_leaders/*", Table::Leader, Taken),
    one("situations/situations/#/country", Table::Country, Taken),
    by_type("situations/situations/#/target/id", SCOPES, Left(KEPT)),
    one("last_created_ambient_object", Table::AmbientObject, Taken),
    one("last_created_army", Table::Army, Left(KEPT)),
    one("last_created_cosmic_storm", Table::Storm, Taken),
    one(
        "last_created_cosmic_storm_influence_field",
        Table::StormField,
        Taken,
    ),
    one("last_created_country", Table::Country, Left(GAMES_OWN)),
    one("last_created_design", Table::Design, Taken),
    one("last_created_fleet", Table::Fleet, Left(KEPT)),
    one("last_created_leader", Table::Leader, Left(KEPT)),
    one("last_created_pop", Table::Pop, Taken),
    one("last_created_pop_faction", Table::PopFaction, Taken),
    one("last_created_ship", Table::Ship, Left(KEPT)),
    one("last_created_species_ref", Table::Species, Taken),
    one("last_refugee_country", Table::Country, Taken),
];
