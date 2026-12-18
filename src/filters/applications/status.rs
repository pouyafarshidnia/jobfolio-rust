use laravel::db::Condition;

use crate::filters::Filter;
use crate::models::{Application, ApplicationStatus};

pub struct StatusFilter<'a>(pub Option<&'a str>);

impl Filter for StatusFilter<'_> {
    fn condition(&self) -> Option<Condition> {
        let status = self.0.and_then(ApplicationStatus::from_key)?;

        Some(Application::status.eq(status))
    }
}
