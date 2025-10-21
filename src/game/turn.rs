use crate::game::{character::CharacterManager, runtime::Runtime};
use crate::tile_map::Map;
use core::mem;

pub struct TurnUnit {
    now_index: i32,
    characters: CharacterManager,
    map: Map,
}
impl TurnUnit {
    pub fn new(now_index: i32, characters: CharacterManager, map: Map) -> TurnUnit {
        TurnUnit {
            now_index,
            characters,
            map,
        }
    }
    pub fn execute(mut self) -> Self {
        ();
        self
    }
    pub fn give_back(&mut self, runtime: &mut Runtime) {
        mem::swap(&mut self.characters, &mut runtime.characters);
    }
}
