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
  | "angka"
  | "date"
  | "datetime"
  | "option"
  | "multioption"
  | "tags"
  | "label";

export const FIELD_TYPE_LABELS: Record<KvFieldType, string> = {
  str: "Teks",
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
}

export interface ChannelRow {
  id: number;
  position: number;
  cells: ChannelCell[];
}

export interface ProfileDetail {
  profile: ProfileSummary;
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
