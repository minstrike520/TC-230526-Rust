use crate::game::character;

#[derive(Debug)]
pub struct SkillManager(Vec<String>);

impl Default for SkillManager {
    fn default() -> Self {
        SkillManager(Vec::default())
    }
}

use crate::game;
use game::character::Character;
use crate::tile_map::Point;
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

pub struct Hit;
impl OnlyCaster for Hit {
    fn cast (caster: &mut character::Character) {
        caster.hp.regen_percent(20);
    }
}
