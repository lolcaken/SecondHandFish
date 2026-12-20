use proptest::prelude::*;
use shf_core::*;
proptest! {
 #[test]
 fn reversible(w in 2usize..20,h in 2usize..20,seed in 0usize..100,seq in prop::collection::vec(any::<usize>(),0..65)){
 let r=if seed%5==0{Rules::ultimate()}else{Rules::new(w,h,2+seed%(w.max(h)-1)).unwrap()};
 let mut b=Board::new(r);let mut states=vec![];
 for x in seq{
 let moves=b.moves().collect::<Vec<_>>();if moves.is_empty(){break}
 let i=moves[x%moves.len()];states.push((b.hash(),b.eval(),moves));b.play(i).unwrap();
 prop_assert!(b.play(i).is_err());
 }
 for (hash,eval,moves) in states.into_iter().rev(){b.undo();prop_assert_eq!((b.hash(),b.eval(),b.moves().collect::<Vec<_>>()),(hash,eval,moves))}
 }
}
#[test]
fn ultimate() {
    let mut b = Board::new(Rules::ultimate());
    b.play(1).unwrap();
    assert!(!b.legal(0));
    assert!(b.legal(3));
    assert_eq!(b.moves().count(), 9);
}
#[test]
fn invalid() {
    assert!(Rules::new(MAX_SIDE, MAX_SIDE + 1, 3).is_err());
    assert!(Rules::new(2, 2, 3).is_err());
    let r = Rules::new(3, 3, 3).unwrap();
    assert!(Board::replay(r, &[0, 3, 1, 4, 2, 6]).is_err());
    for s in ["", "a0", "🇺🇸", "A+2", "D1"] {
        assert!(r.index(s).is_none())
    }
}

#[test]
fn custom_coordinates_and_high_bits() {
    let r = Rules::new(32, 32, 5).unwrap();
    let names = [
        "AB32", "A1", "AC32", "A2", "AD32", "A3", "AE32", "A4", "AF32",
    ];
    let moves: Vec<_> = names.iter().map(|s| r.index(s).unwrap()).collect();
    assert_eq!(moves[8], 1023);
    for (&i, expected) in moves.iter().zip(names) {
        assert_eq!(r.name(i), expected);
    }
    for invalid in ["AG32", "AF33", "32", "AB0", "🦀", "ZZZZZZZZZZZZZZ32"] {
        assert!(r.index(invalid).is_none());
    }
    let board = Board::replay(r, &moves).unwrap();
    assert_eq!(board.result(), 1);
    assert_eq!(board.winning_cells().len(), 5);
}

#[test]
fn full_length_mixed_line() {
    let r = Rules::new(32, 1, 32).unwrap();
    let mut b = Board::new(r);
    for i in 0..32 {
        b.play(i).unwrap();
    }
    assert_eq!(b.result(), 3);
    b.undo();
    assert_eq!(b.result(), 0);
    assert!(b.legal(31));
}

#[test]
fn last_square_forced_win_and_block() {
    let r = Rules::new(256, 256, 5).unwrap();
    assert_eq!(r.name(65535), "IV256");
    assert_eq!(r.index("IV256"), Some(65535));
    assert_eq!(r.index("IW256"), None);
    for first in [true, false] {
        let mut b = Board::new(r);
        let hash = b.hash();
        if !first {
            b.play(100).unwrap();
        }
        for i in 1..=4 {
            b.play(65535 - 256 * i).unwrap();
            if i < 4 {
                b.play(if i == 1 { 65535 - 256 * 5 } else { 10 * i })
                    .unwrap();
            }
        }
        if first {
            b.play(70).unwrap();
        }
        let result = search(
            &b,
            Limits {
                ms: 0,
                ..Limits::default()
            },
            &std::sync::atomic::AtomicBool::new(false),
            |_| {},
        );
        assert_eq!(result.lines[0].pv[0], 65535);
        b.play(65535).unwrap();
        assert_eq!(b.result(), u8::from(first));
        while b.ply() > 0 {
            b.undo();
        }
        assert_eq!(b.hash(), hash);
    }
}
#[test]
fn target_256_and_unmake() {
    let mut b = Board::new(Rules::new(256, 256, 256).unwrap());
    for i in 0..255 {
        b.play(256 * i + i).unwrap();
        b.play(i + 1).unwrap();
    }
    b.play(65535).unwrap();
    assert_eq!(b.winning_cells().len(), 256);
    b.undo();
    assert_eq!(b.result(), 0);
    b.play(65535).unwrap();
    assert_eq!(b.result(), 1);
}
