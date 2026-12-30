//! ROUND, ROUNDUP, ROUNDDOWN and TRUNC compared with results calculated by Excel.
//!
//! The fixture holds formulas whose inputs carry floating-point noise near a
//! rounding boundary (`32.05-2.05`, `1.005`, dependent rounding chains), together
//! with the value Excel calculated for each.
//!
//! Values are compared at 15 significant digits, the precision Excel displays and
//! rounds at. Beyond it Excel's own results carry noise: for positive digits its
//! ROUNDUP adds one unit to the rounded-down value, so `ROUNDUP(2.675,2)` is
//! `2.67 + 0.01 == 2.6799999999999997`.

use duke_sheets::prelude::*;

const FIXTURE: &str = include_str!("fixtures/excel_rounding.tsv");

fn significant_15(value: f64) -> String {
    // `+ 0.0` turns -0.0 into 0.0; the two are the same number.
    format!("{:.14e}", value + 0.0)
}

#[test]
fn rounding_functions_match_excel() {
    let cases: Vec<(&str, f64)> = FIXTURE
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(|line| {
            let (formula, expected) = line.split_once('\t').expect("formula<TAB>value");
            (formula, expected.parse().expect("numeric Excel value"))
        })
        .collect();
    assert!(!cases.is_empty());

    let mut wb = Workbook::new();
    let sheet = wb.worksheet_mut(0).unwrap();
    for (row, (formula, _)) in cases.iter().enumerate() {
        sheet
            .set_cell_formula(&format!("A{}", row + 1), formula)
            .unwrap();
    }
    wb.calculate().unwrap();

    let sheet = wb.worksheet(0).unwrap();
    let mismatches: Vec<String> = cases
        .iter()
        .enumerate()
        .filter_map(|(row, (formula, expected))| {
            let actual = sheet
                .get_value(&format!("A{}", row + 1))
                .unwrap()
                .as_number();
            let matches = actual.is_some_and(|v| significant_15(v) == significant_15(*expected));
            (!matches).then(|| format!("{formula}: Excel {expected}, got {actual:?}"))
        })
        .collect();
    assert!(
        mismatches.is_empty(),
        "{} of {} formulas differ from Excel:\n{}",
        mismatches.len(),
        cases.len(),
        mismatches.join("\n")
    );
}
