pub(super) fn weekday(year: i32, month: u32, day: u32) -> u32 {
    const T: [i32; 12] = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
    let y = if month < 3 { year - 1 } else { year };
    ((y + y / 4 - y / 100 + y / 400 + T[month as usize - 1] + day as i32) % 7) as u32
}

pub(super) fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        _ => {
            let leap = (year % 4 == 0 && year % 100 != 0) || year % 400 == 0;
            if leap {
                29
            } else {
                28
            }
        }
    }
}

pub(super) fn month_grid(year: i32, month: u32, sunday_first: bool) -> Vec<[Option<u32>; 7]> {
    let first = weekday(year, month, 1);
    let offset = if sunday_first { first } else { (first + 6) % 7 };

    let mut rows = Vec::new();
    let mut row = [None; 7];
    let mut col = offset as usize;

    for day in 1..=days_in_month(year, month) {
        row[col] = Some(day);
        col += 1;
        if col == 7 {
            rows.push(row);
            row = [None; 7];
            col = 0;
        }
    }
    if col > 0 {
        rows.push(row);
    }
    rows
}
