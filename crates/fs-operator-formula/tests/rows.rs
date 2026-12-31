//! Rows of the formula engine: the answers, each refusal by its word, the budgets, the pin.
//!
//! Pattern: Table of cases – each row names one rule and proves it on a small sheet.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};

use fs_operator_formula::{CellValue, Cells, Clock, Limits, Refusal, Value, evaluate};

struct Sheet(HashMap<(u32, u32), CellValue>);

impl Cells for Sheet {
    fn get(&self, _sheet: &str, row: u32, column: u32) -> Option<CellValue> {
        self.0.get(&(row, column)).cloned()
    }
}

/// A clock that moves by `step` milliseconds every time it is read.
struct Ticking(AtomicU64, u64);

impl Clock for Ticking {
    fn now_millis(&self) -> u64 {
        self.0.fetch_add(self.1, Ordering::Relaxed)
    }
}

const LIMITS: Limits = Limits {
    formula_bytes: 200,
    depth: 8,
    cells: 50,
    millis: 1000,
};

fn sheet() -> Sheet {
    let mut cells = HashMap::new();
    for (row, value) in [(1, 1.0), (2, 2.0), (3, 3.0)] {
        cells.insert((row, 1), CellValue::Number(value));
    }
    cells.insert((1, 3), CellValue::Formula("=D1".into()));
    cells.insert((1, 4), CellValue::Formula("=C1".into()));
    cells.insert((2, 3), CellValue::Formula("=SUM(A1:A3)*2".into()));
    cells.insert((5, 1), CellValue::Empty);
    cells.insert((6, 1), CellValue::Text("hello".into()));
    Sheet(cells)
}

fn run_with(formula: &str, limits: Limits, step: u64) -> Result<Value, Refusal> {
    evaluate(
        formula,
        "S",
        &sheet(),
        &Ticking(AtomicU64::new(0), step),
        limits,
    )
}

fn run(formula: &str) -> Result<Value, Refusal> {
    run_with(formula, LIMITS, 0)
}

#[test]
fn sums_read_values_and_formula_cells_through_formula_cells() {
    assert_eq!(run("=SUM(A1:A3)"), Ok(Value::Number(6.0)));
    assert_eq!(run("=C2+1"), Ok(Value::Number(13.0)));
    assert_eq!(run("=SUMPRODUCT(A1:A3,A1:A3)"), Ok(Value::Number(14.0)));
    assert_eq!(
        run("=IF(A1>0,\"yes\",\"no\")"),
        Ok(Value::Text("yes".into()))
    );
    assert_eq!(run("=A6"), Ok(Value::Text("hello".into())));
    assert_eq!(run("=A5"), Ok(Value::Empty));
}

#[test]
fn two_formula_cells_that_read_each_other_are_a_cycle() {
    assert_eq!(run("=C1"), Err(Refusal::Cycle));
    assert_eq!(run("=D1+1"), Err(Refusal::Cycle));
}

#[test]
fn each_spreadsheet_error_has_its_word() {
    assert_eq!(run("=1/0"), Err(Refusal::DivideByZero));
    assert_eq!(run("=NOSUCH(1)"), Err(Refusal::Name));
    assert_eq!(run("=#REF!+1"), Err(Refusal::Reference));
    assert_eq!(run("=A6+1"), Err(Refusal::Value));
}

#[test]
fn a_cell_that_is_not_visible_answers_as_an_unknown_reference() {
    assert_eq!(run("=Z99"), Err(Refusal::Reference));
    assert_eq!(run("=SUM(A1:A9)"), Err(Refusal::Reference));
}

#[test]
fn a_range_over_the_budget_is_refused_before_it_is_read() {
    assert_eq!(run("=SUM(A1:A100)"), Err(Refusal::TooManyCells));
    assert_eq!(run("=SUM(A:A)"), Err(Refusal::TooManyCells));
    let tight = Limits { cells: 2, ..LIMITS };
    assert_eq!(
        run_with("=SUM(A1:A3)", tight, 0),
        Err(Refusal::TooManyCells)
    );
}

#[test]
fn the_time_budget_stops_a_slow_calculation() {
    let slow = Limits {
        millis: 10,
        ..LIMITS
    };
    assert_eq!(run_with("=SUM(A1:A3)", slow, 20), Err(Refusal::TooSlow));
}

#[test]
fn the_text_and_the_depth_have_their_budgets() {
    let long = format!("=1{}", "+1".repeat(200));
    assert_eq!(run(&long), Err(Refusal::TooLong));
    let shallow = Limits { depth: 1, ..LIMITS };
    assert_eq!(run_with("=C2", shallow, 0), Err(Refusal::TooDeep));
    assert_eq!(run("not a formula ((("), Err(Refusal::NotParsed));
}

#[test]
fn functions_that_read_the_clock_or_reach_out_are_unknown() {
    for formula in [
        "=NOW()",
        "=TODAY()",
        "=RAND()",
        "=WEBSERVICE(\"x\")",
        "=HYPERLINK(\"x\")",
    ] {
        assert_eq!(run(formula), Err(Refusal::Name), "{formula}");
    }
}

#[test]
fn a_list_result_is_not_one_value() {
    assert_eq!(run("=A1:A3"), Err(Refusal::NotScalar));
}

#[test]
fn the_foreign_engine_is_pinned_exactly_with_no_features() {
    let manifest = include_str!("../Cargo.toml");
    for name in [
        "formualizer-eval",
        "formualizer-parse",
        "formualizer-common",
    ] {
        let line = manifest.lines().find(|l| l.starts_with(name)).expect(name);
        assert!(
            line.contains("version = \"=") && line.contains("default-features = false"),
            "{line}"
        );
        assert!(!line.contains("features = ["), "{line}");
    }
}
