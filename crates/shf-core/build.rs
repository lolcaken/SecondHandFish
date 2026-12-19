//! Generate a ternary lookup for each possible local line around a move.
//! A digit is empty (0), friendly (1), or blocked by an opponent/edge (2).
use std::{env, fs, path::PathBuf};

fn shape(mut code: usize, k: usize) -> u16 {
    let mut empty = 0u16;
    let mut blocked = 0u16;
    for i in 0..9 {
        if i == 4 {
            continue;
        }
        match code % 3 {
            0 => empty |= 1 << i,
            2 => blocked |= 1 << i,
            _ => {}
        }
        code /= 3;
    }
    let mut once = 0u16;
    let mut twice = 0u16;
    let mut open = 0u16;
    let mut triples = 0u16;
    let mut pairs = 0u16;
    for shift in 5 - k..=4 {
        let mask = ((1 << k) - 1) << shift;
        if mask & blocked != 0 {
            continue;
        }
        let gaps = empty & mask;
        match gaps.count_ones() {
            0 => return 3125,
            1 => once |= gaps,
            2 => {
                // Only distinct gap sets can make two winning endpoints.
                if twice & gaps != gaps {
                    open |= twice & gaps;
                }
                twice |= gaps;
            }
            3 => {
                if triples & gaps != gaps && (triples & gaps).count_ones() == 2 {
                    pairs |= triples & gaps;
                }
                triples |= gaps;
            }
            _ => {}
        }
    }
    if once != 0 {
        return 625 * once.count_ones().min(2) as u16;
    }
    if open != 0 {
        return 125;
    }
    if twice != 0 {
        return 25;
    }
    if pairs != 0 {
        return 5;
    }
    if triples != 0 {
        return 1;
    }
    0
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    for k in [4, 5] {
        let table: Vec<_> = (0..6561).map(|code| shape(code, k)).collect();
        fs::write(out.join(format!("shapes{k}.rs")), format!("{table:?}")).unwrap();
    }
}
