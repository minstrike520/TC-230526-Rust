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
