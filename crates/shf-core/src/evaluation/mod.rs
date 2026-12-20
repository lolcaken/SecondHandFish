pub fn value([x, o]: [u16; 2], k: usize) -> i32 {
    if x == 0 && o == 0 || x != 0 && o != 0 {
        return 0;
    }
    let n = x.max(o) as usize;
    let weight = match k - n {
        0 => 50000,
        1 => 1600,
        2 => 110,
        3 if k >= 6 => 25,
        3 => 12,
        4 if k >= 6 => 9,
        5 if k >= 6 => 4,
        7.. => 1,
        _ => 2,
    };
    if x > 0 { weight } else { -weight }
}

/// Potential of playing in a long window. Both sides can contest an
/// empty window, but a mixed window can never become a winning line.
pub(crate) fn potential([x, o]: [u16; 2], k: usize) -> [i32; 2] {
    if x == 0 && o == 0 {
        return [1, 1];
    }
    if x != 0 && o != 0 {
        return [0, 0];
    }
    let n = usize::from(x.max(o));
    let v = match k - n {
        0..=2 => 96,
        3 => 48,
        4 => 17,
        5 => 8,
        _ => 2 + n.min(5) as i32,
    };
    if x > 0 { [v, 0] } else { [0, v] }
}
