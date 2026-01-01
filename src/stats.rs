use std::ops::Add;

use crate::{character::Character, weapons::Weapon};

pub trait AffectStats {
    /// Stats that only affect the base stats of the characters, not dependent
    /// the character's final stats
    fn affect_base(&self, stats: &mut IntermeditaryStats);

    fn affect_buff(&self, base_stats: &CharacterStats, buff_stats: &mut CharacterStats);
}
#[derive(Debug)]
pub struct IntermeditaryStats {
    pub flat_atk: f32,
    pub atk_bonus: f32,
    pub flat_hp: f32,
    pub hp_bonus: f32,
    pub flat_def: f32,
    pub def_bonus: f32,
    pub em: f32,
    pub er: f32,
    pub crit_rate: f32,
    pub crit_dmg: f32,
    pub pyro_dmg: f32,
    pub hyrdo_dmg: f32,
    pub dendro_dmg: f32,
    pub electro_dmg: f32,
    pub anemo_dmg: f32,
    pub cryo_dmg: f32,
    pub geo_dmg: f32,
    pub physical_dmg: f32,
}

impl Default for IntermeditaryStats {
    fn default() -> Self {
        Self {
            flat_atk: Default::default(),
            atk_bonus: Default::default(),
            flat_hp: Default::default(),
            hp_bonus: Default::default(),
            flat_def: Default::default(),
            def_bonus: Default::default(),
            em: Default::default(),
            er: 1.0,
            crit_rate: 0.05,
            crit_dmg: 0.50,
            pyro_dmg: Default::default(),
            hyrdo_dmg: Default::default(),
            dendro_dmg: Default::default(),
            electro_dmg: Default::default(),
            anemo_dmg: Default::default(),
            cryo_dmg: Default::default(),
            geo_dmg: Default::default(),
            physical_dmg: Default::default(),
        }
    }
}

impl IntermeditaryStats {
    pub fn add_generic_dmg(&mut self, buff: f32) {
        self.pyro_dmg += buff;
        self.hyrdo_dmg += buff;
        self.dendro_dmg += buff;
        self.electro_dmg += buff;
        self.anemo_dmg += buff;
        self.cryo_dmg += buff;
        self.geo_dmg += buff;
    }

    pub fn into_stats<T1: AffectStats, T2: AffectStats>(
        self,
        character: &Character<T1>,
        weapon: &Weapon<T2>,
    ) -> CharacterStats {
        CharacterStats {
            atk: (character.base_atk + weapon.base_atk) * (1.0 + self.atk_bonus) + self.flat_atk,
            hp: (character.base_hp) * (1.0 + self.hp_bonus) + self.flat_hp,
            def: (character.base_def) * (1.0 + self.def_bonus) + self.flat_def,
            em: self.em,
            er: self.er,
            crit_rate: self.crit_rate,
            crit_dmg: self.crit_dmg,
            pyro_dmg: self.pyro_dmg,
            hyrdo_dmg: self.hyrdo_dmg,
            dendro_dmg: self.dendro_dmg,
            electro_dmg: self.electro_dmg,
            anemo_dmg: self.anemo_dmg,
            cryo_dmg: self.cryo_dmg,
            geo_dmg: self.geo_dmg,
            physical_dmg: self.physical_dmg,
        }
    }
}

impl Add for IntermeditaryStats {
    type Output = IntermeditaryStats;

    fn add(self, rhs: Self) -> Self::Output {
        IntermeditaryStats {
            flat_atk: self.flat_atk + rhs.flat_atk,
            atk_bonus: self.atk_bonus + rhs.atk_bonus,
            flat_hp: self.flat_hp + rhs.flat_hp,
            hp_bonus: self.hp_bonus + rhs.hp_bonus,
            flat_def: self.flat_def + rhs.flat_def,
            def_bonus: self.def_bonus + rhs.def_bonus,
            em: self.em + rhs.em,
            er: self.er + rhs.er,
            crit_rate: self.crit_rate + rhs.crit_rate,
            crit_dmg: self.crit_dmg + rhs.crit_dmg,
            pyro_dmg: self.pyro_dmg + rhs.pyro_dmg,
            hyrdo_dmg: self.hyrdo_dmg + rhs.hyrdo_dmg,
            dendro_dmg: self.dendro_dmg + rhs.dendro_dmg,
            electro_dmg: self.electro_dmg + rhs.electro_dmg,
            anemo_dmg: self.anemo_dmg + rhs.anemo_dmg,
            cryo_dmg: self.cryo_dmg + rhs.cryo_dmg,
            geo_dmg: self.geo_dmg + rhs.geo_dmg,
            physical_dmg: self.physical_dmg + rhs.physical_dmg,
        }
    }
}

#[derive(Default, Debug)]
pub struct CharacterStats {
    pub atk: f32,
    pub hp: f32,
    pub def: f32,
    pub em: f32,
    pub er: f32,
    pub crit_rate: f32,
    pub crit_dmg: f32,
    pub pyro_dmg: f32,
    pub hyrdo_dmg: f32,
    pub dendro_dmg: f32,
    pub electro_dmg: f32,
    pub anemo_dmg: f32,
    pub cryo_dmg: f32,
    pub geo_dmg: f32,
    pub physical_dmg: f32,
}

impl Add for CharacterStats {
    type Output = CharacterStats;

    fn add(self, rhs: Self) -> Self::Output {
        Self {
            atk: self.atk + rhs.atk,
            hp: self.hp + rhs.hp,
            def: self.def + rhs.def,
            em: self.em + rhs.em,
            er: self.er + rhs.er,
            crit_rate: self.crit_rate + rhs.crit_rate,
            crit_dmg: self.crit_dmg + rhs.crit_dmg,
            pyro_dmg: self.pyro_dmg + rhs.pyro_dmg,
            hyrdo_dmg: self.hyrdo_dmg + rhs.hyrdo_dmg,
            dendro_dmg: self.dendro_dmg + rhs.dendro_dmg,
            electro_dmg: self.electro_dmg + rhs.electro_dmg,
            anemo_dmg: self.anemo_dmg + rhs.anemo_dmg,
            cryo_dmg: self.cryo_dmg + rhs.cryo_dmg,
            geo_dmg: self.geo_dmg + rhs.geo_dmg,
            physical_dmg: self.physical_dmg + rhs.physical_dmg,
        }
    }
}

#[repr(u8)]
#[derive(Clone, Copy, Debug)]
pub enum Stat {
    AtkPercent(f32),
    FlatAtk(f32),
    DefPercent(f32),
    FlatDef(f32),
    HpPercent(f32),
    FlatHp(f32),
    CritRate(f32),
    CritDmg(f32),
    Em(f32),
    Er(f32),
    PyroDmg(f32),
    HydroDmg(f32),
    DendroDmg(f32),
    ElectroDmg(f32),
    AnemoDmg(f32),
    CryoDmg(f32),
    GeoDmg(f32),
    PhysicalDmg(f32),
}

impl Default for Stat {
    fn default() -> Self {
        Stat::AtkPercent(0.0)
    }
}

impl AffectStats for Stat {
    fn affect_base(&self, stats: &mut IntermeditaryStats) {
        match *self {
            Stat::AtkPercent(val) => stats.atk_bonus += val,
            Stat::FlatAtk(val) => stats.flat_atk += val,
            Stat::DefPercent(val) => stats.def_bonus += val,
            Stat::FlatDef(val) => stats.flat_def += val,
            Stat::HpPercent(val) => stats.hp_bonus += val,
            Stat::FlatHp(val) => stats.flat_hp += val,
            Stat::CritRate(val) => stats.crit_rate += val,
            Stat::CritDmg(val) => stats.crit_dmg += val,
            Stat::Em(val) => stats.em += val,
            Stat::Er(val) => stats.er += val,
            Stat::PyroDmg(val) => stats.pyro_dmg += val,
            Stat::HydroDmg(val) => stats.hyrdo_dmg += val,
            Stat::DendroDmg(val) => stats.dendro_dmg += val,
            Stat::ElectroDmg(val) => stats.electro_dmg += val,
            Stat::AnemoDmg(val) => stats.anemo_dmg += val,
            Stat::CryoDmg(val) => stats.cryo_dmg += val,
            Stat::GeoDmg(val) => stats.geo_dmg += val,
            Stat::PhysicalDmg(val) => stats.physical_dmg += val,
        }
    }

    fn affect_buff(&self, _: &CharacterStats, _: &mut CharacterStats) {}
}

#[repr(u8)]
pub enum Element {
    Pyro,
    Hyrdo,
    Dendro,
    Electro,
    Anemo,
    Cryo,
    Geo,
    Physical,
}
