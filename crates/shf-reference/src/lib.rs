#![forbid(unsafe_code)]
/// Uncached minimax. Score from the player to move.
pub fn solve(a: &mut [u8; 9], turn: u8) -> i8 {
    for [i, j, k] in [
        [0, 1, 2],
        [3, 4, 5],
        [6, 7, 8],
        [0, 3, 6],
        [1, 4, 7],
        [2, 5, 8],
        [0, 4, 8],
        [2, 4, 6],
    ] {
        if a[i] != 0 && a[i] == a[j] && a[j] == a[k] {
            return -1;
        }
    }
    let mut best = -2;
    for i in 0..9 {
        if a[i] == 0 {
            a[i] = turn;
            best = best.max(-solve(a, 3 - turn));
            a[i] = 0;
        }
    }
    if best == -2 { 0 } else { best }
}

/// Independent 4x4 solver. Base-three indices address a collision-free cache.
pub fn four_book() -> Vec<u8> {
    fn score(us: u16, them: u16, id: usize, cache: &mut [i8], book: &mut Vec<u8>) -> i8 {
        if cache[id] != 2 {
            return cache[id];
        }
        let mut v = -1;
        if ![15, 240, 3840, 61440, 4369, 8738, 17476, 34952, 33825, 4680]
            .iter()
            .any(|m| them & m == *m)
        {
            let used = us | them;
            if used == 65535 {
                v = 0
            }
            let mut free = !used;
            while free != 0 {
                let i = free.trailing_zeros();
                free &= free - 1;
                let digit = 1 + (used.count_ones() as usize % 2);
                v = v.max(-score(
                    them,
                    us | (1 << i),
                    id + digit * 3usize.pow(i),
                    cache,
                    book,
                ));
                if v == 1 && used.count_ones() >= 4 {
                    break;
                }
            }
        }
        cache[id] = v;
        if (us | them).count_ones() <= 4 {
            book.extend_from_slice(&(id as u32).to_le_bytes());
            book.push(v as u8);
        }
        v
    }
    let mut book = vec![];
    let mut cache = vec![2; 3usize.pow(16)];
    score(0, 0, 0, &mut cache, &mut book);
    book
}
