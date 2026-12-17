<script lang="ts">
  import { onMount } from "svelte";
  import { page } from "$app/state";
  import { goto } from "$app/navigation";
  import FilterPopover from "$lib/components/FilterPopover.svelte";
  import TableCellEditor from "$lib/components/TableCellEditor.svelte";
  import {
    buildChannelFacets,
    channelRowMatchesSearch,
    filterChannelRows,
    type ChannelFilterSelection,
  } from "$lib/channelTableFilter";
  import { api, errorMessage } from "$lib/api";
  import { askConfirm } from "$lib/confirm.svelte";
  import { showToast } from "$lib/toast.svelte";
  import { FIELD_TYPE_LABELS } from "$lib/types";
  import type { ProfileDetail, ProfileFieldValue } from "$lib/types";

  let profileId = $derived(page.params.id ?? "");

  let detail = $state<ProfileDetail | null>(null);
  let loading = $state(true);
  let error = $state<string | null>(null);
  let launching = $state(false);
  let deleting = $state(false);
  let tagDrafts = $state<Record<number, string>>({});
  let tableSearch = $state("");
  let channelFilterPopoverOpen = $state(false);
  let channelFilters = $state<ChannelFilterSelection[]>([]);

  let channelFacets = $derived.by(() =>
    detail ? buildChannelFacets(detail.channelFields, detail.channelRows) : [],
  );
  let hasChannelFilters = $derived(channelFilters.length > 0);
  let hasChannelNarrowing = $derived(
    tableSearch.trim() !== "" || hasChannelFilters,
  );
  let filteredChannelRows = $derived.by(() => {
    if (!detail) return [];
    const searched = detail.channelRows.filter((row) =>
      channelRowMatchesSearch(row, tableSearch),
    );
    return filterChannelRows(searched, detail.channelFields, channelFilters);
  });

  function formatTime(unix: number | null): string {
    if (!unix) return "Belum pernah dibuka";
    return new Date(unix * 1000).toLocaleString("id-ID");
  }

  async function load(id: string) {
    loading = true;
    error = null;
    tableSearch = "";
    channelFilters = [];
    channelFilterPopoverOpen = false;
    try {
      detail = await api.getProfile(id);
    } catch (e) {
      detail = null;
      error = errorMessage(e);
    } finally {
      loading = false;
    }
  }

  async function reload() {
    if (!profileId) return;
    try {
      detail = await api.getProfile(profileId);
    } catch (e) {
      showToast("error", errorMessage(e));
    }
  }

  $effect(() => {
    const id = profileId;
    if (id) {
      void load(id);
    }
  });

  onMount(() => {
    const refreshOnFocus = () => {
      if (profileId) void reload();
    };
    window.addEventListener("focus", refreshOnFocus);
    return () => window.removeEventListener("focus", refreshOnFocus);
  });

  async function saveField(field: ProfileFieldValue) {
    try {
      await api.setProfileFieldValue(profileId, field.id, field.value);
      await reload();
    } catch (e) {
      showToast("error", errorMessage(e));
      await reload();
    }
  }

  function parseMulti(value: string): string[] {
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

  async function toggleMultiField(field: ProfileFieldValue, optionName: string) {
    const current = parseMulti(field.value);
    const next = current.includes(optionName)
      ? current.filter((name) => name !== optionName)
      : [...current, optionName];
    try {
      await api.setProfileFieldValue(
        profileId,
        field.id,
        next.length > 0 ? JSON.stringify(next) : "",
      );
      await reload();
    } catch (e) {
      showToast("error", errorMessage(e));
      await reload();
    }
  }

  function parseTags(value: string): string[] {
    if (!value) return [];
    return value
      .split(",")
      .map((tag) => tag.trim())
      .filter((tag) => tag.length > 0);
  }

  async function saveTags(field: ProfileFieldValue, tags: string[]) {
    try {
      await api.setProfileFieldValue(profileId, field.id, tags.join(", "));
      await reload();
    } catch (e) {
      showToast("error", errorMessage(e));
      await reload();
    }
  }

  async function addTags(field: ProfileFieldValue, raw: string) {
    const incoming = parseTags(raw);
    if (incoming.length === 0) return;
    const current = parseTags(field.value);
    const merged = [...current];
    for (const tag of incoming) {
      if (!merged.some((existing) => existing.toLowerCase() === tag.toLowerCase())) {
        merged.push(tag);
      }
    }
    tagDrafts[field.id] = "";
    if (merged.length === current.length) {
      showToast("error", "Tag sudah ada.");
      return;
    }
    await saveTags(field, merged);
  }

  function handleTagInput(field: ProfileFieldValue, event: Event) {
    const input = event.currentTarget as HTMLInputElement;
    const value = input.value;
    if (!value.includes(",")) {
      tagDrafts[field.id] = value;
      return;
    }
    const lastComma = value.lastIndexOf(",");
    const ready = value.slice(0, lastComma);
    tagDrafts[field.id] = value.slice(lastComma + 1);
    if (ready.trim()) {
      void addTags(field, ready);
    }
  }

  function handleTagKeydown(field: ProfileFieldValue, event: KeyboardEvent) {
    if (event.key === "Enter") {
      event.preventDefault();
      void addTags(field, tagDrafts[field.id] ?? "");
      return;
    }
    if (event.key === "Backspace" && !(tagDrafts[field.id] ?? "")) {
      const current = parseTags(field.value);
      if (current.length > 0) {
        event.preventDefault();
        void removeTag(field, current[current.length - 1]);
      }
    }
  }

  async function removeTag(field: ProfileFieldValue, tag: string) {
    const next = parseTags(field.value).filter(
      (existing) => existing.toLowerCase() !== tag.toLowerCase(),
    );
    await saveTags(field, next);
  }

  function channelFieldName(fieldId: number): string {
    return (
      detail?.channelFields.find((field) => field.id === fieldId)?.name ?? "Filter"
    );
  }

  function isChannelFilterSelected(fieldId: number, value: string): boolean {
    return channelFilters.some(
      (selection) => selection.fieldId === fieldId && selection.value === value,
    );
  }

  function toggleChannelFilter(fieldId: number, value: string) {
    channelFilters = isChannelFilterSelected(fieldId, value)
      ? channelFilters.filter(
          (selection) => !(selection.fieldId === fieldId && selection.value === value),
        )
      : [...channelFilters, { fieldId, value }];
  }

  function resetChannelField(fieldId: number) {
    channelFilters = channelFilters.filter(
      (selection) => selection.fieldId !== fieldId,
    );
  }

  function clearChannelFilters() {
    channelFilters = [];
    tableSearch = "";
    channelFilterPopoverOpen = false;
  }

  async function addCurrentChannelRow() {
    try {
      await api.addChannelRow(profileId);
      await reload();
    } catch (e) {
      showToast("error", errorMessage(e));
    }
  }

  async function deleteChannelRow(rowId: number) {
    const ok = await askConfirm({
      message: "Hapus channel ini beserta seluruh isinya?",
      confirmLabel: "Hapus",
    });
    if (!ok) return;
    try {
      await api.deleteChannelRow(rowId);
      await reload();
    } catch (e) {
      showToast("error", errorMessage(e));
    }
  }

  async function saveChannelCell(rowId: number, fieldId: number, value: string) {
    try {
      await api.setChannelCell(rowId, fieldId, value);
      await reload();
    } catch (e) {
      showToast("error", errorMessage(e));
      await reload();
    }
  }

  async function launch() {
    if (!detail || launching) return;
    launching = true;
    try {
      await api.launchProfile(profileId);
      showToast("success", `Chrome dibuka untuk ${detail.profile.name}.`);
      await reload();
    } catch (e) {
      showToast("error", errorMessage(e));
    } finally {
      launching = false;
    }
  }

  async function removeProfile() {
    if (!detail || deleting) return;
    const ok = await askConfirm({
      message: `Hapus profil "${detail.profile.name}" beserta seluruh data Chrome-nya? Tindakan ini tidak dapat dibatalkan.`,
      confirmLabel: "Hapus",
    });
    if (!ok) return;
    deleting = true;
    try {
      await api.deleteProfile(profileId);
      showToast("success", "Profil berhasil dihapus.");
      await goto("/");
    } catch (e) {
      showToast("error", errorMessage(e));
    } finally {
      deleting = false;
    }
  }
</script>

<div class="page">
  <div class="detail-top">
    <a class="btn ghost small" href="/">← Kembali ke daftar</a>
  </div>

  {#if loading && !detail}
    <div class="empty-state">
      <h3>Memuat profil...</h3>
      <p>Mengambil detail profil.</p>
    </div>
  {:else if error}
    <div class="alert error">{error}</div>
  {:else if detail}
    <div class="detail-page-card">
      <div class="detail-header">
        <div class="avatar">{detail.profile.name.slice(0, 1).toUpperCase()}</div>
        <div class="detail-title">
          <h2>{detail.profile.name}</h2>
          <div class="detail-email">{detail.profile.email ?? "Email belum tersedia"}</div>
          <div class="detail-meta">
            {#if detail.profile.sourceDir}Sumber: {detail.profile.sourceDir} · {/if}
            Terakhir dibuka: {formatTime(detail.profile.lastLaunchedAt)}
          </div>
        </div>
        <div class="detail-actions">
          <button class="btn primary small" type="button" onclick={launch} disabled={launching}>
            {launching ? "Membuka..." : "Buka Chrome"}
          </button>
          <button class="btn danger small" type="button" onclick={removeProfile} disabled={deleting}>
            {deleting ? "Menghapus..." : "Hapus"}
          </button>
        </div>
      </div>

      <div class="section">
        <div class="section-head">
          <span class="section-title">Atribut Profil</span>
          <a class="btn ghost small" href="/attributes">Kelola atribut</a>
        </div>
        {#if detail.fields.length === 0}
          <div class="hint">
            Belum ada atribut. <a href="/attributes">Kelola atribut</a> terlebih dahulu.
          </div>
        {:else}
          <div class="fields-grid">
            {#each detail.fields as field (field.id)}
              <div class="field-item">
                <div class="field-label-row">
                  <span class="field-label">
                    {field.name}
                    {#if field.isBuiltin}
                      <span class="builtin-badge">Bawaan</span>
                    {/if}
                  </span>
                  <span class="type-badge">{FIELD_TYPE_LABELS[field.fieldType]}</span>
                </div>
                {#if field.fieldType === "str"}
                  <input
                    class="input"
                    placeholder="Teks"
                    bind:value={field.value}
                    onchange={() => saveField(field)}
                  />
                {:else if field.fieldType === "angka"}
                  <input
                    class="input"
                    type="number"
                    step="any"
                    placeholder="Angka"
                    bind:value={field.value}
                    onchange={() => saveField(field)}
                  />
                {:else if field.fieldType === "date"}
                  <input
                    class="input"
                    type="date"
                    bind:value={field.value}
                    onchange={() => saveField(field)}
                  />
                {:else if field.fieldType === "datetime"}
                  <input
                    class="input"
                    type="datetime-local"
                    bind:value={field.value}
                    onchange={() => saveField(field)}
                  />
                {:else if field.fieldType === "option"}
                  <select class="input" bind:value={field.value} onchange={() => saveField(field)}>
                    <option value="">— Pilih —</option>
                    {#each field.options as option (option.id)}
                      <option value={option.name}>{option.name}</option>
                    {/each}
                  </select>
                {:else if field.fieldType === "multioption" || field.fieldType === "label"}
                  <div class="assign-items">
                    {#if field.options.length === 0}
                      <span class="hint">
                        Belum ada {field.fieldType === "label" ? "label" : "opsi"}.
                        <a href="/attributes">Kelola atribut</a>
                      </span>
                    {:else}
                      {#each field.options as option (option.id)}
                        <button
                          type="button"
                          class="assign-chip"
                          class:active={parseMulti(field.value).includes(option.name)}
                          onclick={() => toggleMultiField(field, option.name)}
                        >
                          {option.name}
                        </button>
                      {/each}
                    {/if}
                  </div>
                {:else if field.fieldType === "tags"}
                  <div class="tags-input">
                    {#each parseTags(field.value) as tag (tag)}
                      <span class="chip label-chip tags-chip">
                        {tag}
                        <button
                          class="chip-remove"
                          type="button"
                          title="Hapus tag"
                          aria-label={`Hapus ${tag}`}
                          onclick={() => removeTag(field, tag)}
                        >
                          ×
                        </button>
                      </span>
                    {/each}
                    <input
                      class="tags-input-field"
                      placeholder={parseTags(field.value).length === 0
                        ? "Ketik tag, pisahkan dengan koma atau Enter..."
                        : ""}
                      value={tagDrafts[field.id] ?? ""}
                      oninput={(e) => handleTagInput(field, e)}
                      onkeydown={(e) => handleTagKeydown(field, e)}
                    />
                  </div>
                {/if}
              </div>
            {/each}
          </div>
        {/if}
      </div>

      <div class="section">
        <div class="section-head">
          <span class="section-title">Channel</span>
          <a class="btn ghost small" href="/attributes?scope=channel">Kelola atribut channel</a>
        </div>
        {#if detail.channelFields.length === 0}
          <div class="hint">
            Belum ada Atribut Channel.
            <a href="/attributes?scope=channel">Kelola atribut channel</a> terlebih dahulu.
          </div>
        {:else}
          <div class="profile-table-card">
            <div class="profile-table-head">
              <div class="profile-table-title">
                <span class="profile-table-name">Channel</span>
                <span class="count-badge">{detail.channelRows.length} channel</span>
              </div>
              <div class="profile-table-actions">
                <div class="filter-button-wrap">
                  <button
                    class="btn filter-trigger"
                    class:active={hasChannelFilters}
                    type="button"
                    onclick={() => (channelFilterPopoverOpen = !channelFilterPopoverOpen)}
                    aria-expanded={channelFilterPopoverOpen}
                  >
                    Filter
                    {#if hasChannelFilters}
                      <span class="filter-trigger-badge">{channelFilters.length}</span>
                    {/if}
                    <span class="filter-caret">{channelFilterPopoverOpen ? "▴" : "▾"}</span>
                  </button>
                  {#if channelFilterPopoverOpen}
                    <FilterPopover
                      facets={channelFacets}
                      selectedFilters={channelFilters}
                      onToggle={toggleChannelFilter}
                      onResetField={resetChannelField}
                      onClose={() => (channelFilterPopoverOpen = false)}
                      countUnit="channel"
                      ariaLabel="Filter channel"
                      manageHref="/attributes?scope=channel"
                    />
                  {/if}
                </div>
                <input
                  class="input table-search-input"
                  type="search"
                  placeholder="Cari channel / nilai..."
                  bind:value={tableSearch}
                />
                <button class="btn small" type="button" onclick={addCurrentChannelRow}>
                  + Channel
                </button>
              </div>
            </div>

            {#if hasChannelFilters}
              <div class="active-filter-row">
                <div class="active-filter-pills">
                  {#each channelFilters as selection (selection.fieldId + ":" + selection.value)}
                    <span class="active-filter-pill">
                      <span class="active-filter-pill-text">
                        {channelFieldName(selection.fieldId)}: {selection.value}
                      </span>
                      <button
                        class="pill-remove"
                        type="button"
                        title="Hapus filter"
                        aria-label={`Hapus filter ${selection.value}`}
                        onclick={() => toggleChannelFilter(selection.fieldId, selection.value)}
                      >
                        ×
                      </button>
                    </span>
                  {/each}
                </div>
                <button class="btn ghost small" type="button" onclick={clearChannelFilters}>
                  Atur ulang filter
                </button>
              </div>
            {/if}

            {#if hasChannelNarrowing}
              <div class="table-search-meta">
                {filteredChannelRows.length} dari {detail.channelRows.length} channel cocok
              </div>
            {/if}

            <div class="table-wrap">
              <table class="custom-table">
                <thead>
                  <tr>
                    {#each detail.channelFields as field (field.id)}
                      <th class:row-key-col={field.builtinKey === "channel_name"}>
                        <div
                          class="th-content th-static"
                          title={`${field.name} (${FIELD_TYPE_LABELS[field.fieldType]})`}
                        >
                          {field.name}
                        </div>
                      </th>
                    {/each}
                    <th class="row-delete-cell"></th>
                  </tr>
                </thead>
                <tbody>
                  {#each filteredChannelRows as row (row.id)}
                    <tr>
                      {#each detail.channelFields as field (field.id)}
                        {@const cell =
                          row.cells.find((item) => item.fieldId === field.id) ?? {
                            fieldId: field.id,
                            value: "",
                          }}
                        <td class:row-key-cell={field.builtinKey === "channel_name"}>
                          <TableCellEditor
                            {cell}
                            {field}
                            onSave={(value) => saveChannelCell(row.id, field.id, value)}
                          />
                        </td>
                      {/each}
                      <td class="row-delete-cell">
                        <button
                          class="icon-btn"
                          type="button"
                          title="Hapus channel"
                          aria-label="Hapus channel"
                          onclick={() => deleteChannelRow(row.id)}
                        >
                          ×
                        </button>
                      </td>
                    </tr>
                  {:else}
                    <tr>
                      <td
                        colspan={detail.channelFields.length + 1}
                        style="padding: 12px; color: var(--text-muted); font-size: 12px;"
                      >
                        {#if detail.channelRows.length === 0}
                          Belum ada channel. Klik "+ Channel".
                        {:else}
                          Tidak ada channel yang cocok dengan pencarian atau filter.
                        {/if}
                      </td>
                    </tr>
                  {/each}
                </tbody>
              </table>
            </div>
          </div>
        {/if}
      </div>
    </div>
  {/if}
</div>
