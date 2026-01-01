use std::collections::HashMap;

use crate::{
    artifacts::{Artifact, ArtifactSet, ArtifactSetBonus},
    character::{Character, Talent},
    stats::{AffectStats, CharacterStats, IntermeditaryStats},
    weapons::Weapon,
};

pub struct Enemy {
    pub base_resistance: [f32; 8],
    pub level: u32,
}

impl Default for Enemy {
    fn default() -> Self {
        Self {
            base_resistance: [0.10; 8],
            level: 100,
        }
    }
}

#[derive(Default)]
pub enum Reaction {
    #[default]
    None,
    ForwardVape,
    ReverseVape,
    ForwardMelt,
    ReverseMelt,
}

impl Reaction {
    pub fn multiplier(&self) -> f32 {
        match self {
            Reaction::None => 1.0,
            Reaction::ForwardVape => 2.0,
            Reaction::ReverseVape => 1.5,
            Reaction::ForwardMelt => 2.0,
            Reaction::ReverseMelt => 1.5,
        }
    }
}

#[derive(Default)]
pub struct Runner<'a> {
    artifact_set: HashMap<ArtifactSet, &'a mut dyn ArtifactSetBonus>,
    reaction: Reaction,
}

impl<'a> Runner<'a> {
    pub fn add_set(&mut self, set: &'a mut dyn ArtifactSetBonus) {
        self.artifact_set.insert(set.enum_version(), set);
    }

    pub fn set_reaction(&mut self, reaction: Reaction) {
        self.reaction = reaction;
    }

    pub fn run<T1: AffectStats, T2: AffectStats>(
        &mut self,
        character: Character<T1>,
        weapon: Weapon<T2>,
        artifacts: &[Artifact],
        talent: Talent,
        enemy: Enemy,
    ) -> f32 {
        // Formuals found from https://library.keqingmains.com/combat-mechanics/damage/damage-formula
        let mut stats = IntermeditaryStats::default();
        character.affect_base(&mut stats);
        weapon.affect_base(&mut stats);
        for artifact in artifacts {
            artifact.affect_base(&mut stats);
            if let Some(set) = self.artifact_set.get_mut(&artifact.set) {
                set.increment_count();
            }
        }
        for set in self.artifact_set.values() {
            set.affect_base(&mut stats);
        }

        let mut buffs = CharacterStats::default();
        let char_stats = stats.into_stats(&character, &weapon);
        character.affect_buff(&char_stats, &mut buffs);
        weapon.affect_buff(&char_stats, &mut buffs);
        for set in self.artifact_set.values() {
            set.affect_buff(&char_stats, &mut buffs);
        }
        let final_stats = char_stats + buffs;

        // Damage Stats
        let base_dmg = talent.damage(&final_stats);
        let dmg_bonus = talent.get_bonus(&final_stats);
        println!("Character Stats: {:?}", final_stats);
        // let crit_mult = 1.0 + (final_stats.crit_rate.clamp(0.0, 1.0) * final_stats.crit_dmg);
        let crit_mult = 1.0 + (0.05 * final_stats.crit_dmg);

        // Enemy Defense Stats
        let char_level = (character.level + 100) as f32;
        let enemy_level = (enemy.level + 100) as f32;
        // TODO: Add Def reduction and ignore sources
        let enemy_def_mult = char_level / (char_level + enemy_level);
        println!("Base Damage: {}", base_dmg);
        println!("Damage Bonus: {}", 1.0 + dmg_bonus);
        println!("Crit Mult: {}", crit_mult);
        println!("Def {}", enemy_def_mult);

        // Enemy Res Stats
        let base_res = enemy.base_resistance[talent.element as usize];
        // TODO: Add resistance reduction sources
        let resistance = base_res;
        let enemy_res_mult = if resistance >= 0.75 {
            1.0 / (4.0 * resistance + 1.0)
        } else if resistance >= 0.0 {
            1.0 - resistance
        } else {
            1.0 - (resistance / 2.0)
        };
        println!("Res {}", enemy_res_mult);

        // Final Damage Calculation
        // TODO: Add BaseDMGMultiplier and Additive base dmg bonus and DMGReductionTarget
        ((base_dmg/* * Multiplier */)/* + AdditiveBonus*/)
            * (1.0 + dmg_bonus/* - ReductionTarget */)
            * crit_mult
            * enemy_def_mult
            * enemy_res_mult
            * self.reaction.multiplier()
    }
}
