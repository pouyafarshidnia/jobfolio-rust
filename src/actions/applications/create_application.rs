use laravel::container::singleton;
use laravel::model::create;

use crate::http::handlers::applications::StoreApplication;
use crate::models::{Application, ApplicationStatus, JobType, SalaryType, User};

pub struct CreateApplication;

#[singleton]
async fn create_application() -> laravel::Result<CreateApplication> {
    Ok(CreateApplication)
}

impl CreateApplication {
    pub async fn handle(&self, user: &User, input: StoreApplication) -> laravel::Result<Application> {
        let applied_at = input.applied_at.at(0, 0, 0, 0).in_tz("UTC")?;
        let salary_type = SalaryType::try_from(input.salary_type).map_err(laravel::Error::msg)?;
        let job_type = JobType::try_from(input.job_type).map_err(laravel::Error::msg)?;

        create!(Application {
            user_id: user.id,
            country_id: input.country_id,
            company: &input.company,
            position: &input.position,
            currency: input.currency,
            salary: input.salary,
            salary_type,
            job_type,
            link: &input.link,
            status: ApplicationStatus::Pending,
            applied_at,
        })
        .await
    }
}
