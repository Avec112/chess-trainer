//! What others have published about an Opening, for players who choose one.

use serde::{Deserialize, Serialize};

use crate::{ContentError, Level, Opening};

/// Where every assessment is published. The app opens links in the player's
/// browser, so they only lead to sites on a fixed list.
const ASSESSMENT_SITE: &str = "https://taketaketake.com/openings/";

/// The sources that recommend Openings for beginners, and where they do it.
const RECOMMENDATION_SITES: [(&str, &str); 4] = [
    ("Chess.com", "https://www.chess.com/article/view/"),
    ("Chessreps", "https://www.chessreps.com/openings/"),
    ("Theoria", "https://theoriachess.app/articles/"),
    ("365Chess", "https://www.365chess.com/view/"),
];

/// How hard an Opening is to learn, in the words of the one who assessed it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum LearningCurve {
    Easy,
    EasyToMedium,
    Moderate,
    ModerateToHigh,
    High,
    /// Easy to start, but hard to master.
    EasyToStart,
}

impl LearningCurve {
    fn is_at_most_moderate(self) -> bool {
        match self {
            Self::Easy | Self::EasyToMedium | Self::Moderate | Self::EasyToStart => true,
            Self::ModerateToHigh | Self::High => false,
        }
    }
}

/// The lowest Level an Opening suits. The rule is ours, but it builds only on
/// what the sources say. `None` if they say nothing.
pub(crate) fn suits(opening: &Opening) -> Option<Level> {
    let curve = opening.assessment.as_ref().map(|it| it.learning_curve);
    let is_hard = curve.is_some_and(|curve| !curve.is_at_most_moderate());
    match (is_hard, opening.recommendations.len()) {
        (true, 0) => Some(Level::Experienced),
        (true, _) => Some(Level::Improving),
        (false, 0) => curve.map(|_| Level::Improving),
        (false, 1) => Some(Level::Improving),
        (false, _) => Some(Level::Beginner),
    }
}

/// Whether an Opening is for a higher Level than this. One that the sources say
/// nothing about waits until the highest.
pub(crate) fn is_for_later(opening: &Opening, level: Level) -> bool {
    suits(opening).unwrap_or(Level::Experienced) > level
}

/// What a named author at Take Take Take says about an Opening.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all(serialize = "camelCase"), deny_unknown_fields)]
pub struct Assessment {
    pub author: String,
    pub learning_curve: LearningCurve,
    /// The lowest and the highest rating the Opening suits.
    pub ratings: [u32; 2],
    /// The address of the assessment.
    pub page: String,
}

impl Assessment {
    pub(crate) fn check(self, opening: &str) -> Result<Self, ContentError> {
        let opening = opening.to_owned();
        if !is_page_on(ASSESSMENT_SITE, &self.page) {
            return Err(ContentError::UnknownAssessmentSite { opening });
        }
        if self.author.trim().is_empty() {
            return Err(ContentError::MissingAuthor { opening });
        }
        if self.ratings[0] >= self.ratings[1] {
            return Err(ContentError::UnorderedRatings { opening });
        }
        Ok(self)
    }
}

/// A source that recommends an Opening for beginners.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Recommendation {
    /// The name of the source.
    pub source: String,
    /// The address of the recommendation.
    pub page: String,
}

/// Names the source of each address.
pub(crate) fn recommendations(
    pages: Vec<String>,
    opening: &str,
) -> Result<Vec<Recommendation>, ContentError> {
    let mut recommendations: Vec<Recommendation> = vec![];
    for page in pages {
        let site = RECOMMENDATION_SITES
            .iter()
            .find(|(_, site)| is_page_on(site, &page));
        let opening = opening.to_owned();
        let Some(&(name, _)) = site else {
            return Err(ContentError::UnknownRecommendationSite { opening, page });
        };
        if recommendations.iter().any(|by| by.source == name) {
            return Err(ContentError::DuplicateRecommendation { opening, name });
        }
        recommendations.push(Recommendation {
            source: name.to_owned(),
            page,
        });
    }
    Ok(recommendations)
}

/// Whether an address leads to a page below the address of a site.
pub(crate) fn is_page_on(site: &str, address: &str) -> bool {
    address
        .strip_prefix(site)
        .is_some_and(|page| !page.is_empty())
}
