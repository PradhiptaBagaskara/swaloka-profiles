use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    pub data_dir: String,
    pub profiles_dir: String,
    pub db_path: String,
    pub chrome_user_data_dir: Option<String>,
    pub chrome_executable: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChromeProfileCandidate {
    pub dir_name: String,
    pub name: String,
    pub email: Option<String>,
    pub path: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportOutcome {
    pub source_dir: String,
    pub profile_id: Option<String>,
    pub name: Option<String>,
    pub email: Option<String>,
    pub warnings: Vec<String>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfileSummary {
    pub id: String,
    pub name: String,
    pub email: Option<String>,
    pub source_dir: Option<String>,
    pub data_dir: String,
    pub created_at: i64,
    pub last_launched_at: Option<i64>,
    pub card_fields: Vec<ProfileCardField>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfileCardField {
    pub field_id: i64,
    pub name: String,
    pub field_type: String,
    pub value: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KvFieldOption {
    pub id: i64,
    pub field_id: i64,
    pub name: String,
    pub position: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KvField {
    pub id: i64,
    pub name: String,
    pub field_type: String,
    pub position: i64,
    pub is_builtin: bool,
    pub builtin_key: Option<String>,
    pub show_in_filter: bool,
    pub show_in_card: bool,
    pub scope: String,
    pub options: Vec<KvFieldOption>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfileFieldValue {
    pub id: i64,
    pub name: String,
    pub field_type: String,
    pub position: i64,
    pub is_builtin: bool,
    pub builtin_key: Option<String>,
    pub show_in_filter: bool,
    pub options: Vec<KvFieldOption>,
    pub value: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FilterFacetValue {
    pub value: String,
    pub profile_count: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FilterFacet {
    pub field_id: i64,
    pub field_name: String,
    pub field_type: String,
    pub scope: String,
    pub values: Vec<FilterFacetValue>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChannelCell {
    pub field_id: i64,
    pub value: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChannelRow {
    pub id: i64,
    pub position: i64,
    pub cells: Vec<ChannelCell>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfileDetail {
    pub profile: ProfileSummary,
    pub fields: Vec<ProfileFieldValue>,
    pub channel_fields: Vec<KvField>,
    pub channel_rows: Vec<ChannelRow>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FieldFilterSelection {
    pub field_id: i64,
    pub values: Vec<String>,
}

#[derive(Debug, Default, Clone, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ProfileFilter {
    pub query: Option<String>,
    pub filters: Vec<FieldFilterSelection>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LaunchResult {
    pub launched: bool,
    pub message: Option<String>,
}
