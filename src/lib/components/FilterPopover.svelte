<script lang="ts">
  import { onMount } from "svelte";
  import type { FilterFacet } from "$lib/types";

  let {
    facets,
    selectedFilters,
    onToggle,
    onResetField,
    onClose,
    countUnit = "profil",
    ariaLabel = "Filter profil",
    manageHref = "/attributes",
  }: {
    facets: FilterFacet[];
    selectedFilters: { fieldId: number; value: string }[];
    onToggle: (fieldId: number, value: string) => void;
    onResetField: (fieldId: number) => void;
    onClose: () => void;
    countUnit?: string;
    ariaLabel?: string;
    manageHref?: string;
  } = $props();

  let search = $state("");
  let expanded = $state<number[]>([]);

  onMount(() => {
    expanded = [...new Set(selectedFilters.map((selection) => selection.fieldId))];
  });

  let filteredFacets = $derived.by(() => {
    const q = search.trim().toLowerCase();
    const base = facets.filter((facet) => facet.values.length > 0);
    if (!q) return base;
    const out: FilterFacet[] = [];
    for (const facet of base) {
      const fieldMatches = facet.fieldName.toLowerCase().includes(q);
      const values = fieldMatches
        ? facet.values
        : facet.values.filter((item) => item.value.toLowerCase().includes(q));
      if (values.length > 0) {
        out.push({ ...facet, values });
      }
    }
    return out;
  });

  function selectedCount(fieldId: number): number {
    return selectedFilters.filter((selection) => selection.fieldId === fieldId).length;
  }

  function isSelected(fieldId: number, value: string): boolean {
    return selectedFilters.some(
      (selection) => selection.fieldId === fieldId && selection.value === value,
    );
  }

  function toggleExpanded(fieldId: number) {
    expanded = expanded.includes(fieldId)
      ? expanded.filter((id) => id !== fieldId)
      : [...expanded, fieldId];
  }

  function isExpanded(fieldId: number): boolean {
    return search.trim() !== "" || expanded.includes(fieldId);
  }
</script>

<svelte:window
  onkeydown={(e) => {
    if (e.key === "Escape") onClose();
  }}
/>

<div class="filter-popover-backdrop" role="presentation" onclick={onClose}></div>
<div class="filter-popover" role="dialog" aria-label={ariaLabel}>
  <div class="filter-popover-search">
    <input
      class="search-input filter-popover-input"
      type="search"
      placeholder="Cari filter..."
      bind:value={search}
    />
  </div>
  <div class="filter-popover-list">
    {#if filteredFacets.length === 0}
      <div class="filter-popover-empty">
        <p>{search.trim() ? "Tidak ada filter yang cocok." : "Belum ada pilihan filter."}</p>
        <a href={manageHref} onclick={onClose}>Kelola atribut</a>
      </div>
    {:else}
      {#each filteredFacets as facet (facet.fieldId)}
        <div class="filter-section">
          <div class="filter-section-head">
            <button
              class="filter-section-toggle"
              type="button"
              onclick={() => toggleExpanded(facet.fieldId)}
              aria-expanded={isExpanded(facet.fieldId)}
            >
              <span class="filter-section-chevron">
                {isExpanded(facet.fieldId) ? "▾" : "▸"}
              </span>
              <span class="filter-section-title">{facet.fieldName}</span>
              {#if facet.scope === "channel"}
                <span class="mini-flag">Channel</span>
              {/if}
              {#if selectedCount(facet.fieldId) > 0}
                <span class="filter-section-count">{selectedCount(facet.fieldId)}</span>
              {/if}
            </button>
            {#if selectedCount(facet.fieldId) > 0}
              <button
                class="filter-section-reset"
                type="button"
                onclick={() => onResetField(facet.fieldId)}
              >
                Reset
              </button>
            {/if}
          </div>
          {#if isExpanded(facet.fieldId)}
            <div class="filter-section-body">
              {#each facet.values as item (item.value)}
                {@const selected = isSelected(facet.fieldId, item.value)}
                <button
                  type="button"
                  class="filter-option-toggle"
                  class:selected
                  aria-pressed={selected}
                  onclick={() => onToggle(facet.fieldId, item.value)}
                >
                  <span class="filter-checkbox" class:checked={selected} aria-hidden="true">
                    {selected ? "✓" : ""}
                  </span>
                  <span class="filter-option-label">{item.value}</span>
                  <span class="filter-option-count">{item.profileCount} {countUnit}</span>
                </button>
              {/each}
            </div>
          {/if}
        </div>
      {/each}
      <div class="filter-popover-footer">
        <a href={manageHref} onclick={onClose}>Kelola atribut</a>
      </div>
    {/if}
  </div>
</div>
