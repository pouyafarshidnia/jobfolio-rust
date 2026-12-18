use laravel::db::Condition;
use laravel::time::ToSpan;
use laravel::time::civil::Date;

use crate::filters::Filter;
use crate::models::Application;

pub struct AppliedAtFilter(pub Option<Date>);

impl Filter for AppliedAtFilter {
    fn condition(&self) -> Option<Condition> {
        let date = self.0?;
        let start = date.at(0, 0, 0, 0).in_tz("UTC").ok()?;
        let end = date.checked_add(1.day()).ok()?.at(0, 0, 0, 0).in_tz("UTC").ok()?;

        Some(Application::applied_at.ge(start) & Application::applied_at.lt(end))
    }
}
