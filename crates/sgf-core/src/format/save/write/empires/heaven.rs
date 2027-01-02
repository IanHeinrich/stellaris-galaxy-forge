//! `AddWarInHeaven`: the flags and events with which the game's own scripts wake two fallen
//! empires and set them at war.

use crate::entity::facts::heaven::{self, HEAVEN};
use crate::format::save::write::flags;
use crate::format::save::write::leaders::pending_event;
use crate::format::save::write::place;
use crate::format::save::write::shared::live_country;
use crate::message::Message;
use crate::ops::rules::named_country;
use crate::ops::{FlagHolder, OpError, Plan};
use crate::session::Session;
use crate::views::heaven::{FallenKind, FallenUnfit, HeavenStage, WarInHeaven};
use crate::views::leader_roster::PendingEvent;

/// The days until the first wakes, until the rival's event fires and until the one of the war does.
/// The game tries the last two anew each day until all they ask for is so.
const DAYS: [u32; 3] = [1, 5, 10];

/// The first wakes by the event the game wakes one of its kind with, unless it is awake. The rival
/// is flagged as the game flags one, and its two events wait on it. Neither flag nor event is
/// written where it is there already.
pub(crate) fn plan_start(
    plan: &mut Plan,
    s: &Session,
    first: u32,
    rival: u32,
) -> Result<Message, OpError> {
    let save = heaven::of_save(&s.doc, &s.graph);
    check(s, &save, first, rival)?;
    let found = save.fallen.iter().find(|power| power.country == first);
    let (kind, awake) = found.map_or((FallenKind::Ordinary, false), |it| (it.kind, it.awake));
    for flag in [HEAVEN.woken, HEAVEN.soon] {
        if !s.graph.global_flags.iter().any(|held| held.name == flag) {
            flags::plan_add(plan, s, FlagHolder::Galaxy, flag)?;
        }
    }
    // The events of the other two set it themselves.
    if awake || kind == FallenKind::Machine {
        flag_country(plan, s, first, HEAVEN.first)?;
    }
    flag_country(plan, s, rival, HEAVEN.rival)?;
    let wait = |event: &str, days| PendingEvent {
        event: event.to_owned(),
        days,
    };
    if !awake {
        let wakes = match kind {
            FallenKind::Ordinary => HEAVEN.wakes_ordinary,
            FallenKind::Machine => HEAVEN.wakes_machine,
            FallenKind::Hive => HEAVEN.wakes_hive,
        };
        let edit = live_country(plan, &s.doc, first)?;
        pending_event::add(edit, s, first, &[wait(wakes, DAYS[0])])?;
    }
    let edit = live_country(plan, &s.doc, rival)?;
    let events = [
        wait(HEAVEN.wakes_rival, DAYS[1]),
        wait(HEAVEN.declares, DAYS[2]),
    ];
    pending_event::add(edit, s, rival, &events)?;
    Ok(Message::new("ops.started_war_in_heaven")
        .arg("first", named_country(&s.graph, first))
        .arg("rival", named_country(&s.graph, rival)))
}

fn flag_country(plan: &mut Plan, s: &Session, country: u32, flag: &str) -> Result<(), OpError> {
    let edit = live_country(plan, &s.doc, country)?;
    let today = flags::set_today(&s.doc)?;
    flags::add_missing(edit, vec![(flag, today)], &place::country::FLAGS)
}

fn check(s: &Session, save: &WarInHeaven, first: u32, rival: u32) -> Result<(), OpError> {
    let plain = |key| Err(OpError::refused(Message::new(key)));
    let of = |key, country| {
        let message = Message::new(key).arg("country", named_country(&s.graph, country));
        Err(OpError::refused(message))
    };
    if !save.dlc {
        return plain("errors.op.heaven.dlc");
    }
    match save.stage {
        HeavenStage::None => {}
        HeavenStage::Coming => return plain("errors.op.heaven.coming"),
        HeavenStage::Begun => return plain("errors.op.heaven.begun"),
    }
    if first == rival {
        return plain("errors.op.heaven.one");
    }
    for country in [first, rival] {
        let Some(power) = save.fallen.iter().find(|power| power.country == country) else {
            return of("errors.op.heaven.not_fallen", country);
        };
        match power.unfit {
            None => {}
            Some(FallenUnfit::AbsorbedHive) => return of("errors.op.heaven.hive", country),
            Some(FallenUnfit::AtWar) => return of("errors.op.heaven.at_war", country),
            Some(FallenUnfit::TooWeak) => return of("errors.op.heaven.weak", country),
        }
    }
    if let Some(awake) = save.awake()
        && !save.firsts().any(|power| power.country == first)
    {
        return of("errors.op.heaven.awake_first", awake.country);
    }
    if !save.rivals(first).any(|power| power.country == rival) {
        let awake = (save.fallen.iter()).any(|power| power.country == rival && power.awake);
        return of(
            match awake {
                true => "errors.op.heaven.both_awake",
                false => "errors.op.heaven.machine",
            },
            rival,
        );
    }
    Ok(())
}
