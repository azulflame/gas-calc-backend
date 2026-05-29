


pub async fn create_mileage(
State(service): State<MileageService<MileageRepo>>,
ValidatedJson(payload): ValidatedJson<MileageSaveRequest>
) -> AppResult<(StatusCode, Json<CreateMileageResponse>)> {
Ok((StatusCode::CREATED, Json(CreateMileageResponse {})))
}