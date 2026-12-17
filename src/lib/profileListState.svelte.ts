export interface SelectedFilter {
  fieldId: number;
  value: string;
}

interface PersistedProfileListState {
  searchQuery: string;
  selectedFilters: SelectedFilter[];
}

const STORAGE_KEY = "swaloka.profileList.state";

function loadState(): PersistedProfileListState {
  const fallback: PersistedProfileListState = {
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
      ? parsed.selectedFilters.filter((entry): entry is SelectedFilter => {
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

const initialState = loadState();

export const profileListState: PersistedProfileListState = $state(initialState);

export function persistProfileListState() {
  try {
    sessionStorage.setItem(
      STORAGE_KEY,
      JSON.stringify({
        searchQuery: profileListState.searchQuery,
        selectedFilters: profileListState.selectedFilters.map((selection) => ({
          ...selection,
        })),
      }),
    );
  } catch {
    // abaikan bila sessionStorage tidak tersedia
  }
}
