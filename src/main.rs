pub mod game;
pub mod tile_map;


fn test_1 () {
    use crate::game::effects::{EffectStatus,Effect};
    let a = EffectStatus {
        effect_type: Effect::AtkEnhanced,
        remain_turn: 3,
    };
    println!("{:?}", a);
}
fn test_2 () {
    use crate::game::runtime::Runtime;
    let mut r: Runtime = Runtime::init();
    r.char_append(Runtime::char_default());
    r.runtime_start();
    println!("{:#?}", r.characters.content[0]);
    
}
fn test_3 () {
    use crate::game::runtime::Runtime;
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
