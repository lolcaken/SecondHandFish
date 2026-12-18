use crate::Board;
#[derive(Clone, Copy, Default)]
pub struct Entry {
    key: u64,
    pieces: [u128; 2],
    pub best: u16,
    pub depth: u8,
    pub score: i32,
    pub bound: i8,
    generation: u8,
}
pub struct Cache {
    slots: Vec<Entry>,
    pub used: usize,
    generation: u8,
}
impl Cache {
    pub fn new(bytes: usize) -> Self {
        Self {
            slots: vec![Entry::default(); (bytes / (2 * size_of::<Entry>())).max(1) * 2],
            used: 0,
            generation: 0,
        }
    }
    pub fn len(&self) -> usize {
        self.slots.len()
    }
    pub fn next_generation(&mut self) {
        self.generation = self.generation.wrapping_add(1);
    }

    fn bucket(&self, key: u64) -> usize {
        2 * (key as usize % (self.len() / 2))
    }

    pub fn get(&self, b: &Board) -> Option<Entry> {
        let key = b.hash();
        let start = self.bucket(key);
        self.slots[start..start + 2]
            .iter()
            .copied()
            .find(|e| e.depth > 0 && e.key == key && e.pieces == b.compact())
    }

    pub fn put(&mut self, b: &Board, depth: u8, score: i32, best: usize, bound: i8) {
        let key = b.hash();
        let pieces = b.compact();
        let start = self.bucket(key);
        let bucket = &mut self.slots[start..start + 2];

        let slot = if let Some(existing) = bucket
            .iter_mut()
            .find(|e| e.depth > 0 && e.key == key && e.pieces == pieces)
        {
            let exact_bonus = u8::from(bound == 0) * 2;
            if existing.generation == self.generation
                && depth.saturating_add(exact_bonus) < existing.depth
            {
                return;
            }
            existing
        } else {
            let generation = self.generation;
            bucket
                .iter_mut()
                .min_by_key(|e| {
                    if e.depth == 0 {
                        i32::MIN
                    } else {
                        i32::from(e.depth) + 2 * i32::from(e.bound == 0)
                            - 4 * i32::from(generation.wrapping_sub(e.generation))
                    }
                })
                .unwrap()
        };

        self.used += usize::from(slot.depth == 0);
        *slot = Entry {
            key,
            pieces,
            best: best as u16,
            depth,
            score,
            bound,
            generation: self.generation,
        };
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
    assert_eq!(c.get(&b).unwrap().score, 2);
    c.put(&b, 6, 9, 3, 0);
    c.put(&b, 2, 4, 2, -1);
    assert_eq!(c.get(&b).unwrap().score, 9);
    c.next_generation();
    b.play(2).unwrap();
    c.put(&b, 1, 7, 3, 0);
    b.undo();
    assert_eq!(c.get(&b).unwrap().score, 9);
    assert_eq!(c.used, 2);
}
