use std::sync::Arc;
use axum::extract::FromRef;
use sqlx::PgPool;
use gas_calc_backend::config::Config;

#[derive(Clone, FromRef)]
pub struct Appstate {
    pub config: Arc<Config>,
    pub db: PgPool,
    pub mileage_service: MileageService<MileageRepo>,
}

impl Appstate {
    pub fn new(config: Config, pool: PgPool) -> Self {
        let mileage_repo = MileageRepo::new(pool.clone());

        Self {
            config: Arc::new(config),
            db: pool,
            mileage_service: MileageService::new(mileage_repo),
        }
    }
}