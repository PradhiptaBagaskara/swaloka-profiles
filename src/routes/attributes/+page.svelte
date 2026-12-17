<script lang="ts">
  import { onMount } from "svelte";
  import { page } from "$app/state";
  import AttributeDrawer from "$lib/components/AttributeDrawer.svelte";
  import { api, errorMessage } from "$lib/api";
  import { showToast } from "$lib/toast.svelte";
  import { FIELD_TYPE_LABELS } from "$lib/types";
  import type { AttributeScope, FilterFacet, KvField, KvFieldType } from "$lib/types";

  const typeOptions = Object.entries(FIELD_TYPE_LABELS) as [KvFieldType, string][];

  const TYPE_ICONS: Record<KvFieldType, string> = {
    str: "M4 6h16M4 12h10M4 18h8",
    angka: "M6 5v14M14 5v14M4 10h16M4 15h16",
    date: "M4 6h16v14H4zM4 10h16M8 3v4M16 3v4",
    datetime: "M12 7v5l3 2M21 12a9 9 0 1 1-18 0 9 9 0 0 1 18 0z",
    option: "M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM12 15a3 3 0 1 0 0-6 3 3 0 0 0 0 6z",
    multioption: "M4 6h16v14H4zM4 10h16M9 14l2 2 4-4",
    tags: "M20.6 13.4 12 22l-8-8V4h10l6.6 6.6a2 2 0 0 1 0 2.8zM7.5 7.5h.01",
    label: "M6 4h12v17l-6-4-6 4z",
  };

  let fields = $state<KvField[]>([]);
  let facets = $state<FilterFacet[]>([]);
  let loading = $state(true);
  let scopeTab = $state<AttributeScope>(
    page.url.searchParams.get("scope") === "channel" ? "channel" : "profile",
  );
  let search = $state("");
  let selectedFieldId = $state<number | null>(null);
  let createOpen = $state(false);
  let newName = $state("");
  let newType = $state<KvFieldType>("option");
  let newScope = $state<AttributeScope>("profile");
  let newOptions = $state("");
  let creating = $state(false);
  let createError = $state<string | null>(null);

  let selectedField = $derived(
    fields.find((field) => field.id === selectedFieldId) ?? null,
  );

  let optionCounts = $derived.by(() => {
    const counts: Record<string, number> = {};
    for (const facet of facets) {
      for (const item of facet.values) {
        counts[`${facet.fieldId}:${item.value}`] = item.profileCount;
      }
    }
    return counts;
  });

  let filteredFields = $derived.by(() => {
    const q = search.trim().toLowerCase();
    if (!q) return fields;
    return fields.filter((field) => {
      if (field.name.toLowerCase().includes(q)) return true;
      return field.options.some((option) => option.name.toLowerCase().includes(q));
    });
  });

  let visibleFields = $derived(
    filteredFields.filter((field) => field.scope === scopeTab),
  );
  let builtinFields = $derived(visibleFields.filter((field) => field.isBuiltin));
  let customFields = $derived(visibleFields.filter((field) => !field.isBuiltin));

  function newTypeHasOptions(fieldType: KvFieldType): boolean {
    return fieldType === "option" || fieldType === "multioption" || fieldType === "label";
  }

  async function load() {
    loading = true;
    try {
      const [fieldList, facetList] = await Promise.all([
        api.listFilterFields(),
        api.listFilterFacets(),
      ]);
      fields = fieldList;
      facets = facetList;
      const selected =
        selectedFieldId !== null
          ? fields.find((field) => field.id === selectedFieldId)
          : undefined;
      if (!selected) {
        selectedFieldId = null;
      } else if (selected.scope !== scopeTab) {
        scopeTab = selected.scope;
      }
    } catch (e) {
      showToast("error", errorMessage(e));
    } finally {
      loading = false;
    }
  }

  onMount(load);

  function selectScope(scope: AttributeScope) {
    if (scopeTab === scope) return;
    scopeTab = scope;
    const selected =
      selectedFieldId !== null
        ? fields.find((field) => field.id === selectedFieldId)
        : undefined;
    if (selected && selected.scope !== scope) selectedFieldId = null;
  }

  function openCreate() {
    newName = "";
    newType = "option";
    newScope = scopeTab;
    newOptions = "";
    createError = null;
    createOpen = true;
  }

  function parseInitialOptions(raw: string): string[] {
    const seen = new Set<string>();
    const names: string[] = [];
    for (const part of raw.split(/[\n,]+/)) {
      const name = part.trim();
      if (!name) continue;
      const lower = name.toLowerCase();
      if (seen.has(lower)) continue;
      seen.add(lower);
      names.push(name);
    }
    return names;
  }

  async function createField(e: Event) {
    e.preventDefault();
    const name = newName.trim();
    if (!name || creating) return;
    creating = true;
    createError = null;
    try {
      const field = await api.createFilterField(name, newType, newScope);
      let optionError: string | null = null;
      if (newTypeHasOptions(newType)) {
        for (const option of parseInitialOptions(newOptions)) {
          try {
            await api.createFilterFieldOption(field.id, option);
          } catch (err) {
            optionError = errorMessage(err);
          }
        }
      }
      createOpen = false;
      scopeTab = newScope;
      await load();
      selectedFieldId = field.id;
      if (optionError) {
        showToast("error", `Atribut dibuat, tetapi ada opsi gagal: ${optionError}`);
      } else {
        showToast("success", `Atribut "${name}" dibuat.`);
      }
    } catch (err) {
      createError = errorMessage(err);
    } finally {
      creating = false;
    }
  }

  async function handleDeleted() {
    selectedFieldId = null;
    await load();
  }
</script>

<svelte:window
  onkeydown={(e) => {
    if (e.key === "Escape" && createOpen && !creating) createOpen = false;
  }}
/>

<div class="page">
  <header class="page-header">
    <div>
      <h1>Atribut</h1>
      <p class="page-subtitle">
        <strong>Atribut Profil</strong> dipakai di detail, filter, kartu, dan pencarian profil.
        <strong>Atribut Channel</strong> menjadi kolom tabel channel di detail profil dan bisa
        difilter di tabel channel maupun daftar profil. Atribut bawaan Pengelola (profil) dan
        Nama Channel (channel) tidak dapat dihapus.
      </p>
    </div>
    <div class="page-actions">
      <button class="btn primary" type="button" onclick={openCreate}>
        + Atribut Baru
      </button>
    </div>
  </header>

  <div class="attributes-layout">
    <section class="attribute-list-card">
      <div class="scope-tabs" role="tablist" aria-label="Scope atribut">
        <button
          type="button"
          role="tab"
          class="scope-tab"
          class:active={scopeTab === "profile"}
          aria-selected={scopeTab === "profile"}
          onclick={() => selectScope("profile")}
        >
          Atribut Profil
        </button>
        <button
          type="button"
          role="tab"
          class="scope-tab"
          class:active={scopeTab === "channel"}
          aria-selected={scopeTab === "channel"}
          onclick={() => selectScope("channel")}
        >
          Atribut Channel
        </button>
      </div>

      <div class="attribute-list-search">
        <input
          class="search-input"
          type="search"
          placeholder="Cari atribut atau opsi..."
          bind:value={search}
        />
      </div>

      {#if loading && fields.length === 0}
        <div class="loading-text attribute-list-empty">Memuat atribut...</div>
      {:else if visibleFields.length === 0}
        <div class="attribute-list-empty">
          {search.trim()
            ? "Tidak ada atribut yang cocok."
            : scopeTab === "profile"
              ? "Belum ada atribut."
              : "Belum ada Atribut Channel. Buat Atribut Channel agar menjadi kolom tabel channel di detail profil."}
        </div>
      {:else}
        {#snippet attributeItem(field: KvField)}
          <button
            type="button"
            class="attribute-list-item"
            class:active={selectedFieldId === field.id}
            onclick={() => (selectedFieldId = field.id)}
          >
            <span class="attribute-item-icon" aria-hidden="true">
              <svg
                viewBox="0 0 24 24"
                width="16"
                height="16"
                fill="none"
                stroke="currentColor"
                stroke-width="1.8"
                stroke-linecap="round"
                stroke-linejoin="round"
              >
                <path d={TYPE_ICONS[field.fieldType]} />
              </svg>
            </span>
            <span class="attribute-item-body">
              <span class="attribute-item-name">{field.name}</span>
              <span class="attribute-item-meta">
                <span class="attribute-item-type">
                  {FIELD_TYPE_LABELS[field.fieldType]}
                  {#if newTypeHasOptions(field.fieldType)}
                    · {field.options.length} opsi
                  {/if}
                </span>
                {#if field.scope === "profile" && field.showInFilter}
                  <span class="mini-flag">Filter</span>
                {/if}
                {#if field.scope === "profile" && field.showInCard}
                  <span class="mini-flag">Kartu</span>
                {/if}
              </span>
            </span>
            {#if field.isBuiltin}
              <span class="builtin-badge">Bawaan</span>
            {/if}
            <span class="attribute-item-chevron" aria-hidden="true">›</span>
          </button>
        {/snippet}

        {#if builtinFields.length > 0}
          <div class="attribute-list-section">
            <div class="section-title">Bawaan</div>
            <div class="attribute-list">
              {#each builtinFields as field (field.id)}
                {@render attributeItem(field)}
              {/each}
            </div>
          </div>
        {/if}

        {#if customFields.length > 0}
          <div class="attribute-list-section">
            <div class="section-title">
              {scopeTab === "profile"
                ? "Atribut Profil Buatan Saya"
                : "Atribut Channel Buatan Saya"}
            </div>
            <div class="attribute-list">
              {#each customFields as field (field.id)}
                {@render attributeItem(field)}
              {/each}
            </div>
          </div>
        {/if}
      {/if}
    </section>

    <section class="attribute-detail-area">
      {#if selectedField}
        {#key selectedField.id}
          <div class="attribute-drawer-shell">
            <AttributeDrawer
              field={selectedField}
              {optionCounts}
              onChanged={load}
              onDeleted={handleDeleted}
              onClose={() => (selectedFieldId = null)}
            />
          </div>
        {/key}
      {:else}
        <div class="attribute-drawer-placeholder">
          <div class="empty-state">
            <h3>Pilih atribut</h3>
            <p>
              Klik salah satu atribut di daftar kiri untuk melihat dan mengubah detailnya di
              drawer.
            </p>
          </div>
        </div>
      {/if}
    </section>
  </div>
</div>

{#if createOpen}
  <div
    class="modal-backdrop"
    role="presentation"
    onclick={(e) => {
      if (e.target === e.currentTarget && !creating) createOpen = false;
    }}
  >
    <div class="modal modal-small" role="dialog" aria-modal="true" aria-label="Buat atribut baru">
      <div class="modal-header">
        <div>
          <h2>Buat {newScope === "channel" ? "Atribut Channel" : "Atribut Profil"} Baru</h2>
          <p>
            {newScope === "channel"
              ? "Atribut Channel menjadi kolom tabel channel di detail profil dan tidak tampil sebagai input Atribut Profil."
              : "Atribut Profil berlaku untuk semua profil; nilainya diisi per profil di detail profil."}
          </p>
        </div>
        <button
          class="icon-btn"
          type="button"
          title="Tutup"
          aria-label="Tutup"
          onclick={() => (createOpen = false)}
          disabled={creating}
        >
          ×
        </button>
      </div>
      <form class="modal-form" onsubmit={createField}>
        <div class="modal-body">
          {#if createError}
            <div class="alert error">{createError}</div>
          {/if}
          <div class="form-field">
            <span class="form-label">Scope</span>
            <div class="scope-tabs" role="group" aria-label="Scope atribut baru">
              <button
                type="button"
                class="scope-tab"
                class:active={newScope === "profile"}
                onclick={() => (newScope = "profile")}
                disabled={creating}
              >
                Atribut Profil
              </button>
              <button
                type="button"
                class="scope-tab"
                class:active={newScope === "channel"}
                onclick={() => (newScope = "channel")}
                disabled={creating}
              >
                Atribut Channel
              </button>
            </div>
            <span class="hint">
              {newScope === "channel"
                ? "Tidak tampil sebagai input Atribut Profil; menjadi kolom tabel channel di detail profil dan bisa difilter di tabel channel maupun daftar profil."
                : "Tampil di detail, filter, kartu, dan pencarian profil sesuai pengaturan."}
            </span>
          </div>
          <label class="form-field">
            <span class="form-label">Nama atribut <span class="required">*</span></span>
            <input
              class="input"
              placeholder={newScope === "channel" ? "mis. Status Channel" : "mis. Platform"}
              bind:value={newName}
              disabled={creating}
            />
          </label>
          <label class="form-field">
            <span class="form-label">Tipe</span>
            <select class="input" bind:value={newType} disabled={creating}>
              {#each typeOptions as option (option[0])}
                <option value={option[0]}>{option[1]}</option>
              {/each}
            </select>
          </label>
          {#if newTypeHasOptions(newType)}
            <label class="form-field">
              <span class="form-label">Opsi awal (opsional)</span>
              <textarea
                class="input"
                rows="2"
                placeholder={newScope === "channel" ? "Pisahkan dengan koma atau baris baru, mis. Aktif, Libur" : "Pisahkan dengan koma atau baris baru, mis. Shopee, TikTok"}
                bind:value={newOptions}
                disabled={creating}
              ></textarea>
            </label>
          {/if}
        </div>
        <div class="modal-footer">
          <div></div>
          <div style="display: flex; gap: 8px;">
            <button class="btn" type="button" onclick={() => (createOpen = false)} disabled={creating}>
              Batal
            </button>
            <button class="btn primary" type="submit" disabled={creating || !newName.trim()}>
              {creating ? "Membuat..." : "Buat Atribut"}
            </button>
          </div>
        </div>
      </form>
    </div>
  </div>
{/if}
