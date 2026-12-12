use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("applications", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.foreign_id("country_id").constrained().cascade_on_delete();
            table.string("company");
            table.string("position");
            table.string("currency").nullable();
            table.small_integer("salary").nullable();
            table.tiny_integer("salary_type");
            table.tiny_integer("job_type");
            table.string("link");
            table.tiny_integer("status");
            table.timestamp("applied_at");
            table.timestamps();
        })
        .await
}
