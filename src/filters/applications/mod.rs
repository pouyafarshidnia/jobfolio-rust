use crate::filters::Filter;
use crate::http::handlers::applications::ApplicationFilterQuery;

pub mod applied_at;
pub mod country;
pub mod search;
pub mod status;

pub use applied_at::AppliedAtFilter;
pub use country::CountryFilter;
pub use search::SearchFilter;
pub use status::StatusFilter;

pub fn collect(params: &ApplicationFilterQuery) -> Vec<Box<dyn Filter + '_>> {
    vec![
        Box::new(SearchFilter(params.search.as_deref())),
        Box::new(StatusFilter(params.status.as_deref())),
        Box::new(CountryFilter(params.country_id)),
        Box::new(AppliedAtFilter(params.applied_at)),
    ]
}
