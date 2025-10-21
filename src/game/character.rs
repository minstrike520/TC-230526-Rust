use crate::game::{effects::EffectManager, runtime::ActionValue, skills::SkillManager};
use crate::tile_map::LocationManager;

#[derive(Debug)]
pub struct Sprite {
    location: LocationManager,
}
impl Default for Sprite {
    fn default() -> Self {
        Sprite {
            location: LocationManager::default(),
        }
    }
}

#[derive(Debug)]
pub struct CharacterInborn {
    pub atk: i32,
    pub def: i32,
    pub spd: i32,
}

impl Default for CharacterInborn {
    fn default() -> Self {
        CharacterInborn {
            atk: 100,
            def: 100,
            spd: 100,
        }
    }
}

#[derive(Debug)]
pub struct Health(i32);
impl Health {
    pub fn regen_percent(&mut self, percent: i32) {
        //TODO
    }
}

impl Default for Health {
    fn default() -> Self {
        Health(1000)
    }
}

#[derive(Debug)]
pub struct Mana(i32);
impl Default for Mana {
    fn default() -> Self {
        Mana(100)
    }
}

#[derive(Debug)]
pub struct Character {
    pub id: String,
    pub effects: EffectManager,
    pub sprite: Sprite,
    pub inborn: CharacterInborn,
    pub skills: SkillManager,
    pub hp: Health,
    pub mp: Mana,
    pub action_value: ActionValue,
}

impl Default for Character {
    fn default() -> Self {
        Character {
            id: String::default(),
            effects: EffectManager::default(),
            sprite: Sprite::default(),
            inborn: CharacterInborn::default(),
            skills: SkillManager::default(),
            hp: Health::default(),
            mp: Mana::default(),
            action_value: ActionValue::default(),
        }
    }
}

impl Character {
    pub fn set_id(mut self, id: String) -> Self {
        self.id = id;
        self
    }
}

pub struct CharacterManager {
    pub content: Vec<Character>,
}

impl Default for CharacterManager {
    fn default() -> Self {
        CharacterManager {
            content: Vec::default(),
        }
    }
}

impl CharacterManager {
    pub fn new() -> CharacterManager {
        CharacterManager {
            content: Vec::new(),
        }
    }
    pub fn append(&mut self, char: Character) {
        self.content.push(char);
    }
    pub fn action_orders_get_next(&mut self) -> i32 {
        0
        //TODO: impl get_next()
    }
}
