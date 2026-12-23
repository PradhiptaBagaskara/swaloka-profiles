export interface AppInfo {
  dataDir: string;
  profilesDir: string;
  dbPath: string;
  chromeUserDataDir: string | null;
  chromeExecutable: string | null;
}

export interface ChromeProfileCandidate {
  dirName: string;
  name: string;
  email: string | null;
  path: string;
}

export interface ImportOutcome {
  sourceDir: string;
  profileId: string | null;
  name: string | null;
  email: string | null;
  warnings: string[];
  error: string | null;
}

export interface ProfileCardField {
  fieldId: number;
  name: string;
  fieldType: KvFieldType;
  value: string;
}

export interface ProfileSummary {
  id: string;
  name: string;
  email: string | null;
  sourceDir: string | null;
  dataDir: string;
  createdAt: number;
  lastLaunchedAt: number | null;
  cardFields: ProfileCardField[];
}

export type KvFieldType =
  | "str"
  | "password"
  | "angka"
  | "date"
  | "datetime"
  | "option"
  | "multioption"
  | "tags"
  | "label";

export const FIELD_TYPE_LABELS: Record<KvFieldType, string> = {
  str: "Teks",
  password: "Password",
  angka: "Angka",
  date: "Tanggal",
  datetime: "Tanggal & waktu",
  option: "Pilihan tunggal",
  multioption: "Pilihan banyak",
  tags: "Tags",
  label: "Label",
};

export interface KvFieldOption {
  id: number;
  fieldId: number;
  name: string;
  position: number;
}

export type AttributeScope = "profile" | "channel";

export interface KvField {
  id: number;
  name: string;
  fieldType: KvFieldType;
  position: number;
  isBuiltin: boolean;
  builtinKey: string | null;
  showInFilter: boolean;
  showInCard: boolean;
  scope: AttributeScope;
  options: KvFieldOption[];
  cloudId?: string;
}

export interface ProfileFieldValue {
  id: number;
  name: string;
  fieldType: KvFieldType;
  position: number;
  isBuiltin: boolean;
  builtinKey: string | null;
  showInFilter: boolean;
  options: KvFieldOption[];
  value: string;
  cloudId?: string;
}

export interface FilterFacetValue {
  value: string;
  profileCount: number;
}

export interface FilterFacet {
  fieldId: number;
  fieldName: string;
  fieldType: KvFieldType;
  scope: AttributeScope;
  values: FilterFacetValue[];
}

export interface FieldFilterSelection {
  fieldId: number;
  values: string[];
}

export interface ChannelCell {
  fieldId: number;
  value: string;
  cloudId?: string;
}

export interface ChannelRow {
  id: number;
  name: string;
  url: string;
  position: number;
  attributes: ChannelCell[];
  cloudId?: string;
}

export interface ProfileDetail {
  profile: ProfileSummary;
  pengelola: string[];
  fields: ProfileFieldValue[];
  channelFields: KvField[];
  channelRows: ChannelRow[];
}

export interface ProfileFilter {
  query?: string;
  filters: FieldFilterSelection[];
}

export interface LaunchResult {
  launched: boolean;
  message: string | null;
}

export interface CloudStatus {
  configured: boolean;
  loggedIn: boolean;
  serverUrl: string;
  email: string | null;
  deviceId: string;
  operatorLabel: string;
  lastRevision: number;
  lastSyncAt: number | null;
}

export interface CloudSelector {
  pengelola: string[];
  gmail: string[];
}

export interface CloudCatalogChannelRow {
  cloudId: string;
  name: string;
  url: string;
  position: number;
  attributes: Record<string, string>;
}

export interface CloudCatalogProfile {
  cloudId: string;
  name: string;
  email: string | null;
  accountKey: string;
  pengelola: string[];
  localProfileId: string | null;
  hasLocalFolder: boolean;
  channelCount: number;
  attributes: Record<string, string>;
  cardFields: ProfileCardField[];
  channelRows: CloudCatalogChannelRow[];
}

export interface CloudCatalogPreview {
  revision: number;
  total: number;
  matchedLocal: number;
  cloudOnly: number;
  fields: KvField[];
  profiles: CloudCatalogProfile[];
}

export interface CloudImportResult {
  revision: number;
  profiles: number;
  channelRows: number;
  definitions: number;
}

export interface CloudSyncResult {
  skipped: boolean;
  revision: number;
  pushed: number;
  pulled: number;
  conflicts: number;
  message: string | null;
}

export interface LocalProfileMigrationItem {
  profileId: string;
  name: string;
  email: string | null;
  dataDir: string;
  hasLocalFolder: boolean;
  cloudProfileId: string | null;
  cloudLinked: boolean;
  accountKey: string | null;
  migrationNeeded: boolean;
}

export interface LocalMigrationOverview {
  cloudConfigured: boolean;
  loggedIn: boolean;
  pendingProfiles: number;
  pendingAttributes: number;
  profiles: LocalProfileMigrationItem[];
}

export interface CloudMigrationResult {
  createdAttributes: number;
  createdProfiles: number;
  createdChannels: number;
  pendingProfiles: number;
  revision: number;
  message: string | null;
}
