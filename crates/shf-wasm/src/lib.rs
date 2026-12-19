#![forbid(unsafe_code)]
use serde_json::json;
use shf_core::*;
use std::sync::atomic::AtomicBool;
use wasm_bindgen::prelude::*;
#[wasm_bindgen]
pub struct Position(Board);
#[wasm_bindgen]
impl Position {
    #[wasm_bindgen(constructor)]
    pub fn new(
        w: usize,
        h: usize,
        k: usize,
        ultimate: bool,
        moves: &[u32],
    ) -> Result<Position, String> {
        let r = if ultimate {
            if (w, h, k) != (9, 9, 3) {
                return Err("Invalid Ultimate configuration".into());
            }
            Rules::ultimate()
        } else {
            Rules::new(w, h, k)?
        };
        let b = Board::replay(r, &moves.iter().map(|&i| i as usize).collect::<Vec<_>>())?;
        Ok(Self(b))
    }
    pub fn grade(&self) -> String {
        serde_json::to_string(&review(&self.0)).unwrap()
    }
    pub fn state(&self) -> String {
        let b = &self.0;
        json!({"blockedDraw":b.dead_draw(), "winningOpening":b.rules().winning_opening(),"cells":(0..b.size()).map(|i|b.cell(i)).collect::<Vec<_>>(),"legal":b.moves().collect::<Vec<_>>(),"turn":b.turn(),"result":b.result(),"sectors":b.sectors(),"winning":b.winning_cells()}).to_string()
    }
    pub fn analyze(
        &self,
        depth: u8,
        ms: f64,
        mb: usize,
        pv: usize,
        nodes: f64,
        callback: &js_sys::Function,
    ) -> String {
        let l = Limits {
            depth,
            ms: ms as u64,
            mb,
            pv,
            nodes: nodes as u64,
            ..Limits::default()
        };
        let r = search(&self.0, l, &AtomicBool::new(false), |v| {
            let _ = callback.call1(&JsValue::NULL, &serde_json::to_string(v).unwrap().into());
        });
        serde_json::to_string(&r).unwrap()
    }
}
