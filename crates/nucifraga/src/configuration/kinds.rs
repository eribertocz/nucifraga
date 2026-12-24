//! The budgets of the kinds of mission (LIM-1.1), which `limits.kinds` changes.

use super::forms::Form;
use super::keys::{Admits, Need};
use super::parts::{Admitted, Part};

/// Each kind with its seconds, its tokens and its calls: of those that have several, the greatest ones.
pub(super) const KINDS: &[Part] = &[
    kind("answer", &budget(60, 60_000, 15)),
    kind("project", &budget(120, 100_000, 20)),
    kind("guide", &budget(120, 100_000, 20)),
    kind("diagnose", &budget(300, 200_000, 40)),
    kind("investigate", &budget(600, 600_000, 80)),
    kind("build", &budget(900, 600_000, 100)),
    kind("operate", &budget(600, 200_000, 60)),
    kind("round", &budget(120, 60_000, 40)),
    kind("watch", &budget(120, 60_000, 20)),
    kind("routine", &budget(300, 30_000, 30)),
];

const fn kind(name: &'static str, budget: &'static [Part]) -> Part {
    part(name, "inside.kind", Admits::Table(budget))
}

const fn budget(seconds: i64, tokens: i64, calls: i64) -> [Part; 3] {
    [
        amount("time", Form::TimeNear(seconds)),
        amount("tokens", Form::Near(tokens)),
        amount("calls", Form::Near(calls)),
    ]
}

const fn amount(name: &'static str, form: Form) -> Part {
    part(name, "admitted.limits.kinds", Admits::Value(form))
}

const fn part(name: &'static str, words: &'static str, admits: Admits) -> Part {
    Part {
        name,
        need: Need::Never,
        admitted: Admitted { words, admits },
    }
}
