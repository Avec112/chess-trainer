//! The starter course: the Openings to learn first.

use serde::Deserialize;

use crate::{ContentError, Opening};

/// The ids of the Openings in the course, in the order they are taught. Empty
/// if there is no course.
#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Course {
    openings: Vec<String>,
}

impl Course {
    pub(crate) fn read(file: &str, register: &[Opening]) -> Result<Self, ContentError> {
        let course: Self = toml::from_str(file)?;
        for (index, id) in course.openings.iter().enumerate() {
            if !register.iter().any(|opening| opening.id == *id) {
                return Err(ContentError::UnknownCourseOpening {
                    opening: id.clone(),
                });
            }
            if course.openings[..index].contains(id) {
                return Err(ContentError::DuplicateCourseOpening {
                    opening: id.clone(),
                });
            }
        }
        Ok(course)
    }

    /// The Openings in the course, in order.
    pub(crate) fn openings<'a>(
        &self,
        register: &'a [Opening],
    ) -> impl Iterator<Item = &'a Opening> {
        let find = |id: &String| register.iter().find(|opening| opening.id == *id);
        self.openings.iter().filter_map(find)
    }

    /// The Opening's place in the course, counted from 1.
    pub(crate) fn number(&self, opening_id: &str) -> Option<usize> {
        let index = self.openings.iter().position(|id| id == opening_id)?;
        Some(index + 1)
    }
}
