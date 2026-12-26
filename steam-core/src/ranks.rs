use std::sync::OnceLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum RankKind {
    Tiered,
    Rating,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RankEntry {
    pub value: String,
    pub family: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RankTemplate {
    pub id: &'static str,
    pub label: &'static str,
    pub kind: RankKind,
    pub ranks: Vec<RankEntry>,
    pub max_rating: Option<u32>,
}

pub const DEFAULT_TEMPLATE: &str = "marvel-rivals";

pub const MAX_PREMIER_RATING: u32 = 50_000;

pub const UNRANKED: &str = "Unranked";

// ! Saved by earlier versions: template, former value, current one.
const RENAMED: [(&str, &str, &str); 1] = [(DEFAULT_TEMPLATE, "Top 500", "One Above All")];

fn marvel_ranks() -> Vec<RankEntry> {
    let mut ranks = vec![unranked()];
    for family in [
        "Bronze",
        "Silver",
        "Gold",
        "Platinum",
        "Diamond",
        "Grandmaster",
        "Celestial",
    ] {
        for division in [3, 2, 1] {
            ranks.push(entry(
                &format!("{family} {division}"),
                &family.to_lowercase(),
            ));
        }
    }
    ranks.push(entry("Eternity", "eternity"));
    ranks.push(entry("One Above All", "one-above-all"));
    ranks
}

fn overwatch_ranks() -> Vec<RankEntry> {
    let mut ranks = vec![unranked()];
    for family in [
        "Bronze",
        "Silver",
        "Gold",
        "Platinum",
        "Emerald",
        "Diamond",
        "Master",
        "Grandmaster",
        "Champion",
    ] {
        for division in [5, 4, 3, 2, 1] {
            ranks.push(entry(
                &format!("{family} {division}"),
                &family.to_lowercase(),
            ));
        }
    }
    ranks.push(entry("Top 500", "top-500"));
    ranks
}

fn cs2_ranks() -> Vec<RankEntry> {
    let mut ranks = vec![unranked()];
    for (label, family) in [
        ("Silver I", "silver-1"),
        ("Silver II", "silver-2"),
        ("Silver III", "silver-3"),
        ("Silver IV", "silver-4"),
        ("Silver Elite", "silver-elite"),
        ("Silver Elite Master", "silver-elite-master"),
        ("Gold Nova I", "gold-nova-1"),
        ("Gold Nova II", "gold-nova-2"),
        ("Gold Nova III", "gold-nova-3"),
        ("Gold Nova Master", "gold-nova-master"),
        ("Master Guardian I", "master-guardian-1"),
        ("Master Guardian II", "master-guardian-2"),
        ("Master Guardian Elite", "master-guardian-elite"),
        (
            "Distinguished Master Guardian",
            "distinguished-master-guardian",
        ),
        ("Legendary Eagle", "legendary-eagle"),
        ("Legendary Eagle Master", "legendary-eagle-master"),
        ("Supreme Master First Class", "supreme-master-first-class"),
        ("Global Elite", "global-elite"),
    ] {
        ranks.push(entry(label, family));
    }
    ranks
}

fn unranked() -> RankEntry {
    entry(UNRANKED, "")
}

fn entry(value: &str, family: &str) -> RankEntry {
    RankEntry {
        value: value.to_string(),
        family: family.to_string(),
    }
}

pub fn templates() -> &'static [RankTemplate] {
    static TEMPLATES: OnceLock<Vec<RankTemplate>> = OnceLock::new();
    TEMPLATES.get_or_init(|| {
        vec![
            RankTemplate {
                id: DEFAULT_TEMPLATE,
                label: "Marvel Rivals",
                kind: RankKind::Tiered,
                ranks: marvel_ranks(),
                max_rating: None,
            },
            RankTemplate {
                id: "overwatch",
                label: "Overwatch",
                kind: RankKind::Tiered,
                ranks: overwatch_ranks(),
                max_rating: None,
            },
            RankTemplate {
                id: "cs2",
                label: "Counter-Strike 2",
                kind: RankKind::Tiered,
                ranks: cs2_ranks(),
                max_rating: None,
            },
            RankTemplate {
                id: "cs2-premier",
                label: "Counter-Strike 2 (Premier)",
                kind: RankKind::Rating,
                ranks: Vec::new(),
                max_rating: Some(MAX_PREMIER_RATING),
            },
        ]
    })
}

pub fn template(id: &str) -> Option<&'static RankTemplate> {
    templates().iter().find(|template| template.id == id)
}

pub fn normalize(template_id: &str, value: &str) -> String {
    let Some(template) = template(template_id) else {
        return UNRANKED.to_string();
    };
    let collapsed = collapse(value);
    let resolved = RENAMED
        .iter()
        .find(|(id, former, _)| *id == template_id && former.eq_ignore_ascii_case(&collapsed))
        .map_or(collapsed.as_str(), |(_, _, current)| current);

    match template.kind {
        RankKind::Tiered => template
            .ranks
            .iter()
            .find(|entry| entry.value.eq_ignore_ascii_case(resolved))
            .map(|entry| entry.value.clone())
            .unwrap_or_else(|| UNRANKED.to_string()),
        RankKind::Rating => match rating(resolved) {
            Some(rating) => rating.to_string(),
            None => UNRANKED.to_string(),
        },
    }
}

pub fn family(template_id: &str, value: &str) -> String {
    template(template_id)
        .and_then(|template| {
            template
                .ranks
                .iter()
                .find(|entry| entry.value.eq_ignore_ascii_case(value))
        })
        .map(|entry| entry.family.clone())
        .unwrap_or_default()
}

// ! Not the digits of any text: the ranks of the other games end with one too.
pub fn rating(value: &str) -> Option<u32> {
    value
        .parse::<u32>()
        .ok()
        .map(|number| number.min(MAX_PREMIER_RATING))
}

fn collapse(value: &str) -> String {
    value.split_whitespace().collect::<Vec<_>>().join(" ")
}
