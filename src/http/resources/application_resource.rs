use laravel::time::Timestamp;

use crate::models::{Application, ApplicationStatus, Currency};

#[derive(serde::Serialize)]
pub struct ApplicationResource {
    pub id: i64,
    pub country_id: i64,
    pub company: String,
    pub position: String,
    pub currency: Option<Currency>,
    pub salary: Option<i32>,
    pub salary_type: i8,
    pub job_type: i8,
    pub link: String,
    pub status: &'static str,
    pub status_label: &'static str,
    pub pending: bool,
    pub processing: bool,
    pub approved: bool,
    pub rejected: bool,
    pub applied_at: Timestamp,
}

impl ApplicationResource {
    pub fn from(application: Application) -> Self {
        Self {
            id: application.id,
            country_id: application.country_id,
            company: application.company,
            position: application.position,
            currency: application.currency,
            salary: application.salary,
            salary_type: application.salary_type as i8,
            job_type: application.job_type as i8,
            link: application.link,
            status: application.status.key(),
            status_label: application.status.label(),
            pending: application.status == ApplicationStatus::Pending,
            processing: application.status == ApplicationStatus::Processing,
            approved: application.status == ApplicationStatus::Approved,
            rejected: application.status == ApplicationStatus::Rejected,
            applied_at: application.applied_at,
        }
    }
}
