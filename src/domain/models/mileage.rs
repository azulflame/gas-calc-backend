pub struct Trip {
    from: String,
    to: String,
    distance: f64,
    amount: Option<f64>,
    round_trip: Option<i64>,
}