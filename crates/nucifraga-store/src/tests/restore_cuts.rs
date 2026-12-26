//! A restore, its undoing and the start that ends them, cut after each call (STO-4.10, STO-4.11): the program goes through the
//! states of the model and no other one, and there is always one state, whole.

use std::path::PathBuf;
use std::sync::Arc;

use nucifraga_ports::Owner;

use super::forgetful::{Fault, ForgetfulDisk, Left};
use super::invented::{KEY, Scratch, key, paths_on};
use super::owned::{ana, open_as, written};
use super::restore_model::{Entries, Model, Shown, State, entries, is_tidy, shown, without_format};
use super::state::{NEXT_YEAR, Place, outside, state_on};
use crate::{
    Damage, Disk, Kept, OpenFailure, Place as Into, RestoreFailure, RestoreOrder, Restored,
    back_up, restore, undo,
};

const OLD: usize = 0;
const NEW: usize = 1;
const THIRD: usize = 2;

/// Three storages with their backups. One may lack the folders of streams and blobs, as a storage where nobody wrote.
struct Three {
    /// What there is before anything: the first storage in its place, with `lost+found`, and the backups of the others.
    before: ForgetfulDisk,
    states: Vec<State>,
    scratch: Arc<Scratch>,
}

impl Three {
    fn new(lacks: [bool; 3]) -> Self {
        let place = Place::empty();
        let mut states = Vec::new();
        for (number, lacks) in lacks.into_iter().enumerate() {
            let path = place.at(["storage", "new", "third"][number]);
            std::fs::create_dir_all(&path).unwrap();
            let opened = open_as(&path, place.disk.clone(), KEY, NEXT_YEAR);
            let store = opened.unwrap().directory;
            if !lacks {
                let owner = Owner::Person(ana(None));
                written(&store, "words", 0, &owner, &format!("{number}"));
                super::owned::kept(&store, "words", &owner);
            }
            drop(store);
            let order = crate::BackupOrder {
                storage: path.clone(),
                key: &key(KEY),
                destination: place.at(&format!("backup-{number}")),
                damage: Damage::Stops,
            };
            assert!(back_up(&order, outside(place.disk.clone())).is_ok());
            states.push(state_on(&place.disk, &path));
        }
        place.write("storage/lost+found/a", "of the system");
        Self {
            before: place.disk,
            states,
            scratch: place.scratch,
        }
    }

    /// The same disk, all of it flushed, as it was at the beginning.
    fn disk(&self) -> ForgetfulDisk {
        self.before.after_a_cut(Left::Everything)
    }

    fn at(&self, path: &str) -> PathBuf {
        self.scratch.path().join(path)
    }

    fn restore(
        &self,
        disk: &ForgetfulDisk,
        backup: usize,
        kept: Kept,
    ) -> Result<Restored, RestoreFailure> {
        self.restore_in(
            disk,
            backup,
            Into::Storage {
                path: self.at("storage"),
                kept,
            },
        )
    }

    fn restore_in(
        &self,
        disk: &ForgetfulDisk,
        backup: usize,
        place: Into,
    ) -> Result<Restored, RestoreFailure> {
        let order = RestoreOrder {
            source: self.at(&format!("backup-{backup}")),
            key: &key(KEY),
            place,
        };
        restore(&order, outside(disk.clone())).map_err(|it| it.reason)
    }

    fn undo(&self, disk: &ForgetfulDisk) -> Result<(), RestoreFailure> {
        let undone = undo(self.at("storage"), &key(KEY), outside(disk.clone()));
        undone.map(drop).map_err(|it| it.reason)
    }

    fn start(&self, disk: &ForgetfulDisk) -> Result<(), OpenFailure> {
        self.start_in(disk, "storage")
    }

    fn start_in(&self, disk: &ForgetfulDisk, folder: &str) -> Result<(), OpenFailure> {
        let opened = open_as(&self.at(folder), disk.clone(), KEY, NEXT_YEAR)?;
        assert_eq!(opened.closed, []);
        Ok(())
    }

    fn entries(&self, state: usize) -> Entries {
        let names = self.states[state]
            .keys()
            .map(|path| path.split('/').next().unwrap().to_owned());
        names.map(|name| (name, state)).collect()
    }

    fn shown(&self, disk: &ForgetfulDisk) -> Option<Shown> {
        shown(disk, &self.at("storage"), &self.states).map(without_format)
    }

    /// Of which state is all that there is in a folder.
    fn state(&self, disk: &ForgetfulDisk, folder: &str, when: &str) -> usize {
        let there = state_on(disk, &self.at(folder));
        let found = self.states.iter().position(|state| *state == there);
        found.unwrap_or_else(|| panic!("{when}: a mixture: {:?}", there.keys()))
    }

    /// What there is once it started: one whole state, and what was kept is always the first one.
    fn whole(&self, disk: &ForgetfulDisk, when: &str) -> usize {
        self.start(disk)
            .unwrap_or_else(|failure| panic!("{when}: {failure:?}"));
        let storage = self.at("storage");
        assert!(
            is_tidy(disk, &storage),
            "{when}: {:?}",
            paths_on(disk, &storage)
        );
        assert!(
            disk.look(&self.at("storage/lost+found/a")).is_ok(),
            "{when}"
        );
        let state = self.state(disk, "storage", when);
        let is_kept = disk.look(&self.at("storage/replaced")).is_ok();
        assert_eq!(is_kept, state != OLD, "{when}");
        if is_kept {
            assert_eq!(self.state(disk, "storage/replaced", when), OLD, "{when}");
        }
        state
    }
}

const LACKS: [[bool; 3]; 4] = [
    [false, false, false],
    [false, true, false],
    [true, false, true],
    [true, true, true],
];

/// All that is seen while something is done, cutting it after each call.
fn trace(
    three: &Three,
    begin: impl Fn() -> ForgetfulDisk,
    act: impl Fn(&ForgetfulDisk),
) -> Vec<Shown> {
    let mut trace: Vec<Shown> = Vec::new();
    for calls in 0.. {
        let disk = begin();
        disk.put(Fault::Cut(calls));
        act(&disk);
        let has_ended = !disk.failed();
        disk.put(Fault::None);
        if let Some(shown) = three.shown(&disk)
            && trace.last() != Some(&shown)
        {
            trace.push(shown);
        }
        if has_ended {
            return trace;
        }
    }
    trace
}

fn of_the_model(model: Model) -> Vec<Shown> {
    let mut trace: Vec<Shown> = model.trace.into_iter().map(without_format).collect();
    trace.dedup();
    trace
}

#[test]
fn sto_4_11_the_program_goes_through_the_states_of_the_model_and_no_other_one() {
    for lacks in LACKS {
        let three = Three::new(lacks);
        let [old, new, third] = [OLD, NEW, THIRD].map(|state| three.entries(state));
        // The first restore.
        let mut model = Model::of(&old);
        model.restore(&new);
        let first = trace(
            &three,
            || three.disk(),
            |disk| {
                three
                    .restore(disk, NEW, Kept::Prevents)
                    .map(drop)
                    .unwrap_or_default();
            },
        );
        assert_eq!(first, of_the_model(model), "{lacks:?}");
        // Another one over it, which deletes what the first one brought.
        let mut model = Model::of(&old);
        model.restore(&new);
        model.trace.clear();
        model.restore(&third);
        let restored = || {
            let disk = three.disk();
            drop(three.restore(&disk, NEW, Kept::Prevents).unwrap());
            disk
        };
        let again = trace(&three, restored, |disk| {
            three
                .restore(disk, THIRD, Kept::Stays)
                .map(drop)
                .unwrap_or_default();
        });
        assert_eq!(again[1..], of_the_model(model), "{lacks:?}");
        // And what there was before comes back.
        let mut model = Model::of(&old);
        model.restore(&new);
        model.trace.clear();
        model.undo();
        let undone = trace(&three, restored, |disk| {
            three.undo(disk).unwrap_or_default();
        });
        assert_eq!(undone[1..], of_the_model(model), "{lacks:?}");
    }
}

/// Killed or without power after each call, and then started, or ordered again.
#[test]
fn sto_4_11_a_restore_that_was_cut_leaves_the_whole_state_of_before_or_that_of_the_backup() {
    for lacks in LACKS {
        let three = Three::new(lacks);
        let mut found = [0; 3];
        for calls in 0.. {
            let disk = three.disk();
            disk.put(Fault::Cut(calls));
            let is_done = three.restore(&disk, NEW, Kept::Prevents).is_ok();
            disk.put(Fault::None);
            for left in Left::ALL {
                let when = format!("{lacks:?}, {calls} calls, {left:?}");
                let state = three.whole(&disk.after_a_cut(left), &when);
                assert!(state != THIRD && (state == NEW || !is_done), "{when}");
                found[state] += 1;
            }
            // The same order goes on, before any start.
            let when = format!("{lacks:?}, {calls} calls, again");
            let had_complete = disk.look(&three.at("storage/restoring/complete")).is_ok();
            let is_kept = disk.look(&three.at("storage/replaced")).is_ok();
            match three.restore(&disk, NEW, Kept::Prevents) {
                Ok(restored) => {
                    let resumed = restored.is_resumed == crate::Resumed::Restore;
                    assert_eq!(resumed, had_complete, "{when}");
                }
                Err(refused) => {
                    assert!(is_kept && !had_complete, "{when}");
                    assert_eq!(refused, RestoreFailure::RestoredBefore, "{when}");
                }
            }
            assert_eq!(three.whole(&disk, &when), NEW);
            if is_done {
                break;
            }
        }
        assert!(found[OLD] > 50 && found[NEW] > 20, "{found:?}");
    }
}

/// The start that ends it is cut too, and then another backup is restored before the service was ready.
#[test]
fn sto_4_11_a_second_and_a_third_cut_mix_nothing() {
    let three = Three::new([false, true, false]);
    let mut done = [0; 3];
    // Those that change something, and one of each few of the copies.
    let calls_of_a_restore = calls(
        |disk| drop(three.restore(disk, NEW, Kept::Prevents).unwrap()),
        &three,
    );
    for first in
        (0..=calls_of_a_restore).filter(|calls| calls % 5 == 0 || calls + 45 > calls_of_a_restore)
    {
        for second in (0..).step_by(3) {
            let disk = three.disk();
            disk.put(Fault::Cut(first));
            three
                .restore(&disk, NEW, Kept::Prevents)
                .map(drop)
                .unwrap_or_default();
            disk.put(Fault::Cut(second));
            let started = three.start(&disk).is_ok();
            disk.put(Fault::None);
            let left = [Left::Nothing, Left::Everything, Left::Some(5)][second % 3];
            let disk = disk.after_a_cut(left);
            let when = format!("{first} and {second} calls, {left:?}");
            // In turns: how far the third one goes.
            let third = (first * 7 + second * 11) % (calls_of_a_restore + 60);
            disk.put(Fault::Cut(third));
            let is_done = three.restore(&disk, THIRD, Kept::Stays).is_ok();
            disk.put(Fault::None);
            let when = format!("{when}, and {third}");
            let state = three.whole(&disk.after_a_cut(Left::Some(6)), &when);
            assert!(!is_done || state == THIRD, "{when}");
            done[state] += 1;
            if started {
                break;
            }
        }
    }
    assert!(done.iter().all(|times| *times > 5), "{done:?}");
}

/// How many calls something asks of the disk.
fn calls(act: impl Fn(&ForgetfulDisk), three: &Three) -> usize {
    let disk = three.disk();
    disk.put(Fault::Cut(usize::MAX));
    act(&disk);
    match disk.fault() {
        Fault::Cut(left) => usize::MAX.saturating_sub(left),
        other => panic!("{other:?}"),
    }
}

/// Once it began, what there was before always comes back.
#[test]
fn sto_4_11_an_undoing_that_was_cut_ends_with_the_state_of_before() {
    for lacks in LACKS {
        let three = Three::new(lacks);
        let mut found = [0; 2];
        for calls in 0.. {
            let disk = three.disk();
            drop(three.restore(&disk, NEW, Kept::Prevents).unwrap());
            disk.put(Fault::Cut(calls));
            let is_done = three.undo(&disk).is_ok();
            disk.put(Fault::None);
            for left in Left::ALL {
                let when = format!("{lacks:?}, {calls} calls, {left:?}");
                let state = three.whole(&disk.after_a_cut(left), &when);
                assert!(state == OLD || !is_done, "{when}");
                found[state] += 1;
            }
            // The start that ends it is cut, and then the same order is given.
            for second in (0..).step_by(4) {
                let disk = disk.after_a_cut(Left::Everything);
                disk.put(Fault::Cut(second));
                let started = three.start(&disk).is_ok();
                disk.put(Fault::None);
                let when = format!("{lacks:?}, {calls} calls, and {second}");
                let undone = three.undo(&disk);
                assert!(
                    undone.is_ok() || undone == Err(RestoreFailure::NothingKept),
                    "{when}: {undone:?}"
                );
                assert_eq!(three.whole(&disk, &when), OLD);
                if started {
                    break;
                }
            }
            if is_done {
                break;
            }
        }
        assert!(found[OLD] > 20 && found[NEW] > 10, "{found:?}");
    }
}

/// With `--to` there is nothing before, and nothing is ever deleted.
#[test]
fn sto_4_11_a_restore_apart_that_was_cut_begins_again_or_ends() {
    let three = Three::new([false, false, true]);
    let apart = || Into::Apart(three.at("apart"));
    let before = paths_on(&three.disk(), &three.at("storage"));
    for calls in 0.. {
        let disk = three.disk();
        disk.write(&three.at("apart/lock"), "");
        disk.put(Fault::Cut(calls));
        let is_done = three.restore_in(&disk, NEW, apart()).is_ok();
        disk.put(Fault::None);
        let disk = disk.after_a_cut(Left::Some(3));
        let has_complete = disk.look(&three.at("apart/restoring/complete")).is_ok();
        let folder = disk.names(&three.at("apart")).unwrap_or_default();
        let is_begun = folder
            .iter()
            .any(|name| name != "lock" && name != "restoring");
        let when = format!("{calls} calls");
        match three.restore_in(&disk, NEW, apart()) {
            Ok(_) => assert!(has_complete || !is_begun, "{when}"),
            Err(refused) => {
                assert!(is_begun && !has_complete, "{when}");
                assert_eq!(refused, RestoreFailure::NotEmpty, "{when}");
            }
        }
        assert_eq!(three.state(&disk, "apart", &when), NEW);
        let found = entries(&disk, &three.at("apart"), &three.states).unwrap();
        assert_eq!(found.len(), 5);
        assert_eq!(paths_on(&disk, &three.at("storage")), before);
        assert_eq!(disk.look(&three.at("apart/replaced")).ok(), None);
        if is_done {
            assert!(calls > 30);
            break;
        }
    }
}

/// A process that is killed may leave `complete` seen by the next one and not on disk. If that one began without flushing it, a
/// cut would leave a `replaced` with nothing, and the next order would believe that the state of before is there.
#[test]
fn sto_4_11_what_says_that_it_is_complete_is_on_disk_before_anything_changes() {
    let three = Three::new([false; 3]);
    for first in 0.. {
        let disk = three.disk();
        disk.put(Fault::Cut(first));
        let is_done = three.restore(&disk, NEW, Kept::Prevents).is_ok();
        for second in 0..12 {
            let disk = disk.clone().after_being_killed();
            disk.put(Fault::Cut(second));
            three.start(&disk).unwrap_or_default();
            disk.put(Fault::None);
            let disk = disk.after_a_cut(Left::Nothing);
            let when = format!("{first} and {second} calls");
            drop(three.restore(&disk, THIRD, Kept::Stays).unwrap());
            assert_eq!(three.whole(&disk, &when), THIRD);
        }
        if is_done {
            break;
        }
    }
}

/// The same of an undoing: `replaced` may take its other name on disk without `complete` in it, and then the next start would
/// delete the state of before.
#[test]
fn sto_4_11_what_comes_back_is_complete_on_disk_before_it_has_its_other_name() {
    let three = Three::new([false; 3]);
    let restored = three.disk();
    drop(three.restore(&restored, NEW, Kept::Prevents).unwrap());
    let killed = |calls: usize| {
        let disk = restored.after_a_cut(Left::Everything);
        disk.put(Fault::Cut(calls));
        assert!(three.undo(&disk).is_err());
        disk.after_being_killed()
    };
    let is_said = |disk: &ForgetfulDisk| disk.look(&three.at("storage/replaced/complete")).is_ok();
    let first = (0..).find(|calls| is_said(&killed(*calls))).unwrap();
    for second in 0..8 {
        for choice in 0..16 {
            let disk = killed(first);
            disk.put(Fault::Cut(second));
            assert!(three.start(&disk).is_err());
            disk.put(Fault::None);
            let left = Left::Some(choice);
            three.whole(
                &disk.after_a_cut(left),
                &format!("{second} calls, {left:?}"),
            );
        }
    }
}

/// A restore that fails once it was complete is deleted. `complete` goes first, and that is on disk before the rest goes: a cut
/// would leave half a backup that says that it is whole.
#[test]
fn sto_4_10_what_is_deleted_after_a_failure_is_never_taken_for_a_whole_one() {
    let three = Three::new([false; 3]);
    let first = (0..).find(|calls| {
        let disk = three.disk();
        disk.put(Fault::Cut(*calls));
        assert!(three.restore(&disk, NEW, Kept::Prevents).is_err());
        disk.put(Fault::None);
        disk.look(&three.at("storage/restoring/complete")).is_ok()
    });
    for cut in 0.. {
        let disk = three.disk();
        disk.put(Fault::OnceAndCut(first.unwrap(), cut));
        let refused = three.restore(&disk, NEW, Kept::Prevents);
        assert!(refused.is_err());
        let was_cut = disk.fault() == Fault::Cut(0);
        disk.put(Fault::None);
        for left in Left::ALL {
            let when = format!("{cut} calls, {left:?}");
            three.whole(&disk.after_a_cut(left), &when);
        }
        if !was_cut {
            assert!(cut > 10);
            break;
        }
    }
}

/// The folder of what there was is on disk before anything goes there: a move that was done to one that a cut takes would lose
/// it. Each choice leaves some names and not others.
#[test]
fn sto_4_11_what_there_was_is_never_in_a_folder_that_a_cut_takes() {
    let three = Three::new([false; 3]);
    let first = (0..).find(|calls| {
        let disk = three.disk();
        disk.put(Fault::Cut(*calls));
        assert!(three.restore(&disk, NEW, Kept::Prevents).is_err());
        disk.put(Fault::None);
        disk.look(&three.at("storage/replaced")).is_ok()
    });
    for calls in first.unwrap().. {
        let disk = three.disk();
        disk.put(Fault::Cut(calls));
        let is_done = three.restore(&disk, NEW, Kept::Prevents).is_ok();
        disk.put(Fault::None);
        for choice in 0..32 {
            let left = Left::Some(choice);
            three.whole(&disk.after_a_cut(left), &format!("{calls} calls, {left:?}"));
        }
        if is_done {
            break;
        }
    }
}
