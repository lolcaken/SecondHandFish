#![forbid(unsafe_code)]
mod bitboard;
mod board;
mod evaluation;
mod hashing;
mod rules;
pub use board::*;
pub use rules::*;
mod search;
pub mod tablebase;
mod threats;
mod transposition;
pub use search::*;
mod review;
pub use review::*;
mod small;
pub fn search(
    board: &Board,
    l: Limits,
    stop: &std::sync::atomic::AtomicBool,
    info: impl FnMut(&Report),
) -> Report {
    small::solve(board, l, stop).unwrap_or_else(|| search::search(board, l, stop, info))
}
