<script lang="ts">
  import { onMount } from "svelte";
  import { goto } from "$app/navigation";
  import ProfileList from "$lib/components/ProfileList.svelte";
  import ImportModal from "$lib/components/ImportModal.svelte";
  import CreateProfileModal from "$lib/components/CreateProfileModal.svelte";
  import FilterPopover from "$lib/components/FilterPopover.svelte";
  import { api, errorMessage } from "$lib/api";
  import { showToast } from "$lib/toast.svelte";
  import {
    profileListState,
    persistProfileListState,
  } from "$lib/profileListState.svelte";
  import type {
    FieldFilterSelection,
    FilterFacet,
    ImportOutcome,
    ProfileSummary,
  } from "$lib/types";

  let profiles = $state<ProfileSummary[]>([]);
  let facets = $state<FilterFacet[]>([]);
  let loadingProfiles = $state(false);
  let launchingId = $state<string | null>(null);
  let importOpen = $state(false);
  let createOpen = $state(false);
  let filterPopoverOpen = $state(false);

  let hasFilters = $derived(profileListState.selectedFilters.length > 0);

  function buildApiFilters(
    selections: { fieldId: number; value: string }[],
  ): FieldFilterSelection[] {
    const grouped = new Map<number, string[]>();
    for (const selection of selections) {
      const list = grouped.get(selection.fieldId) ?? [];
      list.push(selection.value);
      grouped.set(selection.fieldId, list);
    }
    return Array.from(grouped.entries()).map(([fieldId, values]) => ({
      fieldId,
      values,
    }));
  }

  async function loadFilterData() {
    try {
      facets = await api.listFilterFacets();
    } catch (e) {
      showToast("error", errorMessage(e));
    }
  }

  async function loadProfiles(query: string, filters: FieldFilterSelection[]) {
    loadingProfiles = true;
    try {
      profiles = await api.listProfiles({
        query: query.trim() ? query.trim() : undefined,
        filters,
      });
    } catch (e) {
      showToast("error", errorMessage(e));
    } finally {
      loadingProfiles = false;
    }
  }

  async function loadProfilesNow() {
    await loadProfiles(
      profileListState.searchQuery,
      buildApiFilters(profileListState.selectedFilters),
    );
  }

  async function refreshAll() {
    await Promise.all([loadFilterData(), loadProfilesNow()]);
  }

  async function launchProfile(id: string) {
    if (launchingId) return;
    launchingId = id;
    try {
      await api.launchProfile(id);
      showToast("success", "Chrome dibuka.");
      await loadProfilesNow();
    } catch (e) {
      showToast("error", errorMessage(e));
    } finally {
      launchingId = null;
    }
  }

  function isSelected(fieldId: number, value: string): boolean {
    return profileListState.selectedFilters.some(
      (selection) => selection.fieldId === fieldId && selection.value === value,
    );
  }

  function toggleFilterValue(fieldId: number, value: string) {
    profileListState.selectedFilters = isSelected(fieldId, value)
      ? profileListState.selectedFilters.filter(
          (selection) => !(selection.fieldId === fieldId && selection.value === value),
        )
      : [...profileListState.selectedFilters, { fieldId, value }];
  }

  function resetField(fieldId: number) {
    profileListState.selectedFilters = profileListState.selectedFilters.filter(
      (selection) => selection.fieldId !== fieldId,
    );
  }

  function facetName(fieldId: number): string {
    return facets.find((facet) => facet.fieldId === fieldId)?.fieldName ?? "Filter";
  }

  function clearFilters() {
    profileListState.selectedFilters = [];
    profileListState.searchQuery = "";
  }

  async function handleImported(outcomes: ImportOutcome[]) {
    const imported = outcomes.filter((outcome) => outcome.profileId);
    const errors = outcomes.filter((outcome) => outcome.error);
    const warnings = outcomes.filter((outcome) => outcome.warnings.length > 0);
    await refreshAll();
    if (imported.length > 0) {
      let text = `${imported.length} profil berhasil diimpor.`;
      if (warnings.length > 0) text += ` ${warnings.length} profil memiliki peringatan.`;
      showToast(errors.length > 0 ? "error" : "success", text);
    } else if (errors.length > 0) {
      showToast("error", `Impor gagal: ${errors[0].error ?? "kesalahan tidak diketahui"}`);
    }
  }

  async function handleCreated(profile: ProfileSummary) {
    createOpen = false;
    await refreshAll();
    showToast("success", `Profil "${profile.name}" berhasil dibuat.`);
    await goto(`/profiles/${profile.id}`);
  }

  $effect(() => {
    const query = profileListState.searchQuery;
    const selections = profileListState.selectedFilters.map((selection) => ({
      ...selection,
    }));
    const timer = setTimeout(() => {
      void loadProfiles(query, buildApiFilters(selections));
    }, 150);
    return () => clearTimeout(timer);
  });

  $effect(() => {
    persistProfileListState();
  });

  onMount(() => {
    void loadFilterData();
    const refreshOnFocus = () => {
      void loadProfilesNow();
    };
    const refreshOnCloudSync = () => {
      void refreshAll();
    };
    window.addEventListener("focus", refreshOnFocus);
    window.addEventListener("swaloka:cloud-synced", refreshOnCloudSync);
    return () => {
      window.removeEventListener("focus", refreshOnFocus);
      window.removeEventListener("swaloka:cloud-synced", refreshOnCloudSync);
    };
  });
</script>

<div class="page">
  <header class="page-header">
    <div>
      <h1>Profil Chrome</h1>
      <p class="page-subtitle">
        Kelola profil Chrome terisolasi beserta filter berbasis field key-value bertipe.
      </p>
    </div>
    <div class="page-actions">
      <button class="btn" type="button" onclick={() => (importOpen = true)}>
        Impor Profil
      </button>
      <button class="btn primary" type="button" onclick={() => (createOpen = true)}>
        + Profil Baru
      </button>
    </div>
  </header>

  <div class="toolbar">
    <div class="search-wrap">
      <input
        class="search-input"
        type="search"
        placeholder="Cari nama, Gmail, atribut, label, atau channel..."
        bind:value={profileListState.searchQuery}
      />
    </div>
    <div class="filter-button-wrap">
      <button
        class="btn filter-trigger"
        class:active={hasFilters}
        type="button"
        onclick={() => (filterPopoverOpen = !filterPopoverOpen)}
        aria-expanded={filterPopoverOpen}
      >
        Filter
        {#if hasFilters}
          <span class="filter-trigger-badge">{profileListState.selectedFilters.length}</span>
        {/if}
        <span class="filter-caret">{filterPopoverOpen ? "▴" : "▾"}</span>
      </button>
      {#if filterPopoverOpen}
        <FilterPopover
          {facets}
          selectedFilters={profileListState.selectedFilters}
          onToggle={toggleFilterValue}
          onResetField={resetField}
          onClose={() => (filterPopoverOpen = false)}
        />
      {/if}
    </div>
  </div>

  {#if hasFilters}
    <div class="active-filter-row">
      <div class="active-filter-pills">
        {#each profileListState.selectedFilters as selection (selection.fieldId + ":" + selection.value)}
          <span class="active-filter-pill">
            <span class="active-filter-pill-text">
              {facetName(selection.fieldId)}: {selection.value}
            </span>
            <button
              class="pill-remove"
              type="button"
              title="Hapus filter"
              aria-label={`Hapus filter ${selection.value}`}
              onclick={() => toggleFilterValue(selection.fieldId, selection.value)}
            >
              ×
            </button>
          </span>
        {/each}
      </div>
      <button class="btn ghost small" type="button" onclick={clearFilters}>
        Atur ulang filter
      </button>
    </div>
  {/if}

  <ProfileList
    {profiles}
    loading={loadingProfiles}
    {launchingId}
    onLaunch={launchProfile}
  />
</div>

{#if importOpen}
  <ImportModal onClose={() => (importOpen = false)} onImported={handleImported} />
{/if}

{#if createOpen}
  <CreateProfileModal onClose={() => (createOpen = false)} onCreated={handleCreated} />
{/if}
