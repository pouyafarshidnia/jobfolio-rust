use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::ToSpan;
use laravel::time::civil::Date;

use crate::models::{Application, ApplicationStatus, User};

#[laravel::query]
pub struct DashboardQuery {
    pub year: Option<i16>,
}

#[derive(serde::Serialize)]
pub struct DashboardStats {
    pub pending: u64,
    pub processing: u64,
    pub rejected: u64,
    pub today: u64,
}

#[derive(serde::Serialize)]
pub struct MonthlyApplications {
    pub month: i8,
    pub total: u64,
}

#[laravel::auth::page(home)]
pub async fn show(
    Authenticated(user): Authenticated<User>,
    Query(query): Query<DashboardQuery>,
) -> laravel::Result<Page> {
    let today = laravel::time::today();
    let selected_year = query.year.unwrap_or_else(|| today.year());

    let today_start = today.at(0, 0, 0, 0).in_tz("UTC")?;
    let today_end = today.checked_add(1.day())?.at(0, 0, 0, 0).in_tz("UTC")?;

    let pending = Application::query()
        .filter(Application::user_id.eq(user.id) & Application::status.eq(ApplicationStatus::Pending))
        .count()
        .await?;

    let processing = Application::query()
        .filter(Application::user_id.eq(user.id) & Application::status.eq(ApplicationStatus::Processing))
        .count()
        .await?;

    let rejected = Application::query()
        .filter(Application::user_id.eq(user.id) & Application::status.eq(ApplicationStatus::Rejected))
        .count()
        .await?;

    let applied_today = Application::query()
        .filter(
            Application::user_id.eq(user.id)
                & Application::applied_at.ge(&today_start)
                & Application::applied_at.lt(&today_end),
        )
        .count()
        .await?;

    let year_start = Date::new(selected_year, 1, 1)?.at(0, 0, 0, 0).in_tz("UTC")?;
    let year_end = Date::new(selected_year + 1, 1, 1)?.at(0, 0, 0, 0).in_tz("UTC")?;

    let yearly_apps = Application::query()
        .filter(
            Application::user_id.eq(user.id)
                & Application::applied_at.ge(&year_start)
                & Application::applied_at.lt(&year_end),
        )
        .get()
        .await?;

    let mut month_counts = [0u64; 12];
    for app in yearly_apps {
        let month_index = (app.applied_at.in_tz("UTC")?.month() - 1) as usize;
        if let Some(slot) = month_counts.get_mut(month_index) {
            *slot += 1;
        }
    }

    let monthly: Vec<MonthlyApplications> = month_counts
        .into_iter()
        .enumerate()
        .map(|(idx, total)| MonthlyApplications {
            month: (idx + 1) as i8,
            total,
        })
        .collect();

    let stats = DashboardStats {
        pending,
        processing,
        rejected,
        today: applied_today,
    };

    Ok(inertia::render(
        "Dashboard",
        props! {
            user,
            stats,
            monthly,
            year => selected_year,
        },
    ))
}
