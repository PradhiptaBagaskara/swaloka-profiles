import { invoke } from "@tauri-apps/api/core";
import type {
  AppInfo,
  AttributeScope,
  ChromeProfileCandidate,
  CloudCatalogChannelRow,
  CloudCatalogPreview,
  CloudImportResult,
  CloudMigrationResult,
  CloudSelector,
  CloudStatus,
  CloudSyncResult,
  FilterFacet,
  ImportOutcome,
  KvField,
  KvFieldOption,
  KvFieldType,
  LaunchResult,
  LocalMigrationOverview,
  LocalProfileMigrationItem,
  ProfileDetail,
  ProfileFilter,
  ProfileSummary,
  ChannelRow,
} from "./types";

function notifyLocalChange() {
  if (typeof window !== "undefined") {
    window.dispatchEvent(new CustomEvent("swaloka:local-changed"));
  }
}

export const api = {
  getAppInfo: () => invoke<AppInfo>("get_app_info"),
  listDetectedChromeProfiles: () =>
    invoke<ChromeProfileCandidate[]>("list_detected_chrome_profiles"),
  importChromeProfiles: async (dirNames: string[]) => {
    const result = await invoke<ImportOutcome[]>("import_chrome_profiles", { dirNames });
    notifyLocalChange();
    return result;
  },
  createProfile: async (name: string, email: string | null) => {
    const result = await invoke<ProfileSummary>("create_profile", { name, email });
    notifyLocalChange();
    return result;
  },
  listProfiles: (filter: ProfileFilter) =>
    invoke<ProfileSummary[]>("list_profiles", { filter }),
  getProfile: (id: string) => invoke<ProfileDetail>("get_profile", { id }),
  launchProfile: (id: string) => invoke<LaunchResult>("launch_profile", { id }),
  deleteProfile: async (id: string) => {
    await invoke<void>("delete_profile", { id });
    notifyLocalChange();
  },

  listFilterFields: (scope?: AttributeScope) =>
    invoke<KvField[]>("list_filter_fields", { scope: scope ?? null }),
  createFilterField: async (name: string, fieldType: KvFieldType, scope: AttributeScope) => {
    const result = await invoke<KvField>("create_filter_field", { name, fieldType, scope });
    notifyLocalChange();
    return result;
  },
  setFilterFieldScope: async (id: number, scope: AttributeScope) => {
    await invoke<void>("set_filter_field_scope", { id, scope });
    notifyLocalChange();
  },
  renameFilterField: async (id: number, name: string) => {
    await invoke<void>("rename_filter_field", { id, name });
    notifyLocalChange();
  },
  deleteFilterField: async (id: number) => {
    await invoke<void>("delete_filter_field", { id });
    notifyLocalChange();
  },
  setFilterFieldShowInFilter: async (id: number, showInFilter: boolean) => {
    await invoke<void>("set_filter_field_show_in_filter", { id, showInFilter });
    notifyLocalChange();
  },
  setFilterFieldShowInCard: async (id: number, showInCard: boolean) => {
    await invoke<void>("set_filter_field_show_in_card", { id, showInCard });
    notifyLocalChange();
  },
  createFilterFieldOption: async (fieldId: number, name: string) => {
    const result = await invoke<KvFieldOption>("create_filter_field_option", { fieldId, name });
    notifyLocalChange();
    return result;
  },
  deleteFilterFieldOption: async (id: number) => {
    await invoke<void>("delete_filter_field_option", { id });
    notifyLocalChange();
  },
  setProfileFieldValue: async (profileId: string, fieldId: number, value: string) => {
    await invoke<void>("set_profile_field_value", { profileId, fieldId, value });
  },
  listPengelolaOptions: () => invoke<string[]>("list_pengelola_options"),
  setProfilePengelola: async (profileId: string, pengelola: string[]) => {
    await invoke<void>("set_profile_pengelola", { profileId, pengelola });
  },
  listFilterFacets: () => invoke<FilterFacet[]>("list_filter_facets"),

  addChannelRow: async (profileId: string) => {
    return invoke<ChannelRow>("add_channel_row", { profileId });
  },
  deleteChannelRow: async (rowId: number) => {
    await invoke<void>("delete_channel_row", { rowId });
  },
  setChannelCell: async (rowId: number, fieldId: number, value: string) => {
    await invoke<void>("set_channel_cell", { rowId, fieldId, value });
  },
  setChannelName: async (rowId: number, value: string) => {
    await invoke<void>("set_channel_name", { rowId, value });
  },
  setChannelUrl: async (rowId: number, value: string) => {
    await invoke<void>("set_channel_url", { rowId, value });
  },

  cloudStatus: () => invoke<CloudStatus>("cloud_status"),
  setCloudSettings: (serverUrl: string, operatorLabel: string) =>
    invoke<CloudStatus>("set_cloud_settings", { serverUrl, operatorLabel }),
  cloudLogin: (serverUrl: string | null) =>
    invoke<CloudStatus>("cloud_login", { serverUrl }),
  cloudLogout: () => invoke<CloudStatus>("cloud_logout"),
  cloudCatalogPreview: (selector: CloudSelector) =>
    invoke<CloudCatalogPreview>("cloud_catalog_preview", { selector }),
  cloudProfileDetail: (cloudId: string) =>
    invoke<ProfileDetail>("cloud_profile_detail", { cloudId }),
  cloudSetProfileField: async (
    cloudProfileId: string,
    cloudAttrId: string,
    value: string,
  ) => {
    await invoke<void>("cloud_set_profile_field", { cloudProfileId, cloudAttrId, value });
  },
  cloudSetProfilePengelola: async (cloudProfileId: string, pengelola: string[]) => {
    await invoke<void>("cloud_set_profile_pengelola", { cloudProfileId, pengelola });
  },
  cloudSetChannelCell: async (cloudRowId: string, cloudAttrId: string, value: string) => {
    await invoke<void>("cloud_set_channel_cell", { cloudRowId, cloudAttrId, value });
  },
  cloudSetChannelName: async (cloudRowId: string, value: string) => {
    await invoke<void>("cloud_set_channel_name", { cloudRowId, value });
  },
  cloudSetChannelUrl: async (cloudRowId: string, value: string) => {
    await invoke<void>("cloud_set_channel_url", { cloudRowId, value });
  },
  cloudAddChannelRow: (cloudProfileId: string, position: number) =>
    invoke<CloudCatalogChannelRow>("cloud_add_channel_row", { cloudProfileId, position }),
  cloudDeleteChannelRow: async (cloudRowId: string) => {
    await invoke<void>("cloud_delete_channel_row", { cloudRowId });
  },
  cloudImport: (selector: CloudSelector, cloudProfileIds: string[] | null) =>
    invoke<CloudImportResult>("cloud_import", { selector, cloudProfileIds }),
  cloudSyncNow: (auto = false) =>
    invoke<CloudSyncResult>("cloud_sync_now", { auto }),
  cloudLocalMigrationOverview: () =>
    invoke<LocalMigrationOverview>("cloud_local_migration_overview"),
  cloudProfileMigrationStatus: (profileId: string) =>
    invoke<LocalProfileMigrationItem | null>("cloud_profile_migration_status", {
      profileId,
    }),
  cloudMigrateLocal: (profileIds: string[] | null) =>
    invoke<CloudMigrationResult>("cloud_migrate_local", { profileIds }),
};

export function errorMessage(error: unknown): string {
  if (typeof error === "string") return error;
  if (error instanceof Error) return error.message;
  return String(error);
}
