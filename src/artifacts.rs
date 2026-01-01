use crate::stats::{AffectStats, CharacterStats, IntermeditaryStats, Stat};

pub struct Artifact {
    pub set: ArtifactSet,
    pub main_stat: Stat,
    pub sub_stat: [Option<Stat>; 4],
}

impl AffectStats for Artifact {
    fn affect_base(&self, stats: &mut IntermeditaryStats) {
        self.main_stat.affect_base(stats);
        self.sub_stat
            .iter()
            .filter_map(|x| match x {
                Some(val) => Some(val),
                None => None,
            })
            .for_each(|x| x.affect_base(stats));
    }

    fn affect_buff(&self, base_stats: &CharacterStats, buff_stats: &mut CharacterStats) {
        todo!()
    }
}

#[repr(u8)]
#[derive(Eq, Hash, PartialEq)]
pub enum ArtifactSet {
    Crimson,
}

pub trait ArtifactSetBonus: AffectStats {
    fn enum_version(&self) -> ArtifactSet;

    fn set_count(&mut self, count: usize);

    fn get_count(&mut self) -> usize;

    fn increment_count(&mut self) {
        let count = self.get_count();
        self.set_count(count + 1);
    }
}

#[derive(Default)]
pub struct CrimsonWitch {
    pub count: usize,
    pub two_set_enable: bool,
    pub four_set_enable: bool,
}

impl ArtifactSetBonus for CrimsonWitch {
    fn enum_version(&self) -> ArtifactSet {
        ArtifactSet::Crimson
    }

    fn get_count(&mut self) -> usize {
        self.count
    }

    fn set_count(&mut self, count: usize) {
        self.count = count;
    }
}

impl AffectStats for CrimsonWitch {
    fn affect_base(&self, stats: &mut IntermeditaryStats) {
        if self.two_set_enable && self.count >= 2 {
            stats.pyro_dmg += 0.15
        }
        if self.four_set_enable && self.count >= 4 {
            stats.pyro_dmg += 0.075
        }
    }

    fn affect_buff(&self, base_stats: &CharacterStats, buff_stats: &mut CharacterStats) {}
}
