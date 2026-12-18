use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::actions::countries::AddCountry;
use crate::http::resources::CountryOptionsResource;
use crate::models::{Country, CountryEnum};

#[laravel::input]
#[validate(authenticated)]
pub struct StoreCountry {
    #[validate(required, unique(Country::flag))]
    pub flag: CountryEnum,
}

pub async fn index() -> laravel::Result<Page> {
    let countries = Country::query().order_by(Country::name.asc()).get().await?;
    let country_options = CountryOptionsResource::collection(CountryEnum::all());

    Ok(inertia::render(
        "Countries/Index",
        props! {
            countries,
            countryOptions => country_options,
        },
    ))
}

pub async fn store(add_country: Inject<AddCountry>, Valid(form): Valid<StoreCountry>) -> laravel::Result<Redirect> {
    add_country.handle(form.flag).await?;

    Ok(Redirect::back())
}
