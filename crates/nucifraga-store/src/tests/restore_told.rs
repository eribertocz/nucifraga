//! What is told when the disk refuses something once, in each call of each order of `restore` and of the start: the first row that
//! fits of the table of STO-4.11, worked out here from what a cut in the same call leaves.

use std::io::ErrorKind;
use std::mem::replace;
use std::path::{Component, Path};

use nucifraga_ports::StoredPath;

use super::forgetful::Fault;
use super::invented::{KEY, key, names_on};
use super::owned::{open_as, talk, written};
use super::restore::gone_on;
use super::state::{NEXT_YEAR, Place, outside};
use crate::layout::path;
use crate::{
    Damage, Disk, Kept, Moment, OpenFailure, Place as Into, RestoreFailure, RestoreOrder, Resumed,
    Unrestored, keep, restore, undo,
};

/// What is no longer needed and stayed there.
type Done = Result<Vec<StoredPath>, Unrestored>;

struct Case {
    what: &'static str,
    /// What there is before the order.
    begin: fn() -> Place,
    folder: &'static str,
    order: fn(&Place) -> Done,
    /// How the order says that it changed nothing.
    unbegun: Moment,
    /// Whether what had been cut is what the order asks for.
    is_own: bool,
}

fn restored(place: &Place, source: &str, into: Into) -> Done {
    let order = RestoreOrder {
        source: place.at(source),
        key: &key(KEY),
        place: into,
    };
    restore(&order, outside(place.disk.clone())).map(|it| it.left)
}

fn again(place: &Place, source: &str) -> Done {
    let path = place.at("storage");
    let kept = Kept::Stays;
    restored(place, source, Into::Storage { path, kept })
}

fn apart(place: &Place, source: &str) -> Done {
    restored(place, source, Into::Apart(place.at("apart")))
}

fn undone(place: &Place) -> Done {
    let undone = undo(place.at("storage"), &key(KEY), outside(place.disk.clone()));
    undone.map(|it| it.left)
}

fn accepted(place: &Place) -> Done {
    keep(place.at("storage"), outside(place.disk.clone())).map(|it| it.left)
}

/// As an order, to compare it in the same way.
fn started(place: &Place) -> Done {
    let path = place.at("storage");
    let opened = open_as(&path, place.disk.clone(), KEY, NEXT_YEAR);
    let told = |moment, inside| Unrestored {
        reason: RestoreFailure::Refused(moment, inside),
        is_resumed: Resumed::Nothing,
        left: Vec::new(),
    };
    match opened {
        Err(OpenFailure::RestoreCut(inside)) => Err(told(Moment::Cut, inside)),
        Err(OpenFailure::RestoreNotCertain(inside)) => Err(told(Moment::NotCertain, inside)),
        // What follows is not of the restore.
        _ => Ok(Vec::new()),
    }
}

/// One event more, so that what there is is none of the backups.
fn goes_on(place: &Place) {
    written(&place.open_at(NEXT_YEAR), "c1", 5, &talk(), "later still");
}

/// With two backups that are not the same, and a storage that is not one of them.
fn two_backups() -> Place {
    let place = gone_on();
    let made = place.back_up_on(place.disk.clone(), KEY, "other", Damage::Stops);
    assert!(made.is_ok());
    goes_on(&place);
    place
}

fn once_restored() -> Place {
    let place = two_backups();
    assert!(again(&place, "other").is_ok());
    goes_on(&place);
    place
}

/// Cut as soon as `complete` is there.
fn cut(whole: &Place, folder: &str, order: fn(&Place) -> Done) -> Place {
    for calls in 0.. {
        let place = whole.again();
        place.disk.put(Fault::Cut(calls));
        assert!(order(&place).is_err());
        place.disk.put(Fault::None);
        if complete(&place, folder).is_some() {
            return place;
        }
    }
    whole.again()
}

/// Of the restore that is half done.
fn complete(place: &Place, folder: &str) -> Option<Vec<u8>> {
    let mut paths = ["restoring", "replaced"]
        .map(|one| format!("{folder}/{one}/complete"))
        .into_iter();
    paths.find_map(|path| place.disk.read(&place.at(&path)).ok())
}

fn of_the_storage(
    what: &'static str,
    begin: fn() -> Place,
    order: fn(&Place) -> Done,
    is_own: bool,
) -> Case {
    Case {
        what,
        begin,
        folder: "storage",
        order,
        unbegun: Moment::NotRestored,
        is_own,
    }
}

fn of_apart(what: &'static str, begin: fn() -> Place, order: fn(&Place) -> Done) -> Case {
    Case {
        folder: "apart",
        ..of_the_storage(what, begin, order, true)
    }
}

fn of_an_acceptance(what: &'static str, begin: fn() -> Place) -> Case {
    Case {
        unbegun: Moment::NotAccepted,
        ..of_the_storage(what, begin, accepted, false)
    }
}

fn cut_restore() -> Place {
    cut(&two_backups(), "storage", first)
}

fn cut_undoing() -> Place {
    cut(&once_restored(), "storage", undone)
}

fn cut_apart() -> Place {
    cut(&two_backups(), "apart", first_apart)
}

fn first(place: &Place) -> Done {
    again(place, "backup")
}

fn first_apart(place: &Place) -> Done {
    apart(place, "backup")
}

/// What is told is the path that the disk refused, inside the folder, or the entry of the first level that holds it.
fn is_what_was_refused(refused: &Path, told: Option<&StoredPath>) -> bool {
    match told {
        // The folder itself.
        None => refused == Path::new(""),
        // It had not its name yet.
        Some(told) if told.as_str().ends_with("/complete") => {
            refused.parent() == Path::new(told.as_str()).parent()
        }
        Some(told) => refused.starts_with(told.as_str()),
    }
}

/// Which row fits.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Row {
    Told(Moment),
    Full,
    /// Nobody can take for good what is left, and the order goes on.
    Left,
}

/// Follows an order through its calls.
struct Followed<'a> {
    case: &'a Case,
    /// What `complete` said before the order.
    found: Option<Vec<u8>>,
    /// Whether nothing is left of what was found.
    is_clear: bool,
    /// Whether something of what was asked for was moved or deleted.
    has_begun: bool,
    /// Whether `complete` and `restoring` were there in the call before.
    had: [bool; 2],
}

impl<'a> Followed<'a> {
    fn new(case: &'a Case, whole: &Place) -> Self {
        let found = complete(whole, case.folder);
        Self {
            case,
            is_clear: found.is_none(),
            has_begun: found.is_some() && case.is_own,
            found,
            had: [false; 2],
        }
    }

    /// Before anybody knows whether something had been cut. A start says only that the storage does not open.
    fn row_before_looking(&self, reason: ErrorKind) -> Row {
        if self.case.what.starts_with("a start") {
            Row::Left
        } else if reason == ErrorKind::StorageFull {
            Row::Full
        } else {
            Row::Told(Moment::NotRestored)
        }
    }

    fn is_of_undoing(&self) -> bool {
        let found = self.found.as_deref();
        found.is_some_and(|found| found.starts_with(b"undo"))
    }

    /// `cut` is what a cut in this call leaves, and `refused` is what the disk refuses in it.
    fn row(&mut self, cut: &Place, refused: &Path, reason: ErrorKind) -> Row {
        let complete = complete(cut, self.case.folder);
        let is_there = complete.is_some();
        let is_restoring = cut.has(&format!("{}/restoring", self.case.folder));
        let [had_complete, had_restoring] = replace(&mut self.had, [is_there, is_restoring]);
        if is_there && complete == self.found {
            return Row::Told(Moment::Cut);
        }
        let has_just_gone = had_complete && !is_there;
        self.is_clear = self.is_clear || !has_just_gone && !had_restoring;
        let is_over = !self.is_clear || self.has_begun && !is_there;
        if is_over && !has_just_gone {
            return Row::Left;
        }
        self.has_begun = self.has_begun || is_there && is_an_entry(refused);
        let is_resumed = self.found.is_some();
        match self.case.unbegun {
            // What there is after an undoing keeps nothing.
            Moment::NotAccepted
                if is_resumed && (self.is_of_undoing() || cut.has("storage/replaced")) =>
            {
                Row::Told(Moment::NotBegun)
            }
            Moment::NotAccepted => {
                let names = names_on(&cut.disk, &cut.at("storage"));
                let is_unfinished = names.iter().any(|name| name.starts_with(".tmp-"));
                let is_certain = refused != Path::new("") || !is_unfinished;
                if !has_just_gone && !cut.has("storage/replaced") && is_certain {
                    Row::Left
                } else {
                    Row::Told(Moment::NotAccepted)
                }
            }
            _ if self.has_begun && is_there => Row::Told(Moment::Cut),
            _ if self.has_begun => Row::Told(Moment::NotCertain),
            _ if is_resumed => Row::Told(Moment::NotBegun),
            _ if !is_there && reason == ErrorKind::StorageFull => Row::Full,
            _ => Row::Told(Moment::NotRestored),
        }
    }

    /// Compares what was told with the row that fits, and what is told that has to be done with what it does.
    fn is_right(&self, row: Row, (whole, place): (&Place, &Place), done: &Done, refused: &Path) {
        let is_start = self.case.what.starts_with("a start");
        let when = format!(
            "{}, {}, {row:?}: {done:?}",
            self.case.what,
            refused.display()
        );
        let is_over = |reason: &RestoreFailure| {
            [RestoreFailure::NothingKept, RestoreFailure::NotEmpty].contains(reason)
        };
        match (row, done) {
            (Row::Told(moment), Err(told)) => {
                let RestoreFailure::Refused(reached, inside) = &told.reason else {
                    panic!("{when}");
                };
                assert_eq!(*reached, moment, "{when}");
                assert!(is_what_was_refused(refused, inside.as_ref()), "{when}");
            }
            (Row::Full, Err(told)) => assert_eq!(told.reason, RestoreFailure::Full, "{when}"),
            (Row::Left, Ok(left)) => {
                let is_said = self.has_begun || self.case.unbegun == Moment::NotAccepted;
                assert!(is_start || !is_said || left.len() == 1, "{when}");
            }
            (Row::Left, Err(told)) => assert!(is_over(&told.reason), "{when}"),
            _ => panic!("{when}"),
        }
        if let Err(told) = done {
            let is_cut = complete(place, self.case.folder);
            let is_resumed = self.found.is_some()
                && is_cut != self.found
                && (!self.case.is_own || told.reason == RestoreFailure::NotEmpty);
            assert_eq!(told.is_resumed == Resumed::Restore, is_resumed, "{when}");
            // What the earlier one left is said while it is there, or while that it is gone is not certain.
            let restoring = format!("{}/restoring", self.case.folder);
            let is_there = place.has(&restoring) && is_cut.is_none() && row != NOT_CERTAIN;
            let is_left = is_resumed && (is_there || row == Row::Left);
            let left: &[_] = if is_left { &[path("restoring")] } else { &[] };
            assert_eq!(told.left, left, "{when}");
        }
        if [Row::Full, Row::Told(Moment::NotRestored)].contains(&row) {
            let [now, before] = [place, whole].map(|place| place.state(self.case.folder));
            assert!(now == before, "{when}");
        }
        let again = (self.case.order)(place);
        assert!(
            again.is_ok() || again.is_err_and(|it| is_over(&it.reason)),
            "{when}"
        );
    }
}

/// Whether this is part of a state, which is moved or deleted, in its place or where it waits.
fn is_an_entry(refused: &Path) -> bool {
    let mut names = refused.components().filter_map(|one| match one {
        Component::Normal(name) => name.to_str(),
        _ => None,
    });
    let is_one = |name: Option<&str>| {
        name.is_some_and(|name| name != "complete" && !name.starts_with(".tmp-"))
    };
    match names.next() {
        Some("restoring") => is_one(names.next()),
        Some("replaced") => false,
        first => is_one(first),
    }
}

/// Which rows these cases go through.
fn rows(cases: impl IntoIterator<Item = Case>) -> Vec<Row> {
    let mut rows = Vec::new();
    for case in cases {
        let whole = (case.begin)();
        for reason in [ErrorKind::Other, ErrorKind::StorageFull] {
            let mut followed = Followed::new(&case, &whole);
            for calls in 0.. {
                let [cut, place] = [whole.again(), whole.again()];
                cut.disk.put(Fault::Cut(calls));
                drop((case.order)(&cut));
                cut.disk.put(Fault::None);
                place.disk.put(Fault::Once(calls, reason));
                let done = (case.order)(&place);
                let Some(refused) = place.disk.refused() else {
                    assert!(calls > 5, "{}", case.what);
                    break;
                };
                let (refused, row) = match refused.strip_prefix(place.at(case.folder)) {
                    Ok(refused) => (refused, followed.row(&cut, refused, reason)),
                    // The folder is not looked at yet.
                    Err(_) => (Path::new(""), followed.row_before_looking(reason)),
                };
                followed.is_right(row, (&whole, &place), &done, refused);
                if !rows.contains(&row) {
                    rows.push(row);
                }
            }
        }
    }
    rows.sort_unstable_by_key(|row| format!("{row:?}"));
    rows
}

const CUT: Row = Row::Told(Moment::Cut);
const NOT_ACCEPTED: Row = Row::Told(Moment::NotAccepted);
const NOT_BEGUN: Row = Row::Told(Moment::NotBegun);
const NOT_CERTAIN: Row = Row::Told(Moment::NotCertain);
const NOT_RESTORED: Row = Row::Told(Moment::NotRestored);

#[test]
fn sto_4_11_what_is_told_of_a_restore_is_the_moment_that_it_had_reached() {
    let cases = [
        of_the_storage("a restore", two_backups, first, true),
        of_the_storage("another one", once_restored, first, true),
        of_the_storage("the same one that was cut", cut_restore, first, true),
    ];
    let expected = [Row::Full, Row::Left, CUT, NOT_CERTAIN, NOT_RESTORED];
    assert_eq!(rows(cases), expected);
}

#[test]
fn sto_4_11_what_is_told_of_one_apart_is_the_moment_that_it_had_reached() {
    let cases = [
        of_apart("one apart", two_backups, first_apart),
        of_apart("one apart that was cut", cut_apart, first_apart),
        of_apart("one apart over another that was cut", cut_apart, |place| {
            apart(place, "other")
        }),
    ];
    let expected = [Row::Full, Row::Left, CUT, NOT_CERTAIN, NOT_RESTORED];
    assert_eq!(rows(cases), expected);
}

#[test]
fn sto_4_11_what_is_told_after_ending_another_one_is_that_nothing_else_began() {
    let cases = [
        of_the_storage(
            "one over another",
            cut_restore,
            |place| again(place, "other"),
            false,
        ),
        of_the_storage("one over an undoing", cut_undoing, first, false),
        of_the_storage("an undoing over a restore", cut_restore, undone, false),
    ];
    let expected = [
        Row::Full,
        Row::Left,
        CUT,
        NOT_BEGUN,
        NOT_CERTAIN,
        NOT_RESTORED,
    ];
    assert_eq!(rows(cases), expected);
}

#[test]
fn sto_4_11_what_is_told_of_an_undoing_or_of_an_acceptance_is_the_moment_that_it_had_reached() {
    let undoings = [
        of_the_storage("an undoing", once_restored, undone, true),
        of_the_storage("an undoing that was cut", cut_undoing, undone, true),
    ];
    let expected = [Row::Full, Row::Left, CUT, NOT_CERTAIN, NOT_RESTORED];
    assert_eq!(rows(undoings), expected);
    let acceptances = [
        of_an_acceptance("an acceptance", once_restored),
        of_an_acceptance("an acceptance over a restore", cut_restore),
        of_an_acceptance("an acceptance over an undoing", cut_undoing),
    ];
    assert_eq!(rows(acceptances), [Row::Left, CUT, NOT_ACCEPTED, NOT_BEGUN]);
}

#[test]
fn sto_4_11_what_a_start_tells_of_a_restore_that_was_cut_is_the_moment_that_it_had_reached() {
    let cases = [
        of_the_storage("a start", cut_restore, started, true),
        of_the_storage("a start after an undoing", cut_undoing, started, true),
    ];
    assert_eq!(rows(cases), [Row::Left, CUT, NOT_CERTAIN]);
}

/// The disk refuses once to delete what an earlier restore left, and later everything: what was deleted since is not told as left.
#[test]
fn sto_4_11_what_an_earlier_restore_left_is_not_told_once_it_is_deleted() {
    let whole = cut_restore();
    let order = |place: &Place| again(place, "other");
    let is_left = |calls: &usize| {
        let place = whole.again();
        place.disk.put(Fault::Once(*calls, ErrorKind::Other));
        order(&place).is_ok()
    };
    let calls = (0..).find(is_left).unwrap();
    let mut told = [0; 2];
    for more in 0.. {
        let place = whole.again();
        place.disk.put(Fault::OnceAndCut(calls, more));
        let Err(unrestored) = order(&place) else {
            break;
        };
        let RestoreFailure::Refused(_, Some(inside)) = &unrestored.reason else {
            continue;
        };
        // Whoever deletes what is left tells the folder, and whoever fills it again what is inside.
        if inside.as_str().starts_with("restoring/") {
            assert_eq!(unrestored.left, [], "{more} calls more");
            told[0] += 1;
        } else if !unrestored.left.is_empty() {
            told[1] += 1;
        }
    }
    assert!(told[0] > 5 && told[1] > 0, "{told:?}");
}

/// After an acceptance that was not confirmed, whoever repeats it believes that what there was is gone for ever.
#[test]
fn sto_4_11_that_nothing_is_kept_is_told_only_once_it_is_on_disk() {
    let place = once_restored();
    assert_eq!(accepted(&place), Ok(Vec::new()));
    for (order, moment) in [
        (accepted as fn(&Place) -> Done, Moment::NotAccepted),
        (undone, Moment::NotRestored),
    ] {
        place.disk.put(Fault::Once(0, ErrorKind::Other));
        let told = order(&place).map_err(|it| it.reason);
        assert_eq!(told, Err(RestoreFailure::Refused(moment, None)));
        let told = order(&place).map_err(|it| it.reason);
        assert_eq!(told, Err(RestoreFailure::NothingKept));
    }
}

/// Something else in the place of `replaced` does not pass, so nobody is told to repeat the order for ever (STO-4.13).
#[test]
fn sto_4_13_what_is_no_folder_in_the_place_of_what_is_kept_is_damage_for_every_order() {
    let damaged = || RestoreFailure::Storage(OpenFailure::LeftByRestore(path("replaced")));
    let in_the_way = || RestoreFailure::Storage(OpenFailure::InTheWay(path("replaced")));
    let reason = |done: Done| done.map_err(|it| it.reason);
    let place = two_backups();
    place.write("storage/replaced", "of somebody");
    let before = place.state("storage");
    for order in [first as fn(&Place) -> Done, undone, accepted] {
        assert_eq!(reason(order(&place)), Err(in_the_way()));
        assert!(place.state("storage") == before);
    }
    // Also in the middle of a restore, and then the start says the same.
    let place = cut_restore();
    place.write("storage/replaced", "of somebody");
    assert_eq!(reason(first(&place)), Err(damaged()));
    let opened = open_as(&place.at("storage"), place.disk.clone(), KEY, NEXT_YEAR);
    let expected = OpenFailure::LeftByRestore(path("replaced"));
    assert_eq!(opened.map(drop).err(), Some(expected));
}

/// The lock of whoever copies, which the start needs to end a restore.
#[test]
fn sto_4_11_a_start_without_the_lock_of_the_copies_says_which_file_it_is() {
    let place = cut_restore();
    let open = |place: &Place| {
        let opened = open_as(&place.at("storage"), place.disk.clone(), KEY, NEXT_YEAR);
        opened.map(drop)
    };
    // One of its looks at the disk is that at this file.
    let refused = Err(OpenFailure::RestoreCut(Some(path("copying"))));
    let found = (0..60).any(|looks| {
        let place = place.again();
        place.disk.put(Fault::BlindOnce(looks));
        open(&place) == refused
    });
    assert!(found);
    let strange = place.again();
    strange.write("storage/copying/a", "of somebody");
    let damaged = OpenFailure::Damaged(path("copying"));
    assert_eq!(open(&strange), Err(damaged.clone()));
    let restored = first(&strange).map_err(|it| it.reason);
    assert_eq!(restored, Err(RestoreFailure::Storage(damaged)));
    assert_eq!(open(&place), Ok(()));
}

/// Somebody may have left many files in the first level: with each name looked for among all, a restore would never end.
#[test]
fn sto_4_11_many_names_in_complete_are_looked_for_in_little_time() {
    use std::sync::mpsc::channel;
    use std::time::Duration;

    use crate::complete::{Complete, Entry, Way};
    let entries = |from: usize, to: usize| -> Vec<Entry> {
        let names = (from..to).map(|number| format!("of-somebody-{number}"));
        let entry = |written: String| Entry {
            name: written.clone().into(),
            written,
        };
        names.map(entry).collect()
    };
    let (tell, told) = channel();
    std::thread::spawn(move || {
        let complete = Complete {
            way: Way::Undo,
            backup: None,
            entries: entries(0, 200_000)
                .into_iter()
                .map(|it| it.written)
                .collect(),
        };
        let [all, first, last] =
            [(0, 200_000), (0, 100_000), (100_000, 200_000)].map(|(from, to)| entries(from, to));
        let is_right = complete.are_all_in(&all)
            && !complete.are_all_in(&first)
            && complete.not_in_one(&first, &last).is_none()
            && complete.not_in_one(&all, &last) == Some("of-somebody-100000")
            && complete.unnamed(&all).is_none()
            && complete.of_these(&last).count() == last.len();
        tell.send(is_right)
    });
    assert_eq!(told.recv_timeout(Duration::from_secs(20)), Ok(true));
}
