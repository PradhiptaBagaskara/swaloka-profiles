import type { ChannelRow, FilterFacet, KvField, KvFieldType } from "./types";

export interface ChannelFilterSelection {
  fieldId: number;
  value: string;
}

function cellValue(row: ChannelRow, fieldId: number): string {
  return row.attributes.find((cell) => cell.fieldId === fieldId)?.value ?? "";
}

function parseMultiValue(value: string): string[] {
  if (!value) return [];
  try {
    const parsed = JSON.parse(value);
    if (Array.isArray(parsed)) {
      return parsed.filter((item): item is string => typeof item === "string");
    }
  } catch {
    // abaikan nilai tidak valid
  }
  return [];
}

function parseTagValue(value: string): string[] {
  if (!value) return [];
  return value
    .split(",")
    .map((tag) => tag.trim())
    .filter((tag) => tag.length > 0);
}

function rowValuesForField(fieldType: KvFieldType, raw: string): string[] {
  switch (fieldType) {
    case "option":
    case "str":
    case "password":
    case "angka":
    case "date":
    case "datetime": {
      const trimmed = raw.trim();
      return trimmed ? [trimmed] : [];
    }
    case "multioption":
    case "label":
      return parseMultiValue(raw);
    case "tags":
      return parseTagValue(raw);
    default:
      return [];
  }
}

export function buildChannelFacets(fields: KvField[], rows: ChannelRow[]): FilterFacet[] {
  const facets: FilterFacet[] = [];
  for (const field of fields) {
    if (!field.showInFilter) continue;
    const values: FilterFacet["values"] = [];
    if (
      field.fieldType === "option" ||
      field.fieldType === "multioption" ||
      field.fieldType === "label"
    ) {
      const rowsByValue = new Map<string, Set<number>>();
      for (const row of rows) {
        const raw = cellValue(row, field.id);
        const rowValues =
          field.fieldType === "option"
            ? [raw.trim()].filter((value) => value.length > 0)
            : parseMultiValue(raw);
        const seen = new Set<string>();
        for (const name of rowValues) {
          const lower = name.trim().toLowerCase();
          if (!lower || seen.has(lower)) continue;
          seen.add(lower);
          const owners = rowsByValue.get(lower) ?? new Set<number>();
          owners.add(row.id);
          rowsByValue.set(lower, owners);
        }
      }
      for (const option of field.options) {
        values.push({
          value: option.name,
          profileCount: rowsByValue.get(option.name.toLowerCase())?.size ?? 0,
        });
      }
    } else if (
      field.fieldType === "str" ||
      field.fieldType === "password" ||
      field.fieldType === "angka" ||
      field.fieldType === "date" ||
      field.fieldType === "datetime"
    ) {
      const counts = new Map<string, { display: string; rows: Set<number> }>();
      for (const row of rows) {
        const raw = cellValue(row, field.id).trim();
        if (!raw) continue;
        const lower = raw.toLowerCase();
        const entry = counts.get(lower) ?? { display: raw, rows: new Set<number>() };
        entry.rows.add(row.id);
        counts.set(lower, entry);
      }
      const list = Array.from(counts.values()).sort((a, b) =>
        a.display.toLowerCase().localeCompare(b.display.toLowerCase()),
      );
      for (const item of list) {
        values.push({ value: item.display, profileCount: item.rows.size });
      }
    } else if (field.fieldType === "tags") {
      const counts = new Map<string, { display: string; rows: Set<number> }>();
      for (const row of rows) {
        const seen = new Set<string>();
        for (const tag of parseTagValue(cellValue(row, field.id))) {
          const lower = tag.toLowerCase();
          if (!lower || seen.has(lower)) continue;
          seen.add(lower);
          const entry = counts.get(lower) ?? { display: tag, rows: new Set<number>() };
          entry.rows.add(row.id);
          counts.set(lower, entry);
        }
      }
      const list = Array.from(counts.values()).sort((a, b) =>
        a.display.toLowerCase().localeCompare(b.display.toLowerCase()),
      );
      for (const item of list) {
        values.push({ value: item.display, profileCount: item.rows.size });
      }
    }
    facets.push({
      fieldId: field.id,
      fieldName: field.name,
      fieldType: field.fieldType,
      scope: "channel",
      values,
    });
  }
  return facets;
}

export function filterChannelRows(
  rows: ChannelRow[],
  fields: KvField[],
  selections: ChannelFilterSelection[],
): ChannelRow[] {
  if (selections.length === 0) return rows;
  const fieldById = new Map(fields.map((field) => [field.id, field]));
  const grouped = new Map<number, Set<string>>();
  for (const selection of selections) {
    const set = grouped.get(selection.fieldId) ?? new Set<string>();
    set.add(selection.value.toLowerCase());
    grouped.set(selection.fieldId, set);
  }
  return rows.filter((row) => {
    for (const [fieldId, selected] of grouped) {
      const field = fieldById.get(fieldId);
      if (!field) return false;
      const values = rowValuesForField(field.fieldType, cellValue(row, fieldId)).map(
        (value) => value.trim().toLowerCase(),
      );
      if (!values.some((value) => selected.has(value))) return false;
    }
    return true;
  });
}

export function channelRowMatchesSearch(row: ChannelRow, query: string): boolean {
  const needle = query.trim().toLowerCase();
  if (!needle) return true;
  return (
    row.name.toLowerCase().includes(needle) ||
    row.url.toLowerCase().includes(needle) ||
    row.attributes.some((cell) => cell.value.toLowerCase().includes(needle))
  );
}
