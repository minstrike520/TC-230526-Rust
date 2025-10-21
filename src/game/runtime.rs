use crate::game::{
    character::{Character, CharacterManager},
    turn::TurnUnit,
};
use crate::tile_map::Map;
use std::mem;
pub struct TurnCounter {
    pub count: i32,
}
impl TurnCounter {
    fn new() -> Self {
        Self { count: (0) }
    }
    pub fn proceed(&mut self) {
        self.count += 1;
    }
}
#[derive(Debug)]
pub struct ActionValue {
    pub value: i32,
}
impl Default for ActionValue {
    fn default() -> Self {
        Self { value: 1000 }
    }
}
impl ActionValue {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn proceed(&mut self, owner_spd: &i32) {
        self.value -= owner_spd;
    }
}
pub struct Runtime {
    is_started: bool,
    pub turn_counter: TurnCounter,
    pub characters: CharacterManager,
    pub map: Map,
}
impl Runtime {
    pub fn init() -> Runtime {
        Runtime {
            is_started: false,
            turn_counter: TurnCounter::new(),
            characters: CharacterManager::new(),
            map: Map(),
        }
    }
    pub fn char_append(&mut self, char: Character) {
        assert!(!self.is_started);
        self.characters.append(char);
    }
    pub fn char_default() -> Character {
        Character::default()
    }
    pub fn runtime_start(&mut self) {
        assert!(!self.characters.content.is_empty());
        let mut v: Vec<&ActionValue> = Vec::new();
        for p in self.characters.content.iter() {
            v.push(&p.action_value);
        }

        self.is_started = true;
    }
    pub fn turn_execute(&mut self) {
        assert!(self.is_started);
        TurnUnit::new(
            self.characters.action_orders_get_next(),
            mem::take(&mut self.characters),
            mem::take(&mut self.map),
        )
        .execute()
        .give_back(self);

        /*
        let this_turn: TurnUnit = TurnUnit::new(
            self.characters.action_orders_get_next(),
            &mut self.characters,
            &mut self.map
        );*/
        //this_turn.execute();
    }
}
