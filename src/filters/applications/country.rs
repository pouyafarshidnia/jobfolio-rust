use laravel::db::Condition;

use crate::filters::Filter;
use crate::models::Application;

pub struct CountryFilter(pub Option<i64>);

impl Filter for CountryFilter {
    fn condition(&self) -> Option<Condition> {
        let country_id = self.0?;

        Some(Application::country_id.eq(country_id))
    }
}
