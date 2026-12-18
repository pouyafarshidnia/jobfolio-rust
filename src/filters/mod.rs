use laravel::db::Condition;

pub mod applications;

pub trait Filter {
    fn condition(&self) -> Option<Condition>;
}
