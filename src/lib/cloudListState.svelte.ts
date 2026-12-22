export interface CloudSelectedFilter {
  fieldId: number;
  value: string;
}

interface PersistedCloudListState {
  searchQuery: string;
  selectedFilters: CloudSelectedFilter[];
}

const STORAGE_KEY = "swaloka.cloudList.state";

function loadState(): PersistedCloudListState {
  const fallback: PersistedCloudListState = {
    searchQuery: "",
    selectedFilters: [],
  };
  try {
    const raw = sessionStorage.getItem(STORAGE_KEY);
    if (!raw) return fallback;
    const parsed = JSON.parse(raw) as {
      searchQuery?: unknown;
      selectedFilters?: unknown;
    };
    const searchQuery =
      typeof parsed.searchQuery === "string" ? parsed.searchQuery : "";
    const selectedFilters = Array.isArray(parsed.selectedFilters)
      ? parsed.selectedFilters.filter((entry): entry is CloudSelectedFilter => {
          if (!entry || typeof entry !== "object") return false;
          const candidate = entry as Record<string, unknown>;
          return (
            typeof candidate.fieldId === "number" &&
            typeof candidate.value === "string"
          );
        })
      : [];
    return { searchQuery, selectedFilters };
  } catch {
    return fallback;
  }
}

export const cloudListState: PersistedCloudListState = $state(loadState());

export function persistCloudListState() {
  try {
    sessionStorage.setItem(
      STORAGE_KEY,
      JSON.stringify({
        searchQuery: cloudListState.searchQuery,
        selectedFilters: cloudListState.selectedFilters.map((selection) => ({
          ...selection,
        })),
      }),
    );
  } catch {
    // abaikan bila sessionStorage tidak tersedia
  }
}
