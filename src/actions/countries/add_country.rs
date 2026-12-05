use laravel::container::singleton;
use laravel::model::create;

use crate::models::{Country, CountryEnum};

pub struct AddCountry;

#[singleton]
async fn add_country() -> laravel::Result<AddCountry> {
    Ok(AddCountry)
}

impl AddCountry {
    pub async fn handle(&self, flag: CountryEnum) -> laravel::Result<Country> {
        create!(Country {
            name: flag.label(),
            flag,
        })
        .await
    }
}
