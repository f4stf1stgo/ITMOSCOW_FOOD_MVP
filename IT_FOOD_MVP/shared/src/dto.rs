use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: Uuid,
    pub tag: String,
    pub exp: usize,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct VerifyQrRequest {
    pub qr_token: String,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum VerifyQrResponse {
    Ok {
        student_name: String,
        group: String,
        items: Vec<String>,
        shift: String,
        container: String,
    },
    AlreadyUsed,
    Expired,
    OutsideWindow,
    NotPresent,
    AllergenConflict { dish: String, allergen: String },
    WrongTag,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct QuestionnaireRequest {
    pub allergies: Vec<String>,
    pub liked: Vec<String>,
    pub disliked: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AdjustRequest {
    pub run_id: Uuid,
    pub action: AdjustAction,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum AdjustAction {
    Swap { assignment_id: Uuid, new_dish_id: Uuid },
    Remove { assignment_id: Uuid },
    Add { assignment_id: Uuid, dish_id: Uuid },
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ConfirmRequest {
    pub run_id: Uuid,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AttendanceRecordDto {
    pub student_id: Uuid,
    pub group_id: Uuid,
    pub stream_id: Uuid,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AttendanceRequest {
    pub date: NaiveDate,
    pub present: Vec<AttendanceRecordDto>,
}
