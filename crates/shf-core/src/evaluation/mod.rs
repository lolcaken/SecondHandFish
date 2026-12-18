pub fn value([x, o]: [u8; 2], k: usize) -> i32 {
    if x == 0 && o == 0 || x != 0 && o != 0 {
        return 0;
    }
    let n = x.max(o) as usize;
    let weight = match k - n {
        0 => 50000,
        1 => 1600,
        2 => 110,
        3 => 12,
        _ => 2,
    };
    if x > 0 { weight } else { -weight }
}
