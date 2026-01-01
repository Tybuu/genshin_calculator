use std::{collections::HashMap, ops::Add};

use calcs::{
    artifacts::{Artifact, ArtifactSet, ArtifactSetBonus, CrimsonWitch},
    character::{Character, HuTaoBuilder, HuTaoN1Builder, HuTaoState, Talent},
    runner::{Enemy, Runner},
    stats::{AffectStats, CharacterStats, IntermeditaryStats, Stat},
    weapons::{DragonBaneState, Weapon},
};

fn main() {
    let character = HuTaoBuilder::default()
        .enable_a4()
        .set_level(90)
        .set_ascension(6)
        .build();
    let weapon = Weapon {
        base_atk: 454.0,
        sub_stat: Stat::Em(221.0),
        weapon_effect: DragonBaneState { passive: true },
    };

    let flower = Artifact {
        set: ArtifactSet::Crimson,
        main_stat: Stat::FlatHp(4780.0),
        sub_stat: [None; 4],
    };
    let plume = Artifact {
        set: ArtifactSet::Crimson,
        main_stat: Stat::FlatAtk(311.0),
        sub_stat: [None; 4],
    };
    let sands = Artifact {
        set: ArtifactSet::Crimson,
        main_stat: Stat::HpPercent(0.4660),
        sub_stat: [None; 4],
    };
    let goblet = Artifact {
        set: ArtifactSet::Crimson,
        main_stat: Stat::PyroDmg(0.4660),
        sub_stat: [None; 4],
    };
    let circlet = Artifact {
        set: ArtifactSet::Crimson,
        main_stat: Stat::CritRate(0.3110),
        sub_stat: [None; 4],
    };

    let mut crimson_set = CrimsonWitch {
        count: 0,
        two_set_enable: true,
        four_set_enable: true,
    };

    let talent = HuTaoN1Builder::default().set_level(9).build();
    let mut runner = Runner::default();
    runner.add_set(&mut crimson_set);
    // runner.set_reaction(calcs::runner::Reaction::ReverseMelt);
    let res = runner.run(
        character,
        weapon,
        &[flower, plume, sands, goblet, circlet],
        talent,
        Enemy::default(),
    );

    println!("Final Damage: {}", res);
}
