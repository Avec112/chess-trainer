//! The starter course: the Openings to learn first.

use std::collections::HashSet;

use serde::Deserialize;

use crate::{ContentError, Opening};

/// The places in the course, in the order they are taught. Each holds the ids
/// of the Openings that share it. Empty if there is no course.
#[derive(Default, Deserialize)]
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
