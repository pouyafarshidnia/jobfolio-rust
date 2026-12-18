use laravel::db::{Decode, JsonElement, Nullable, Row, Value};
use laravel::model::{Faker, IntoCreate, create, factory, model, update};
use laravel::prelude::*;
use laravel::time::Timestamp;

macro_rules! integer_enum {
    (
        $(#[$meta:meta])*
        pub enum $name:ident {
            $($variant:ident = $value:literal => $label:literal),+ $(,)?
        }
    ) => {
        $(#[$meta])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        #[repr(i8)]
        pub enum $name {
            $($variant = $value,)+
        }

        impl $name {
            pub const fn label(self) -> &'static str {
                match self {
                    $(Self::$variant => $label,)+
                }
            }
        }

        impl TryFrom<i8> for $name {
            type Error = String;

            fn try_from(value: i8) -> Result<Self, Self::Error> {
                match value {
                    $($value => Ok(Self::$variant),)+
                    other => Err(format!("invalid {} value: {other}", stringify!($name))),
                }
            }
        }

        impl serde::Serialize for $name {
            fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                serializer.serialize_i8(*self as i8)
            }
        }

        impl<'de> serde::Deserialize<'de> for $name {
            fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                let value = i8::deserialize(deserializer)?;
                Self::try_from(value).map_err(serde::de::Error::custom)
            }
        }

        impl Decode for $name {
            fn decode(row: &Row, index: usize) -> laravel::Result<Self> {
                let value = i8::decode(row, index)?;
                Self::try_from(value).map_err(laravel::Error::msg)
            }
        }

        impl JsonElement for $name {}

        impl Nullable for $name {
            fn null() -> Value<'static> {
                Value::SmallInteger(None)
            }
        }

        impl From<$name> for Value<'_> {
            fn from(value: $name) -> Self {
                Value::SmallInteger(Some(value as i8 as i16))
            }
        }

        impl From<&$name> for Value<'_> {
            fn from(value: &$name) -> Self {
                Value::SmallInteger(Some(*value as i8 as i16))
            }
        }

        impl From<&&$name> for Value<'_> {
            fn from(value: &&$name) -> Self {
                Value::SmallInteger(Some(**value as i8 as i16))
            }
        }
    };
}

integer_enum! {
    pub enum SalaryType {
        Monthly = 1 => "Monthly",
        Yearly = 2 => "Yearly",
        Hourly = 3 => "Hourly",
    }
}

integer_enum! {
    pub enum JobType {
        Hybrid = 1 => "Hybrid",
        Onsite = 2 => "Onsite",
        Remote = 3 => "Remote",
    }
}

integer_enum! {
    pub enum ApplicationStatus {
        Processing = 1 => "Processing",
        Approved = 2 => "Approved",
        Pending = 3 => "Pending",
        Rejected = -1 => "Rejected",
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize, Enum)]
#[serde(rename_all = "UPPERCASE")]
pub enum Currency {
    Usd,
    Eur,
    Gbp,
    Amd,
    Cad,
    Aud,
}

impl Currency {
    pub const fn all() -> &'static [Self] {
        &[Self::Usd, Self::Eur, Self::Gbp, Self::Amd, Self::Cad, Self::Aud]
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Usd => "USD",
            Self::Eur => "EUR",
            Self::Gbp => "GBP",
            Self::Amd => "AMD",
            Self::Cad => "CAD",
            Self::Aud => "AUD",
        }
    }

    pub const fn symbol(self) -> &'static str {
        match self {
            Self::Usd => "$",
            Self::Eur => "€",
            Self::Gbp => "£",
            Self::Amd => "֏",
            Self::Cad => "C$",
            Self::Aud => "A$",
        }
    }
}

impl ApplicationStatus {
    pub const fn all() -> &'static [Self] {
        &[Self::Pending, Self::Processing, Self::Approved, Self::Rejected]
    }

    pub const fn key(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Processing => "processing",
            Self::Approved => "approved",
            Self::Rejected => "rejected",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        match key {
            "pending" => Some(Self::Pending),
            "processing" => Some(Self::Processing),
            "approved" => Some(Self::Approved),
            "rejected" => Some(Self::Rejected),
            _ => None,
        }
    }
}

#[model]
pub struct Application {
    pub id: i64,
    pub user_id: i64,
    pub country_id: i64,
    pub company: String,
    pub position: String,
    pub currency: Option<Currency>,
    pub salary: Option<i32>,
    pub salary_type: SalaryType,
    pub job_type: JobType,
    pub link: String,
    pub status: ApplicationStatus,
    pub applied_at: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Application {
    pub async fn process(&mut self) -> laravel::Result<()> {
        self.set_status(ApplicationStatus::Processing).await
    }

    pub async fn approve(&mut self) -> laravel::Result<()> {
        self.set_status(ApplicationStatus::Approved).await
    }

    pub async fn reject(&mut self) -> laravel::Result<()> {
        self.set_status(ApplicationStatus::Rejected).await
    }

    async fn set_status(&mut self, status: ApplicationStatus) -> laravel::Result<()> {
        let application = self;
        update!(application { status }).await?;

        Ok(())
    }
}

#[factory(Application)]
pub struct ApplicationFactory;

impl ApplicationFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Application> {
        let currency = *fake.pick(Currency::all());
        let salary_type = *fake.pick(&[SalaryType::Monthly, SalaryType::Yearly, SalaryType::Hourly]);
        let job_type = *fake.pick(&[JobType::Hybrid, JobType::Onsite, JobType::Remote]);
        let status = *fake.pick(&[
            ApplicationStatus::Pending,
            ApplicationStatus::Processing,
            ApplicationStatus::Approved,
            ApplicationStatus::Rejected,
        ]);

        create!(Application {
            user_id: 1,
            country_id: 1,
            company: fake.company(),
            position: fake.words(2),
            currency,
            salary: fake.number(500..=15000),
            salary_type,
            job_type,
            link: fake.url(),
            status,
            applied_at: laravel::now(),
        })
    }
}
