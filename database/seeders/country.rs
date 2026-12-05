use laravel::db::seeder;
use laravel::model::create;

use crate::models::{Country, CountryEnum};

#[seeder(without_events)]
pub async fn country() -> laravel::Result<()> {
    for &country in CountryEnum::all() {
        create!(Country {
            name: country.label(),
            flag: country,
        })
        .await?;
    }

    Ok(())
}
