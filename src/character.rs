use crate::stats::{AffectStats, CharacterStats, Element, IntermeditaryStats, Stat};

#[derive(Debug)]
pub struct Character<T: AffectStats> {
    pub name: &'static str,
    pub level: u32,
    pub base_atk: f32,
    pub base_hp: f32,
    pub base_def: f32,
    pub bonus_attribute: Stat,
    pub effect: T,
}

impl<T: AffectStats> AffectStats for Character<T> {
    fn affect_base(&self, stats: &mut IntermeditaryStats) {
        self.bonus_attribute.affect_base(stats);
        self.effect.affect_base(stats);
    }

    fn affect_buff(&self, base_stats: &CharacterStats, buff_stats: &mut CharacterStats) {
        self.effect.affect_buff(base_stats, buff_stats);
    }
}

#[derive(Default)]
struct BaseStats {
    five_star: bool,
    level: u32,
    ascension_level: usize,
    atk: f32,
    ascension_atk: f32,
    def: f32,
    ascension_def: f32,
    hp: f32,
    ascension_hp: f32,
    bonus: Stat,
}

impl BaseStats {
    fn get_bonus(&self) -> Stat {
        const BONUS_ACENSION_MULTIPLIER: [f32; 7] = [0.0, 0.0, 1.0, 2.0, 2.0, 3.0, 4.0];
        let bonus_acension_mult = BONUS_ACENSION_MULTIPLIER[self.ascension_level];
        match self.bonus {
            Stat::AtkPercent(_) => {
                let base = if self.five_star { 0.072 } else { 0.060 };
                Stat::AtkPercent(base * bonus_acension_mult)
            }
            Stat::DefPercent(_) => {
                let base = if self.five_star { 0.072 } else { 0.060 };
                Stat::DefPercent(base * bonus_acension_mult)
            }
            Stat::HpPercent(_) => {
                let base = if self.five_star { 0.090 } else { 0.075 };
                Stat::HpPercent(base * bonus_acension_mult)
            }
            Stat::CritRate(_) => {
                let base = if self.five_star {
                    0.048
                } else {
                    panic!("4 stars don't have bonus crit stats!")
                };
                Stat::CritRate(base * bonus_acension_mult)
            }
            Stat::CritDmg(_) => {
                let base = if self.five_star {
                    0.096
                } else {
                    panic!("4 stars don't have bonus crit stats!")
                };
                Stat::CritDmg(base * bonus_acension_mult)
            }
            Stat::Em(_) => {
                let base = if self.five_star { 28.8 } else { 24.0 };
                Stat::Em(base * bonus_acension_mult)
            }
            Stat::Er(_) => {
                let base = if self.five_star { 0.08 } else { 0.067 };
                Stat::Er(base * bonus_acension_mult)
            }
            Stat::PyroDmg(_) => {
                let base = if self.five_star { 0.072 } else { 0.060 };
                Stat::PyroDmg(base * bonus_acension_mult)
            }
            Stat::HydroDmg(_) => {
                let base = if self.five_star { 0.072 } else { 0.060 };
                Stat::HydroDmg(base * bonus_acension_mult)
            }
            Stat::DendroDmg(_) => {
                let base = if self.five_star { 0.072 } else { 0.060 };
                Stat::DendroDmg(base * bonus_acension_mult)
            }
            Stat::ElectroDmg(_) => {
                let base = if self.five_star { 0.072 } else { 0.060 };
                Stat::ElectroDmg(base * bonus_acension_mult)
            }
            Stat::AnemoDmg(_) => {
                let base = if self.five_star { 0.072 } else { 0.060 };
                Stat::AnemoDmg(base * bonus_acension_mult)
            }
            Stat::CryoDmg(_) => {
                let base = if self.five_star { 0.072 } else { 0.060 };
                Stat::CryoDmg(base * bonus_acension_mult)
            }
            Stat::GeoDmg(_) => {
                let base = if self.five_star { 0.072 } else { 0.060 };
                Stat::GeoDmg(base * bonus_acension_mult)
            }
            Stat::PhysicalDmg(_) => {
                let base = if self.five_star { 0.090 } else { 0.075 };
                Stat::PhysicalDmg(base * bonus_acension_mult)
            }
            _ => panic!("Invalid Scaling for getting base stats!"),
        }
    }

    fn into_character<T: AffectStats>(self, name: &'static str, effect: T) -> Character<T> {
        const ACENSION_MULTIPLIER: [f32; 7] = [
            0.0,
            38.0 / 182.0,
            65.0 / 182.0,
            101.0 / 182.0,
            128.0 / 182.0,
            155.0 / 182.0,
            1.0,
        ];

        let level_base = (100.0 + 9.0 * self.level as f32) / 109.0;
        let acension_mult = ACENSION_MULTIPLIER[self.ascension_level];

        let factor = 10.0_f32.powi(3);
        let level_mult = if self.five_star {
            ((level_base * ((1900.0 + self.level as f32) / 1901.0)) * factor).round() / factor
        } else {
            (level_base * factor).round() / factor
        };
        let base_atk = self.atk * level_mult + (self.ascension_atk * acension_mult);
        let base_def = self.def * level_mult + (self.ascension_def * acension_mult);
        let base_hp = self.hp * level_mult + (self.ascension_hp * acension_mult);
        let bonus_attribute = self.get_bonus();
        Character {
            name,
            level: self.level,
            base_atk,
            base_hp,
            base_def,
            bonus_attribute,
            effect,
        }
    }
}

pub struct Talent {
    scalings: Vec<Stat>,
    pub element: Element,
}

impl Talent {
    pub fn damage(&self, stats: &CharacterStats) -> f32 {
        let mut total = 0.0;
        for scaling in &self.scalings {
            match *scaling {
                Stat::AtkPercent(val) => total += val * stats.atk,
                Stat::DefPercent(val) => total += val * stats.def,
                Stat::HpPercent(val) => total += val * stats.hp,
                Stat::Em(val) => total += val * stats.em,
                rest => panic!("Talent doesn't scale with {:?}", rest),
            }
        }
        total
    }

    pub fn get_bonus(&self, stats: &CharacterStats) -> f32 {
        match self.element {
            Element::Pyro => stats.pyro_dmg,
            Element::Hyrdo => stats.hyrdo_dmg,
            Element::Dendro => stats.dendro_dmg,
            Element::Electro => stats.electro_dmg,
            Element::Anemo => stats.anemo_dmg,
            Element::Cryo => stats.cryo_dmg,
            Element::Geo => stats.geo_dmg,
            Element::Physical => stats.physical_dmg,
        }
    }
}

pub struct HuTaoN1Builder {
    level: usize,
}

impl Default for HuTaoN1Builder {
    fn default() -> Self {
        Self { level: 1 }
    }
}

impl HuTaoN1Builder {
    pub fn set_level(mut self, level: usize) -> Self {
        self.level = level;
        self
    }

    pub fn build(self) -> Talent {
        const SCALINGS: [f32; 11] = [
            0.469, 0.501, 0.533, 0.575, 0.607, 0.645, 0.693, 0.741, 0.789, 0.836, 0.884,
        ];

        Talent {
            scalings: vec![Stat::AtkPercent(SCALINGS[self.level - 1])],
            element: Element::Pyro,
        }
    }
}

#[derive(Default, Debug)]
pub struct HuTaoState {
    a4: bool,
}

impl AffectStats for HuTaoState {
    fn affect_base(&self, stats: &mut IntermeditaryStats) {
        if self.a4 {
            stats.pyro_dmg += 0.33
        }
    }

    fn affect_buff(&self, base_stats: &CharacterStats, buff_stats: &mut CharacterStats) {
        buff_stats.atk += base_stats.hp * 0.0596;
    }
}

pub struct HuTaoBuilder {
    base_stats: BaseStats,
    state: HuTaoState,
}

impl Default for HuTaoBuilder {
    fn default() -> Self {
        Self {
            base_stats: BaseStats {
                five_star: true,
                level: 1,
                ascension_level: 0,
                atk: 8.2859,
                ascension_atk: 34.0239,
                def: 68.2062,
                ascension_def: 280.098,
                hp: 1210.7164,
                ascension_hp: 4971.856,
                bonus: Stat::CritDmg(0.0),
            },
            state: Default::default(),
        }
    }
}

impl HuTaoBuilder {
    pub fn enable_a4(mut self) -> Self {
        self.state.a4 = true;
        self
    }

    pub fn set_level(mut self, level: u32) -> Self {
        self.base_stats.level = level;
        self
    }

    pub fn set_ascension(mut self, ascension: usize) -> Self {
        self.base_stats.ascension_level = ascension;
        self
    }

    pub fn build(self) -> Character<HuTaoState> {
        self.base_stats.into_character("Hu Tao", self.state)
    }
}
