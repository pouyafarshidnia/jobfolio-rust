use laravel::container::singleton;
use laravel::model::update;

use crate::http::handlers::applications::StoreApplication;
use crate::models::{Application, JobType, SalaryType};

pub struct UpdateApplication;

#[singleton]
async fn update_application() -> laravel::Result<UpdateApplication> {
    Ok(UpdateApplication)
}

impl UpdateApplication {
    pub async fn handle(
        &self,
        mut application: Application,
        input: StoreApplication,
    ) -> laravel::Result<()> {
        let applied_at = input.applied_at.at(0, 0, 0, 0).in_tz("UTC")?;
        let salary_type = SalaryType::try_from(input.salary_type).map_err(laravel::Error::msg)?;
        let job_type = JobType::try_from(input.job_type).map_err(laravel::Error::msg)?;

        update!(application {
            country_id: input.country_id,
            company: &input.company,
            position: &input.position,
            currency: input.currency,
            salary: input.salary,
            salary_type,
            job_type,
            link: &input.link,
            applied_at,
        })
        .await?;

        Ok(())
    }
}
