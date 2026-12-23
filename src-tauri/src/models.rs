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
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cloud_id: Option<String>,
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
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cloud_id: Option<String>,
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
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cloud_id: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChannelRow {
    pub id: i64,
    pub name: String,
    pub url: String,
    pub position: i64,
    pub attributes: Vec<ChannelCell>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cloud_id: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfileDetail {
    pub profile: ProfileSummary,
    pub pengelola: Vec<String>,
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


#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CloudStatus {
    pub configured: bool,
    pub logged_in: bool,
    pub server_url: String,
    pub email: Option<String>,
    pub device_id: String,
    pub operator_label: String,
    pub last_revision: i64,
    pub last_sync_at: Option<i64>,
}

#[derive(Debug, Default, Clone, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct CloudSelector {
    pub pengelola: Vec<String>,
    pub gmail: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CloudCatalogChannelRow {
    pub cloud_id: String,
    pub name: String,
    pub url: String,
    pub position: i64,
    pub attributes: std::collections::HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CloudCatalogProfile {
    pub cloud_id: String,
    pub name: String,
    pub email: Option<String>,
    pub account_key: String,
    pub pengelola: Vec<String>,
    pub local_profile_id: Option<String>,
    pub has_local_folder: bool,
    pub channel_count: usize,
    pub attributes: std::collections::HashMap<String, String>,
    pub card_fields: Vec<ProfileCardField>,
    pub channel_rows: Vec<CloudCatalogChannelRow>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CloudCatalogPreview {
    pub revision: i64,
    pub total: usize,
    pub matched_local: usize,
    pub cloud_only: usize,
    pub fields: Vec<KvField>,
    pub profiles: Vec<CloudCatalogProfile>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CloudImportResult {
    pub revision: i64,
    pub profiles: usize,
    pub channel_rows: usize,
    pub definitions: usize,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CloudSyncResult {
    pub skipped: bool,
    pub revision: i64,
    pub pushed: usize,
    pub pulled: usize,
    pub conflicts: usize,
    pub message: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalProfileMigrationItem {
    pub profile_id: String,
    pub name: String,
    pub email: Option<String>,
    pub data_dir: String,
    pub has_local_folder: bool,
    pub cloud_profile_id: Option<String>,
    pub cloud_linked: bool,
    pub account_key: Option<String>,
    pub migration_needed: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalMigrationOverview {
    pub cloud_configured: bool,
    pub logged_in: bool,
    pub pending_profiles: usize,
    pub pending_attributes: usize,
    pub profiles: Vec<LocalProfileMigrationItem>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CloudMigrationResult {
    pub created_attributes: usize,
    pub created_profiles: usize,
    pub created_channels: usize,
    pub pending_profiles: usize,
    pub revision: i64,
    pub message: Option<String>,
}
