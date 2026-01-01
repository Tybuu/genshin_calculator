use crate::stats::{AffectStats, CharacterStats, IntermeditaryStats, Stat};

pub struct Weapon<T: AffectStats> {
    pub base_atk: f32,
    pub sub_stat: Stat,
    pub weapon_effect: T,
}

impl<T: AffectStats> AffectStats for Weapon<T> {
    fn affect_base(&self, stats: &mut IntermeditaryStats) {
        self.sub_stat.affect_base(stats);
        self.weapon_effect.affect_base(stats);
    }

    fn affect_buff(&self, base_stats: &CharacterStats, buff_stats: &mut CharacterStats) {
        self.weapon_effect.affect_buff(base_stats, buff_stats);
    }
}

pub struct DragonBaneState {
    pub passive: bool,
}

impl AffectStats for DragonBaneState {
    fn affect_base(&self, stats: &mut IntermeditaryStats) {
        if self.passive {
            stats.add_generic_dmg(0.20);
        }
    }

    fn affect_buff(&self, base_stats: &CharacterStats, buff_stats: &mut CharacterStats) {}
}

pub struct DragonBaneBuilder {}
