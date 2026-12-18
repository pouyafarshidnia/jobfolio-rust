use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::civil::Date;

use crate::actions::applications::{CreateApplication, UpdateApplication};
use crate::filters;
use crate::http::resources::ApplicationResource;
use crate::models::{Application, ApplicationStatus, Country, Currency, JobType, SalaryType, User};

#[derive(serde::Serialize)]
struct StatusOption {
    value: &'static str,
    label: &'static str,
}

#[laravel::query]
#[derive(serde::Serialize)]
pub struct ApplicationFilterQuery {
    pub search: Option<String>,
    pub status: Option<String>,
    pub country_id: Option<i64>,
    pub applied_at: Option<Date>,
    #[default = 10]
    pub per_page: u16,
}

impl ApplicationFilterQuery {
    fn per_page(&self) -> u64 {
        match self.per_page {
            10 | 25 | 50 | 100 | 500 => self.per_page as u64,
            _ => 10,
        }
    }
}

#[derive(serde::Serialize)]
struct EnumOption {
    value: i8,
    label: &'static str,
}

#[derive(serde::Serialize)]
struct CurrencyOption {
    value: &'static str,
    label: &'static str,
    symbol: &'static str,
}

#[derive(serde::Serialize)]
struct DbCountryOption {
    id: i64,
    code: &'static str,
    name: String,
    flag: &'static str,
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreApplication {
    #[validate(required, exists(Country::id))]
    pub country_id: i64,
    #[validate(required, max_length(255))]
    pub company: String,
    #[validate(required, max_length(255))]
    pub position: String,
    pub currency: Option<Currency>,
    #[validate(min_value(0))]
    pub salary: Option<i32>,
    #[validate(required)]
    pub salary_type: i8,
    #[validate(required)]
    pub job_type: i8,
    #[validate(required, max_length(255))]
    pub link: String,
    #[validate(required)]
    pub applied_at: Date,
}

pub async fn index(Query(filters): Query<ApplicationFilterQuery>) -> laravel::Result<Page> {
    let mut query = Application::query();
    for filter in filters::applications::collect(&filters) {
        if let Some(condition) = filter.condition() {
            query = query.filter(condition);
        }
    }

    let applications = query
        .order_by(Application::applied_at.desc())
        .order_by(Application::id.desc())
        .paginate(filters.per_page())
        .await?
        .appends(&filters)
        .map(ApplicationResource::from);

    let statuses: Vec<StatusOption> = ApplicationStatus::all()
        .iter()
        .map(|status| StatusOption {
            value: status.key(),
            label: status.label(),
        })
        .collect();

    let countries: Vec<DbCountryOption> = Country::query()
        .order_by(Country::name.asc())
        .get()
        .await?
        .into_iter()
        .map(|country| DbCountryOption {
            id: country.id,
            code: country.flag.code(),
            name: country.name,
            flag: country.flag.flag(),
        })
        .collect();

    let salary_types = [
        EnumOption {
            value: SalaryType::Monthly as i8,
            label: SalaryType::Monthly.label(),
        },
        EnumOption {
            value: SalaryType::Yearly as i8,
            label: SalaryType::Yearly.label(),
        },
        EnumOption {
            value: SalaryType::Hourly as i8,
            label: SalaryType::Hourly.label(),
        },
    ];

    let job_types = [
        EnumOption {
            value: JobType::Hybrid as i8,
            label: JobType::Hybrid.label(),
        },
        EnumOption {
            value: JobType::Onsite as i8,
            label: JobType::Onsite.label(),
        },
        EnumOption {
            value: JobType::Remote as i8,
            label: JobType::Remote.label(),
        },
    ];

    let currencies: Vec<CurrencyOption> = Currency::all()
        .iter()
        .map(|currency| CurrencyOption {
            value: currency.label(),
            label: currency.label(),
            symbol: currency.symbol(),
        })
        .collect();

    Ok(inertia::render(
        "Applications/Index",
        props! {
            applications,
            countries,
            currencies,
            statuses,
            filters,
            salaryTypes => salary_types,
            jobTypes => job_types,
        },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    create_application: Inject<CreateApplication>,
    Valid(form): Valid<StoreApplication>,
) -> laravel::Result<Redirect> {
    create_application.handle(&user, form).await?;

    Ok(Redirect::back())
}

pub async fn update(
    application: Application,
    update_application: Inject<UpdateApplication>,
    Valid(form): Valid<StoreApplication>,
) -> laravel::Result<Redirect> {
    update_application.handle(application, form).await?;

    Ok(Redirect::back())
}

pub async fn process(mut application: Application) -> laravel::Result<Redirect> {
    application.process().await?;

    Ok(Redirect::back())
}

pub async fn approve(mut application: Application) -> laravel::Result<Redirect> {
    application.approve().await?;

    Ok(Redirect::back())
}

pub async fn reject(mut application: Application) -> laravel::Result<Redirect> {
    application.reject().await?;

    Ok(Redirect::back())
}
