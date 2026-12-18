use super::*;

impl Engine<'_> {
    // Keep an exact top-K per worker. A scout that fails low cannot beat
    // K moves on this stripe, hence cannot enter the merged global top K.
    pub(super) fn stripe(
        &mut self,
        board: &Board,
        d: u8,
        roots: impl Iterator<Item = (usize, i32)>,
    ) -> Option<Vec<Line>> {
        let mut b = board.clone();
        let k = self.l.pv;
        let mut retained = Vec::<i32>::with_capacity(k + 1);
        let mut lines = vec![];
        for (i, g) in roots {
            if retained.len() == k && d >= 2 {
                let cutoff = retained[k - 1];
                b.play(i).unwrap();
                let scout = -self.visit(&mut b, d - 1, -cutoff - 1, -cutoff, 6)?;
                b.undo();
                if scout <= cutoff {
                    lines.push(Line {
                        score: scout,
                        pv: vec![i],
                    });
                    continue;
                }
            }
            let line = self.root(&mut b, i, d, g)?;
            let pos = retained.partition_point(|&s| s >= line.score);
            if pos < k {
                retained.insert(pos, line.score);
                retained.truncate(k)
            }
            lines.push(line);
        }
        Some(lines)
    }
}
