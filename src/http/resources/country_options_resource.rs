use crate::models::CountryEnum;

#[derive(serde::Serialize)]
pub struct CountryOptionsResource {
    pub code: &'static str,
    pub name: &'static str,
    pub flag: &'static str,
}

impl CountryOptionsResource {
    pub fn from(country: CountryEnum) -> Self {
        Self {
            code: country.code(),
            name: country.label(),
            flag: country.flag(),
        }
    }

    pub fn collection(countries: &[CountryEnum]) -> Vec<Self> {
        countries.iter().copied().map(Self::from).collect()
    }
}
