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
    assert!(Rules::new(19, 20, 3).is_err());
    assert!(Rules::new(2, 2, 3).is_err());
    let r = Rules::new(3, 3, 3).unwrap();
    assert!(Board::replay(r, &[0, 3, 1, 4, 2, 6]).is_err());
    for s in ["", "a0", "🇺🇸", "A+2", "D1"] {
        assert!(r.index(s).is_none())
    }
}
