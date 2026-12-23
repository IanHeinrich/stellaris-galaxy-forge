//! What the server keeps in memory: tickets, who asked for how many, and the totals. Everything
//! here is behind one lock that is never held over I/O.

use std::collections::{BTreeMap, HashMap, VecDeque};
use std::net::IpAddr;

use crate::clock::{DAY, HOUR};
use crate::config::{Limits, TRIES_PER_CHECK, TRIES_PER_FILE};
use crate::refusal::Refusal;
use crate::store::{Folder, Kind, Survey};

/// Who is asking, an IPv6 one by its /64.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Connection {
    V4([u8; 4]),
    V6([u8; 8]),
    /// Without an address, which only the development setting allows.
    Unnamed,
}

impl From<IpAddr> for Connection {
    fn from(address: IpAddr) -> Self {
        match address.to_canonical() {
            IpAddr::V4(address) => Self::V4(address.octets()),
            IpAddr::V6(address) => {
                let mut network = [0; 8];
                network.copy_from_slice(&address.octets()[..8]);
                Self::V6(network)
            }
        }
    }
}

impl Connection {
    /// The widest range one line may own. Providers give a home a whole /56 or /48, so by the /64
    /// alone one IPv6 line could pass for hundreds. Only the counts of reports use the /64.
    fn network(self) -> Self {
        match self {
            Self::V6([a, b, c, d, e, f, ..]) => Self::V6([a, b, c, d, e, f, 0, 0]),
            Self::V4(_) | Self::Unnamed => self,
        }
    }

    fn is_v6(self) -> bool {
        matches!(self, Self::V6(_))
    }
}

struct Ticket {
    expires: u64,
    check: Check,
    stage: Stage,
}

#[derive(Clone, Copy)]
enum Check {
    Passed,
    Waiting { tries: u32 },
}

enum Stage {
    Unused,
    Writing,
    Filed(Filed),
}

struct Filed {
    folder: Folder,
    closed: bool,
    slots: [Slot; Kind::ALL.len()],
    /// Of every file, those still arriving included.
    bytes: u64,
}

#[derive(Clone, Copy)]
enum Slot {
    Empty { tries: u32 },
    Receiving { tries: u32 },
    Stored,
}

/// The file bytes a network has sent, kept or not, in the day that starts with its first one.
struct Sent {
    since: u64,
    bytes: u64,
}

struct Totals {
    day: u64,
    reports_today: u64,
    bytes_today: u64,
    held_bytes: u64,
}

/// A report whose issue isn't made yet.
struct Pending {
    due: u64,
    waiting_since: u64,
    failures: u32,
    uploads: u32,
}

/// The bytes one upload has been counted for, so that a failed one can give them back.
pub struct Charge {
    from: Connection,
    bytes: u64,
    day: u64,
    bytes_that_day: u64,
}

impl Charge {
    pub fn new(from: Connection) -> Self {
        Self {
            from,
            bytes: 0,
            day: 0,
            bytes_that_day: 0,
        }
    }
}

pub enum Begin {
    Write,
    /// The answer to an earlier report with this ticket was lost.
    Already(Folder),
}

pub enum CheckTry {
    Verify,
    Passed,
    TooMany,
}

pub struct State {
    limits: Limits,
    tickets: HashMap<String, Ticket>,
    asked: HashMap<Connection, VecDeque<u64>>,
    reported: HashMap<Connection, VecDeque<u64>>,
    network_reported: HashMap<Connection, VecDeque<u64>>,
    all_reported: VecDeque<u64>,
    requests: HashMap<Connection, usize>,
    sent: HashMap<Connection, Sent>,
    uploading: Vec<Connection>,
    totals: Totals,
    pending: BTreeMap<Folder, Pending>,
}

impl State {
    pub fn new(limits: Limits, now: u64, survey: Survey) -> Self {
        let without_issue = survey.without_issue.into_iter();
        let pending = without_issue.map(|(folder, received)| {
            let pending = Pending {
                due: now,
                waiting_since: received,
                failures: 0,
                uploads: 0,
            };
            (folder, pending)
        });
        Self {
            limits,
            tickets: HashMap::new(),
            asked: HashMap::new(),
            reported: HashMap::new(),
            network_reported: HashMap::new(),
            all_reported: VecDeque::new(),
            requests: HashMap::new(),
            sent: HashMap::new(),
            uploading: Vec::new(),
            totals: Totals {
                day: now / DAY,
                reports_today: survey.reports_today,
                bytes_today: survey.bytes_today,
                held_bytes: survey.held_bytes,
            },
            pending: pending.collect(),
        }
    }

    /// Counts a request in. Must be followed by [`Self::end_request`].
    pub fn begin_request(&mut self, from: Connection) -> Result<(), Refusal> {
        let open = self.requests.entry(from.network()).or_default();
        if *open >= self.limits.requests_per_connection {
            return Err(Refusal::Busy { retry_after: 5 });
        }
        *open += 1;
        Ok(())
    }

    pub fn end_request(&mut self, from: Connection) {
        if let Some(open) = self.requests.get_mut(&from.network()) {
            *open -= 1;
            if *open == 0 {
                self.requests.remove(&from.network());
            }
        }
    }

    pub fn add_ticket(
        &mut self,
        id: String,
        from: Connection,
        now: u64,
        needs_check: bool,
    ) -> Result<(), Refusal> {
        self.report_allowed(from, now)?;
        if let Some(asked) = self.asked.get(&from.network()) {
            within(asked, now, HOUR, self.limits.tickets_per_hour)
                .map_err(|retry_after| Refusal::TooManyRequests { retry_after })?;
        }
        if self.tickets.len().max(self.asked.len()) >= self.limits.open_tickets {
            self.sweep(now);
            if self.tickets.len().max(self.asked.len()) >= self.limits.open_tickets {
                return Err(Refusal::Busy { retry_after: 60 });
            }
        }
        record(self.asked.entry(from.network()).or_default(), now, HOUR);
        let ticket = Ticket {
            expires: now + self.limits.ticket_life,
            check: match needs_check {
                true => Check::Waiting { tries: 0 },
                false => Check::Passed,
            },
            stage: Stage::Unused,
        };
        self.tickets.insert(id, ticket);
        Ok(())
    }

    fn report_allowed(&mut self, from: Connection, now: u64) -> Result<(), Refusal> {
        let own = |retry_after| Refusal::TooManyRequests { retry_after };
        if let Some(reported) = self.reported.get(&from) {
            within(reported, now, HOUR, self.limits.reports_per_hour).map_err(own)?;
            within(reported, now, DAY, self.limits.reports_per_day).map_err(own)?;
        }
        if let Some(reported) = self.network_reported.get(&from.network()) {
            within(reported, now, DAY, self.limits.network_reports_per_day).map_err(own)?;
        }
        let per_hour = self.limits.total_reports_per_hour;
        within(&self.all_reported, now, HOUR, per_hour)
            .map_err(|retry_after| Refusal::TooManyThisHour { retry_after })?;
        if self.totals(now).reports_today >= self.limits.total_reports_per_day {
            return Err(Refusal::TooManyToday {
                retry_after: until_tomorrow(now),
            });
        }
        Ok(())
    }

    fn ticket(&mut self, id: &str, now: u64) -> Result<&mut Ticket, Refusal> {
        self.tickets
            .get_mut(id)
            .filter(|ticket| ticket.expires > now)
            .ok_or(Refusal::Ticket)
    }

    pub fn is_ready(&mut self, id: &str, now: u64) -> Result<bool, Refusal> {
        Ok(matches!(self.ticket(id, now)?.check, Check::Passed))
    }

    pub fn try_check(&mut self, id: &str, now: u64) -> Result<CheckTry, Refusal> {
        Ok(match &mut self.ticket(id, now)?.check {
            Check::Passed => CheckTry::Passed,
            Check::Waiting { tries } if *tries >= TRIES_PER_CHECK => CheckTry::TooMany,
            Check::Waiting { tries } => {
                *tries += 1;
                CheckTry::Verify
            }
        })
    }

    pub fn pass_check(&mut self, id: &str, now: u64) -> Result<(), Refusal> {
        self.ticket(id, now)?.check = Check::Passed;
        Ok(())
    }

    /// Takes the ticket's one report. [`Begin::Write`] must be followed by [`Self::end_report`].
    pub fn begin_report(&mut self, id: &str, from: Connection, now: u64) -> Result<Begin, Refusal> {
        let ticket = self.ticket(id, now)?;
        match &ticket.stage {
            Stage::Filed(filed) => return Ok(Begin::Already(filed.folder.clone())),
            Stage::Writing => return Err(Refusal::Busy { retry_after: 1 }),
            Stage::Unused => {}
        }
        if !matches!(ticket.check, Check::Passed) {
            return Err(Refusal::CheckNeeded);
        }
        self.report_allowed(from, now)?;
        self.ticket(id, now)?.stage = Stage::Writing;
        record(self.reported.entry(from).or_default(), now, DAY);
        if from.is_v6() {
            let network = self.network_reported.entry(from.network());
            record(network.or_default(), now, DAY);
        }
        record(&mut self.all_reported, now, HOUR);
        self.totals(now).reports_today += 1;
        Ok(Begin::Write)
    }

    pub fn end_report(&mut self, id: &str, from: Connection, now: u64, folder: Option<Folder>) {
        let Some(folder) = folder else {
            if let Some(reported) = self.reported.get_mut(&from) {
                reported.pop_back();
            }
            if let Some(reported) = self.network_reported.get_mut(&from.network()) {
                reported.pop_back();
            }
            self.all_reported.pop_back();
            if self.totals.day == now / DAY {
                self.totals.reports_today = self.totals.reports_today.saturating_sub(1);
            }
            if let Some(ticket) = self.tickets.get_mut(id) {
                ticket.stage = Stage::Unused;
            }
            return;
        };
        let mut due = now;
        if let Some(ticket) = self.tickets.get_mut(id) {
            due = ticket.expires;
            ticket.stage = Stage::Filed(Filed {
                folder: folder.clone(),
                closed: false,
                slots: [Slot::Empty { tries: 0 }; Kind::ALL.len()],
                bytes: 0,
            });
        }
        let pending = Pending {
            due,
            waiting_since: due,
            failures: 0,
            uploads: 0,
        };
        self.pending.insert(folder, pending);
    }

    pub fn close_report(&mut self, id: &str, now: u64) -> Result<(), Refusal> {
        let Stage::Filed(filed) = &mut self.ticket(id, now)?.stage else {
            return Err(Refusal::NoReport);
        };
        if filed.closed {
            return Ok(());
        }
        filed.closed = true;
        let folder = filed.folder.clone();
        if let Some(pending) = self.pending.get_mut(&folder) {
            pending.due = now;
            pending.waiting_since = now;
        }
        Ok(())
    }

    /// Must be followed by [`Self::end_upload`].
    pub fn begin_upload(
        &mut self,
        id: &str,
        kind: Kind,
        from: Connection,
        now: u64,
    ) -> Result<Folder, Refusal> {
        let uploads = self.uploading.len();
        let own_uploads = self
            .uploading
            .iter()
            .filter(|&&other| other == from.network());
        let busy = uploads >= self.limits.uploads
            || own_uploads.count() >= self.limits.uploads_per_connection;

        let Stage::Filed(filed) = &mut self.ticket(id, now)?.stage else {
            return Err(Refusal::NoReport);
        };
        if filed.closed {
            return Err(Refusal::ReportClosed);
        }
        let slot = &mut filed.slots[kind as usize];
        let tries = match *slot {
            Slot::Stored => return Err(Refusal::AlreadySent),
            Slot::Empty { tries } if tries >= TRIES_PER_FILE => return Err(Refusal::TooManyTries),
            Slot::Receiving { .. } => return Err(Refusal::Busy { retry_after: 5 }),
            Slot::Empty { .. } if busy => return Err(Refusal::Busy { retry_after: 10 }),
            Slot::Empty { tries } => tries + 1,
        };
        *slot = Slot::Receiving { tries };
        let folder = filed.folder.clone();
        if let Some(pending) = self.pending.get_mut(&folder) {
            pending.uploads += 1;
        }
        self.uploading.push(from.network());
        Ok(folder)
    }

    /// Whether `more` bytes may join the ones already charged. `disk` is the free space above the
    /// margin.
    pub fn fits(
        &mut self,
        id: &str,
        kind: Kind,
        charge: &Charge,
        more: u64,
        now: u64,
        disk: u64,
    ) -> Result<(), Refusal> {
        // An upload that outlives its ticket goes on, so this doesn't look at the expiry.
        let Some(Stage::Filed(filed)) = self.tickets.get(id).map(|ticket| &ticket.stage) else {
            return Err(Refusal::Ticket);
        };
        let over_kind = kind.is_log() && charge.bytes.saturating_add(more) > self.limits.log_bytes;
        if over_kind || filed.bytes.saturating_add(more) > self.limits.report_file_bytes {
            return Err(Refusal::FileTooLarge);
        }
        let known = self.sent.contains_key(&charge.from.network());
        if !known && self.sent.len() >= self.limits.open_tickets {
            return Err(Refusal::Busy { retry_after: 60 });
        }
        let budget = self.budget(charge.from, now);
        if more > budget.left {
            return Err(Refusal::FilesFull {
                retry_after: budget.renewed_in,
            });
        }
        if more > self.room_today(now) {
            return Err(Refusal::FilesFull {
                retry_after: until_tomorrow(now),
            });
        }
        if more > self.room_held().min(disk) {
            return Err(Refusal::FilesFull { retry_after: HOUR });
        }
        Ok(())
    }

    /// Counts `more` bytes before they are written, so parallel uploads can't pass a limit.
    pub fn charge(
        &mut self,
        id: &str,
        kind: Kind,
        charge: &mut Charge,
        more: u64,
        now: u64,
        disk: u64,
    ) -> Result<(), Refusal> {
        self.fits(id, kind, charge, more, now, disk)?;
        if let Some(filed) = self.filed(id) {
            filed.bytes += more;
        }
        let first = || Sent {
            since: now,
            bytes: 0,
        };
        let sent = self.sent.entry(charge.from.network()).or_insert_with(first);
        if sent.since + DAY <= now {
            *sent = first();
        }
        // Never given back, so sending files that fail doesn't go on for free.
        sent.bytes += more;
        let totals = self.totals(now);
        totals.bytes_today += more;
        totals.held_bytes += more;
        if charge.day != totals.day {
            charge.day = totals.day;
            charge.bytes_that_day = 0;
        }
        charge.bytes += more;
        charge.bytes_that_day += more;
        Ok(())
    }

    pub fn end_upload(
        &mut self,
        id: &str,
        kind: Kind,
        folder: &Folder,
        charge: &Charge,
        stored: bool,
    ) {
        let mut uploading = self.uploading.iter();
        if let Some(at) = uploading.position(|&other| other == charge.from.network()) {
            self.uploading.swap_remove(at);
        }
        if let Some(pending) = self.pending.get_mut(folder) {
            pending.uploads -= 1;
        }
        if !stored {
            self.totals.held_bytes = self.totals.held_bytes.saturating_sub(charge.bytes);
            if self.totals.day == charge.day {
                let today = self.totals.bytes_today;
                self.totals.bytes_today = today.saturating_sub(charge.bytes_that_day);
            }
        }
        if let Some(filed) = self.filed(id) {
            let slot = &mut filed.slots[kind as usize];
            match *slot {
                Slot::Receiving { .. } if stored => *slot = Slot::Stored,
                Slot::Receiving { tries } => {
                    *slot = Slot::Empty { tries };
                    filed.bytes -= charge.bytes;
                }
                Slot::Empty { .. } | Slot::Stored => {}
            }
        }
    }

    fn filed(&mut self, id: &str) -> Option<&mut Filed> {
        match &mut self.tickets.get_mut(id)?.stage {
            Stage::Filed(filed) => Some(filed),
            Stage::Unused | Stage::Writing => None,
        }
    }

    /// The most bytes of files a report started now could send.
    pub fn file_room(&mut self, from: Connection, now: u64, disk: u64) -> u64 {
        self.limits
            .report_file_bytes
            .min(self.budget(from, now).left)
            .min(self.room_today(now))
            .min(self.room_held())
            .min(disk)
    }

    fn budget(&self, from: Connection, now: u64) -> Budget {
        let limit = self.limits.file_bytes_per_day;
        match self.sent.get(&from.network()) {
            Some(sent) if sent.since + DAY > now => Budget {
                left: limit.saturating_sub(sent.bytes),
                renewed_in: sent.since + DAY - now,
            },
            _ => Budget {
                left: limit,
                renewed_in: DAY,
            },
        }
    }

    fn room_today(&mut self, now: u64) -> u64 {
        let limit = self.limits.total_file_bytes_per_day;
        limit.saturating_sub(self.totals(now).bytes_today)
    }

    pub fn held_percent(&self) -> u64 {
        let used = u128::from(self.totals.held_bytes) * 100;
        (used / u128::from(self.limits.held_file_bytes.max(1))) as u64
    }

    fn room_held(&self) -> u64 {
        self.limits
            .held_file_bytes
            .saturating_sub(self.totals.held_bytes)
    }

    /// Starts a new day's counts, but never goes back to an earlier day: a slow request can still
    /// carry a time from before midnight.
    fn totals(&mut self, now: u64) -> &mut Totals {
        let day = now / DAY;
        if day > self.totals.day {
            self.totals.day = day;
            self.totals.reports_today = 0;
            self.totals.bytes_today = 0;
        }
        &mut self.totals
    }

    /// The next report to make an issue of, those that never failed first. One whose files are
    /// still arriving waits for them.
    pub fn next_due(&self, now: u64) -> Option<Folder> {
        self.pending
            .iter()
            .filter(|(_, pending)| pending.uploads == 0 && pending.due <= now)
            .min_by_key(|(_, pending)| pending.failures)
            .map(|(folder, _)| folder.clone())
    }

    /// The report that has waited longest for its issue, since when, and how many wait.
    pub fn longest_waiting(&self) -> Option<(Folder, u64, usize)> {
        self.pending
            .iter()
            .min_by_key(|(_, pending)| pending.waiting_since)
            .map(|(folder, pending)| (folder.clone(), pending.waiting_since, self.pending.len()))
    }

    pub fn issue_done(&mut self, folder: &Folder) {
        self.pending.remove(folder);
    }

    /// Lets the others go first next time.
    pub fn issue_failed(&mut self, folder: &Folder) {
        if let Some(pending) = self.pending.get_mut(folder) {
            pending.failures += 1;
        }
    }

    /// Something is wrong with this report, so only this one waits.
    pub fn issue_refused(&mut self, folder: &Folder, now: u64) {
        if let Some(pending) = self.pending.get_mut(folder) {
            pending.due = now + back_off(pending.failures);
            pending.failures += 1;
        }
    }

    pub fn deleted(&mut self, folder: &Folder, bytes: u64) {
        self.pending.remove(folder);
        self.totals.held_bytes = self.totals.held_bytes.saturating_sub(bytes);
    }

    /// Forgets what no longer counts.
    pub fn sweep(&mut self, now: u64) {
        self.tickets.retain(|_, ticket| {
            let receiving = matches!(&ticket.stage, Stage::Filed(filed)
                if filed.slots.iter().any(|slot| matches!(slot, Slot::Receiving { .. })));
            ticket.expires > now || receiving
        });
        forget(&mut self.asked, now, HOUR);
        forget(&mut self.reported, now, DAY);
        forget(&mut self.network_reported, now, DAY);
        self.sent.retain(|_, sent| sent.since + DAY > now);
    }
}

struct Budget {
    left: u64,
    renewed_in: u64,
}

/// 30 seconds after the first failure and twice as long after each further one, up to an hour.
pub fn back_off(failures: u32) -> u64 {
    (30 << failures.min(7)).min(HOUR)
}

fn until_tomorrow(now: u64) -> u64 {
    DAY - now % DAY
}

/// Fails when `times` already has `limit` entries in the last `span`, with the seconds until the
/// one in the way leaves.
fn within(times: &VecDeque<u64>, now: u64, span: u64, limit: usize) -> Result<(), u64> {
    let recent = times.iter().filter(|&&time| time + span > now).count();
    if recent < limit {
        return Ok(());
    }
    let in_the_way = times[times.len() - limit];
    Err(in_the_way + span - now)
}

fn record(times: &mut VecDeque<u64>, now: u64, span: u64) {
    times.retain(|&time| time + span > now);
    times.push_back(now);
}

fn forget(map: &mut HashMap<Connection, VecDeque<u64>>, now: u64, span: u64) {
    map.retain(|_, times| {
        times.retain(|&time| time + span > now);
        !times.is_empty()
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    const ME: Connection = Connection::Unnamed;

    /// Needs a report that is still being written at midnight, which HTTP can't hold up.
    #[test]
    fn a_report_that_fails_after_midnight_leaves_the_new_day_alone() {
        let before = 10 * DAY - 1;
        let after = 10 * DAY;
        let mut state = State::new(Limits::default(), before, Survey::default());
        let folder = Folder::parse("1970-01-10-GF-ACDEFG").unwrap();
        for id in ["late", "good"] {
            state.add_ticket(id.into(), ME, before, false).unwrap();
        }
        state.begin_report("late", ME, before).unwrap();

        state.begin_report("good", ME, after).unwrap();
        state.end_report("good", ME, after, Some(folder.clone()));
        state.begin_upload("good", Kind::Log, ME, after).unwrap();
        let mut charge = Charge::new(ME);
        state
            .charge("good", Kind::Log, &mut charge, 100, after, u64::MAX)
            .unwrap();

        state.end_report("late", ME, before, None);
        state.file_room(ME, before, u64::MAX);
        assert_eq!(state.totals(after).reports_today, 1);
        assert_eq!(state.totals(after).bytes_today, 100);

        state.end_upload("good", Kind::Log, &folder, &charge, false);
        assert_eq!(state.totals(after).bytes_today, 0);
        assert_eq!(state.totals.held_bytes, 0);
    }
}
