use super::grid::{days_in_month, month_grid, weekday};
use super::Calendar;

#[test]
fn known_weekdays() {
    assert_eq!(weekday(2026, 10, 24), 6); // Saturday
    assert_eq!(weekday(2026, 10, 1), 4); // Thursday
    assert_eq!(weekday(2000, 1, 1), 6); // Saturday
    assert_eq!(weekday(2024, 2, 29), 4); // Thursday
}

#[test]
fn month_lengths() {
    assert_eq!(days_in_month(2026, 10), 31);
    assert_eq!(days_in_month(2026, 2), 28);
    assert_eq!(days_in_month(2024, 2), 29);
    assert_eq!(days_in_month(1900, 2), 28);
    assert_eq!(days_in_month(2000, 2), 29);
}

#[test]
fn october_2026_monday_first() {
    let grid = month_grid(2026, 10, false);
    assert_eq!(
        grid[0],
        [None, None, None, Some(1), Some(2), Some(3), Some(4)]
    );
    assert_eq!(grid.len(), 5);
    assert_eq!(grid[4][5], Some(31)); // Saturday
}

#[test]
fn october_2026_sunday_first() {
    let grid = month_grid(2026, 10, true);
    assert_eq!(grid[0], [None, None, None, None, Some(1), Some(2), Some(3)]);
}

#[test]
fn six_row_month() {
    assert_eq!(month_grid(2026, 8, false).len(), 6);
}

#[test]
fn month_navigation_wraps_years() {
    let mut cal = Calendar {
        year: 2026,
        month: 1,
        sunday_first: false,
    };
    cal.previous_month();
    assert_eq!((cal.year, cal.month), (2025, 12));
    cal.next_month();
    assert_eq!((cal.year, cal.month), (2026, 1));
}
