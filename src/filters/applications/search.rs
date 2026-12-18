use laravel::db::Condition;

use crate::filters::Filter;
use crate::models::Application;

pub struct SearchFilter<'a>(pub Option<&'a str>);

impl Filter for SearchFilter<'_> {
    fn condition(&self) -> Option<Condition> {
        let term = self.0.map(str::trim).filter(|s| !s.is_empty())?;

        Some(Application::company.contains(term))
    }
}
