import { invoke } from "@tauri-apps/api/core";
import type {
  AppInfo,
  AttributeScope,
  ChromeProfileCandidate,
  FilterFacet,
  ImportOutcome,
  KvField,
  KvFieldOption,
  KvFieldType,
  LaunchResult,
  ProfileDetail,
  ProfileFilter,
  ProfileSummary,
  ChannelRow,
} from "./types";

export const api = {
  getAppInfo: () => invoke<AppInfo>("get_app_info"),
  listDetectedChromeProfiles: () =>
    invoke<ChromeProfileCandidate[]>("list_detected_chrome_profiles"),
  importChromeProfiles: (dirNames: string[]) =>
    invoke<ImportOutcome[]>("import_chrome_profiles", { dirNames }),
  createProfile: (name: string, email: string | null) =>
    invoke<ProfileSummary>("create_profile", { name, email }),
  listProfiles: (filter: ProfileFilter) =>
    invoke<ProfileSummary[]>("list_profiles", { filter }),
  getProfile: (id: string) => invoke<ProfileDetail>("get_profile", { id }),
  launchProfile: (id: string) => invoke<LaunchResult>("launch_profile", { id }),
  deleteProfile: (id: string) => invoke<void>("delete_profile", { id }),

  listFilterFields: (scope?: AttributeScope) =>
    invoke<KvField[]>("list_filter_fields", { scope: scope ?? null }),
  createFilterField: (name: string, fieldType: KvFieldType, scope: AttributeScope) =>
    invoke<KvField>("create_filter_field", { name, fieldType, scope }),
  setFilterFieldScope: (id: number, scope: AttributeScope) =>
    invoke<void>("set_filter_field_scope", { id, scope }),
  renameFilterField: (id: number, name: string) =>
    invoke<void>("rename_filter_field", { id, name }),
  deleteFilterField: (id: number) =>
    invoke<void>("delete_filter_field", { id }),
  setFilterFieldShowInFilter: (id: number, showInFilter: boolean) =>
    invoke<void>("set_filter_field_show_in_filter", { id, showInFilter }),
  setFilterFieldShowInCard: (id: number, showInCard: boolean) =>
    invoke<void>("set_filter_field_show_in_card", { id, showInCard }),
  createFilterFieldOption: (fieldId: number, name: string) =>
    invoke<KvFieldOption>("create_filter_field_option", { fieldId, name }),
  deleteFilterFieldOption: (id: number) =>
    invoke<void>("delete_filter_field_option", { id }),
  setProfileFieldValue: (profileId: string, fieldId: number, value: string) =>
    invoke<void>("set_profile_field_value", { profileId, fieldId, value }),
  listFilterFacets: () => invoke<FilterFacet[]>("list_filter_facets"),

  addChannelRow: (profileId: string) =>
    invoke<ChannelRow>("add_channel_row", { profileId }),
  deleteChannelRow: (rowId: number) =>
    invoke<void>("delete_channel_row", { rowId }),
  setChannelCell: (rowId: number, fieldId: number, value: string) =>
    invoke<void>("set_channel_cell", { rowId, fieldId, value }),
};

export function errorMessage(error: unknown): string {
  if (typeof error === "string") return error;
  if (error instanceof Error) return error.message;
  return String(error);
}
