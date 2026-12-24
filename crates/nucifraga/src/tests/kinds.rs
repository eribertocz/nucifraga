use std::collections::BTreeMap;

use super::folder::{Folder, faults, with};
use super::specification::{page, quoted, rows, section};
use crate::configuration::{Admits, Form, KEYS};

/// The greatest number of a cell: `0; 60,000`.
fn greatest(cell: &str) -> i64 {
    let cell = cell.replace(',', "");
    let numbers = cell.split(|one: char| !one.is_ascii_digit());
    numbers
        .filter_map(|number| number.parse().ok())
        .max()
        .unwrap()
}

/// The budgets of LIM-1.1, in seconds, tokens and calls: of a kind with several, the greatest ones.
fn budgets() -> BTreeMap<String, [i64; 3]> {
    let page = page("spec/kernel/limits.md");
    let mut budgets = BTreeMap::new();
    for row in rows(section(&page, "**LIM-1.1.**", "**LIM-1.2.**")) {
        let unit = if row[1].ends_with("min") { 60 } else { 1 };
        let amounts = [
            greatest(row[1]).saturating_mul(unit),
            greatest(row[2]),
            greatest(row[3]),
        ];
        for kind in quoted(row[0]) {
            let known: &mut [i64; 3] = budgets.entry(kind.to_owned()).or_default();
            *known = [0, 1, 2].map(|at| known[at].max(amounts[at]));
        }
    }
    budgets
}

#[test]
fn cfg_1_2_the_kinds_and_their_amounts_are_those_of_the_budgets() {
    let kinds = KEYS.iter().find(|key| key.name == "limits.kinds").unwrap();
    let Admits::Table(kinds) = kinds.admits else {
        panic!("it is a table");
    };
    let of_code = kinds.iter().map(|kind| {
        let Admits::Table(parts) = kind.admitted.admits else {
            panic!("{}", kind.name);
        };
        let amounts = parts
            .iter()
            .map(|part| match (part.name, part.admitted.admits) {
                ("time", Admits::Value(Form::TimeNear(amount)))
                | ("tokens" | "calls", Admits::Value(Form::Near(amount))) => amount,
                _ => panic!("{}", part.name),
            });
        let amounts: Vec<i64> = amounts.collect();
        (kind.name.to_owned(), amounts.try_into().unwrap())
    });
    assert_eq!(of_code.collect::<BTreeMap<String, [i64; 3]>>(), budgets());
    assert_eq!(kinds.len(), 10);
}

#[test]
fn cfg_1_2_an_amount_goes_from_a_tenth_rounded_up_to_ten_times() {
    let folder = Folder::new();
    let said = |amount: &str| {
        let line = format!("kinds = {{ answer = {{ {amount} }} }}");
        faults(&folder, &with("limits", &line))
    };
    for right in [
        "time = \"6s\"",
        "time = \"600s\"",
        "time = \"10m\"",
        "tokens = 6000",
        "tokens = 600000",
        "calls = 2",
        "calls = 150",
    ] {
        assert_eq!(said(right), [""; 0], "{right}");
    }
    for wrong in [
        "time = \"5s\"",
        "time = \"601s\"",
        "time = \"11m\"",
        "time = 60",
        "tokens = 5999",
        "tokens = 600001",
        "calls = 1",
        "calls = 151",
        "calls = -9223372036854775808",
        "calls = \"15\"",
    ] {
        let name = wrong.split(' ').next().unwrap();
        assert_eq!(
            said(wrong),
            [format!(
                "The value of limits.kinds.answer.{name} is not valid. It admits this: A time such as \"20m\", or a number of tokens or calls, between a tenth and ten times the default value."
            )],
            "{wrong}"
        );
    }
}
