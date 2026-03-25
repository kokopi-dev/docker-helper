pub mod languages;
pub mod storages;

pub struct ServiceOption {
    pub id:    &'static str,
    pub label: &'static str,
    pub hint:  &'static str,
}
