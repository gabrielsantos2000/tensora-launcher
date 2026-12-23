//! Regras de XP, níveis e conquistas. Tudo aqui vale só no computador do usuário.

use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum XpKind {
    /// Abrir um projeto clonado no editor ou no agente.
    Open,
    /// Abrir um projeto em uma linguagem nova.
    Language,
    /// Instalar algo de um repositório novo.
    Extension,
}

impl XpKind {
    pub fn id(self) -> &'static str {
        match self {
            XpKind::Open => "open",
            XpKind::Language => "language",
            XpKind::Extension => "extension",
        }
    }

    pub fn points(self) -> i64 {
        match self {
            XpKind::Language => 100,
            XpKind::Open | XpKind::Extension => 50,
        }
    }

    pub fn per_day(self) -> u32 {
        match self {
            XpKind::Language => u32::MAX,
            XpKind::Open | XpKind::Extension => 3,
        }
    }
}

/// Total de XP para chegar a um nível.
pub fn xp_for_level(level: u32) -> i64 {
    let level = i64::from(level);
    50 * level * (level - 1)
}

pub fn level_for(xp: i64) -> u32 {
    (1..)
        .take_while(|level| xp_for_level(*level) <= xp)
        .last()
        .unwrap_or(1)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Rank {
    Novice,
    Scout,
    Explorer,
    Pathfinder,
    Pioneer,
    Architect,
    Master,
    Transcendent,
}

pub fn rank_for(level: u32) -> Rank {
    match level {
        ..=5 => Rank::Novice,
        6..=10 => Rank::Scout,
        11..=20 => Rank::Explorer,
        21..=35 => Rank::Pathfinder,
        36..=50 => Rank::Pioneer,
        51..=75 => Rank::Architect,
        76..=99 => Rank::Master,
        100.. => Rank::Transcendent,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Rarity {
    Common,
    Uncommon,
    Rare,
    Epic,
    Legendary,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Achievement {
    FirstClone,
    Polyglot,
    Collector,
    Archaeologist,
    DoubleAgent,
}

/// Um projeto é antigo para o Arqueólogo depois de 2 anos sem commits.
pub const OLD_PROJECT_SECONDS: i64 = 2 * 365 * 24 * 60 * 60;

impl Achievement {
    pub const ALL: [Achievement; 5] = [
        Achievement::FirstClone,
        Achievement::Polyglot,
        Achievement::Collector,
        Achievement::Archaeologist,
        Achievement::DoubleAgent,
    ];

    /// Gravado no banco: não pode mudar.
    pub fn id(self) -> &'static str {
        match self {
            Achievement::FirstClone => "firstClone",
            Achievement::Polyglot => "polyglot",
            Achievement::Collector => "collector",
            Achievement::Archaeologist => "archaeologist",
            Achievement::DoubleAgent => "doubleAgent",
        }
    }

    pub fn rarity(self) -> Rarity {
        match self {
            Achievement::FirstClone => Rarity::Common,
            Achievement::Polyglot => Rarity::Uncommon,
            Achievement::Collector | Achievement::Archaeologist => Rarity::Rare,
            Achievement::DoubleAgent => Rarity::Legendary,
        }
    }

    pub fn goal(self) -> i64 {
        match self {
            Achievement::FirstClone | Achievement::Archaeologist => 1,
            Achievement::DoubleAgent => 2,
            Achievement::Polyglot => 5,
            Achievement::Collector => 10,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn niveis_seguem_a_tabela_do_spec() {
        let levels = [
            (0, 1),
            (99, 1),
            (100, 2),
            (299, 2),
            (300, 3),
            (1000, 5),
            (4499, 9),
            (4500, 10),
        ];
        for (xp, level) in levels {
            assert_eq!(level_for(xp), level, "{xp} XP");
        }
        assert_eq!(
            (rank_for(5), rank_for(6), rank_for(100)),
            (Rank::Novice, Rank::Scout, Rank::Transcendent)
        );
    }

    #[test]
    fn id_do_banco_e_igual_ao_da_interface() {
        for a in Achievement::ALL {
            assert_eq!(serde_json::to_value(a).unwrap(), a.id());
        }
    }
}
