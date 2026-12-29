//! The starter course: the Openings to learn first.

use std::collections::HashSet;

use serde::{Deserialize, Serialize};

use crate::{ContentError, Opening};

/// The Opening the player learns against 1. e4 in the course.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AgainstE4 {
    /// The one `course.toml` has.
    #[default]
    ScandinavianDefense,
    CaroKannDefense,
}

impl AgainstE4 {
    const ALL: [Self; 2] = [Self::ScandinavianDefense, Self::CaroKannDefense];

    /// The id of the Opening. It is also the name it is stored under, and the
    /// same as in the UI.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::ScandinavianDefense => "scandinavian-defense",
            Self::CaroKannDefense => "caro-kann-defense",
        }
    }

    pub(crate) fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|opening| opening.name() == name)
    }
}

/// The places in the course, in the order they are taught. Each holds the ids
/// of the Openings that share it. Empty if there is no course.
#[derive(Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Course {
    openings: Vec<Vec<String>>,
}

impl Course {
    pub(crate) fn read(file: &str, register: &[Opening]) -> Result<Self, ContentError> {
        let course: Self = toml::from_str(file)?;
        if let Some(index) = course.openings.iter().position(Vec::is_empty) {
            return Err(ContentError::EmptyCoursePlace { place: index + 1 });
        }
        let mut listed = HashSet::new();
        for id in course.openings.iter().flatten() {
            if !register.iter().any(|opening| opening.id == *id) {
                return Err(ContentError::UnknownCourseOpening {
                    opening: id.clone(),
                });
            }
            if !listed.insert(id) {
                return Err(ContentError::DuplicateCourseOpening {
                    opening: id.clone(),
                });
            }
        }
        Ok(course)
    }

    /// The course with the Opening the player has chosen against 1. e4.
    pub(crate) fn against_e4(&self, chosen: AgainstE4) -> Self {
        let mut course = self.clone();
        for id in course.openings.iter_mut().flatten() {
            if id == AgainstE4::default().name() {
                *id = chosen.name().to_owned();
            }
        }
        course
    }

    /// The Openings in each place, in order.
    pub(crate) fn places<'a>(
        &self,
        register: &'a [Opening],
    ) -> impl Iterator<Item = Vec<&'a Opening>> {
        let find = |id: &String| register.iter().find(|opening| opening.id == *id);
        let places = self.openings.iter();
        places.map(move |ids| ids.iter().filter_map(find).collect())
    }

    /// The Opening's place in the course, counted from 1.
    pub(crate) fn number(&self, opening_id: &str) -> Option<usize> {
        let mut places = self.openings.iter();
        let index = places.position(|ids| ids.iter().any(|id| id == opening_id))?;
        Some(index + 1)
    }
}
