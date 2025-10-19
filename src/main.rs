pub mod game {
    pub mod skills {
        #[derive(Debug)]
        pub struct SkillManager(Vec<String>);
        impl Default for SkillManager {
            fn default() -> Self {
                SkillManager(Vec::default())
            }
        }

        pub mod types {
            use crate::game;
            use game::character::Character;
            use game::positioning::Point;
            pub trait OnlyCaster {
                fn cast (_caster: &mut Character){}
            }
            pub trait HasOneTarget {
                fn cast (_caster: &mut Character, _target: &mut Character){}
            }
            pub trait HasMultipleTarget {
                fn cast (_caster: &mut Character, _targets: &mut Vec<Character>){}
            }
            pub trait HasLocation {
                fn cast (_caster: &mut Character, _targets: &Point){}
            }
        }
        use crate::game::character;
        pub struct Hit;
        impl types::OnlyCaster for Hit {
            fn cast (caster: &mut character::Character) {
                caster.hp.regen_percent(20);
            }
        }
    }
 
    pub mod positioning {
        pub struct Map();
        impl Default for Map {
            fn default() -> Self {
                Map()
            }
        }
        #[derive(Debug)]
        pub struct Point {
            x: i32,
            y: i32,
        }

        impl Point {
            fn new(x: i32, y: i32) -> Point {
                Point { x, y }
            }
        }

        trait IsMatrix {
            fn size(&self) -> Point;
        }

        impl IsMatrix for Map {
            fn size(&self) -> Point {
                Point::new(12, 12)
            }
        }
        #[derive(Debug)]
        pub struct LocationManager(Point);
        impl Default for LocationManager {
            fn default() -> Self {
                LocationManager(Point::new(0,0))
            }
        }
    }
    
    pub mod effects {
        #[derive(Debug)]
        pub enum Effect {
            AtkEnhanced,
        }
        #[derive(Debug)]
        pub struct EffectStatus {
            pub remain_turn: i32,
            pub effect_type: Effect,
        }
        #[derive(Debug)]
        pub struct EffectManager(Vec<EffectStatus>);
        impl Default for EffectManager {
            fn default() -> Self {
                EffectManager(Vec::default())
            }
        }

    }

    pub mod character {
        //use crate::game::skills;
        use crate::game::{
            flow::ActionValue,
            positioning::LocationManager,
            effects::EffectManager,
            skills::SkillManager
        };
        #[derive(Debug)]
        pub struct Sprite {
            location: LocationManager,
        }
        impl Default for Sprite {
            fn default() -> Self {
                Sprite { location: LocationManager::default() }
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
                CharacterInborn { atk: 100, def: 100, spd: 100 }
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
                    action_value: ActionValue::default() }
            }
        }
        impl Character {
            pub fn set_id (mut self, id: String)-> Self {
                self.id = id;
                self
            }
        }
        pub struct CharacterManager {
            pub content: Vec<Character>,
        }
        impl Default for CharacterManager {
            fn default() -> Self {
                CharacterManager { content: Vec::default() }
            }
        }
        impl CharacterManager {
            pub fn new() -> CharacterManager{
                CharacterManager{
                    content: Vec::new(),
                }
            }
            pub fn append(&mut self, char: Character) {
                self.content.push(char);                
            }
            pub fn action_orders_get_next(&mut self)-> i32 {
                0
                //TODO: impl get_next()
            }
        }

    }

    pub mod turn {
        use crate::game::{
            character::CharacterManager,
            positioning::Map,
            flow::Runtime,
        };
        use core::mem;

        pub struct TurnUnit {
            now_index: i32,
            characters: CharacterManager,
            map: Map,
        }
        impl TurnUnit {
            pub fn new(
                now_index: i32,
                characters: CharacterManager,
                map: Map
            ) -> TurnUnit {
                TurnUnit { now_index, characters, map }
            }
            pub fn execute(mut self)->Self {
                ();
                self
            }
            pub fn give_back(&mut self, runtime: &mut Runtime ) {
                mem::swap(&mut self.characters,&mut runtime.characters);
            }
        }
    }


    pub mod flow {
        use crate::game::{
            character::{
                Character,
                CharacterManager,
            },
            positioning::Map,
            turn::TurnUnit,
        };
        use std::mem;
        pub struct TurnCounter {
            pub count: i32,
        }
        impl TurnCounter {
            fn new ()-> Self {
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
            pub fn new()-> Self {
                Self::default()
            }
            pub fn proceed (&mut self, owner_spd: &i32) {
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
            pub fn init () -> Runtime {
                Runtime { 
                    is_started: false, 
                    turn_counter: TurnCounter::new(), 
                    characters: CharacterManager::new(),
                    map: Map(),
                }
            }
            pub fn char_append (&mut self, char: Character) {
                assert!(!self.is_started);
                self.characters.append(char);
            }
            pub fn char_default ()->Character {
                Character::default()
            }
            pub fn runtime_start (&mut self) {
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
                    mem::take(&mut self.map)
                ).execute().give_back(self);

                /* 
                let this_turn: TurnUnit = TurnUnit::new(
                    self.characters.action_orders_get_next(),
                    &mut self.characters,
                    &mut self.map
                );*/
                //this_turn.execute();
            }
        }
    }
}

fn test_1 () {
    use crate::game::effects::{EffectStatus,Effect};
    let a = EffectStatus {
        effect_type: Effect::AtkEnhanced,
        remain_turn: 3,
    };
    println!("{:?}", a);
}
fn test_2 () {
    use crate::game::flow::Runtime;
    let mut r: Runtime = Runtime::init();
    r.char_append(Runtime::char_default());
    r.runtime_start();
    println!("{:#?}", r.characters.content[0]);
    
}
fn test_3 () {
    use crate::game::flow::Runtime;
    let mut r: Runtime = Runtime::init();
    r.char_append(Runtime::char_default().set_id(String::from("n1")));
    r.char_append(Runtime::char_default().set_id(String::from("n2")));

    r.runtime_start();
    println!("{:#?}", r.characters.content[0]);
    println!("{:#?}", r.characters.content[1]);
}
fn turn_test_1 () {
    use crate::game::turn::TurnUnit;
    //let mut turn1 = TurnUnit::new();
}

fn main() {
    test_3();
}
