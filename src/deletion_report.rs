#[derive(PartialEq, Clone)]
pub struct DeletionReport {
    pub profiles_deleted: usize,
    pub profiles_errored: usize,
}
