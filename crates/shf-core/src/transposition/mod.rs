use crate::Board;
#[derive(Clone, Copy, Default)]
pub struct Entry {
    key: u64,
    pieces: [u128; 2],
    pub best: u16,
    pub depth: u8,
    pub score: i32,
    pub bound: i8,
}
pub struct Cache {
    slots: Vec<Entry>,
    pub used: usize,
}
impl Cache {
    pub fn new(bytes: usize) -> Self {
        Self {
            slots: vec![Entry::default(); (bytes / size_of::<Entry>()).max(1)],
            used: 0,
        }
    }
    pub fn len(&self) -> usize {
        self.slots.len()
    }
    pub fn get(&self, b: &Board) -> Option<Entry> {
        let e = self.slots[b.hash() as usize % self.len()];
        (e.depth > 0 && e.key == b.hash() && e.pieces == b.compact()).then_some(e)
    }
    pub fn put(&mut self, b: &Board, depth: u8, score: i32, best: usize, bound: i8) {
        let id = b.hash() as usize % self.len();
        let e = &mut self.slots[id];
        if e.depth == 0 {
            self.used += 1
        }
        *e = Entry {
            key: b.hash(),
            pieces: b.compact(),
            best: best as u16,
            depth,
            score,
            bound,
        }
    }
}
#[test]
fn collision() {
    let mut c = Cache::new(1);
    let mut b = Board::new(crate::Rules::new(4, 4, 4).unwrap());
    c.put(&b, 1, 2, 3, 0);
    assert_eq!(c.get(&b).unwrap().best, 3);
    b.play(1).unwrap();
    assert!(c.get(&b).is_none());
    c.put(&b, 3, 1, 0, 0);
    b.undo();
    assert!(c.get(&b).is_none());
    assert_eq!(c.used, 1);
}
