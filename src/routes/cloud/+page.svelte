<script lang="ts">
  import { onMount } from "svelte";
  import CloudProfileList from "$lib/components/CloudProfileList.svelte";
  import FilterPopover from "$lib/components/FilterPopover.svelte";
  import { api, errorMessage } from "$lib/api";
  import { showToast } from "$lib/toast.svelte";
  import { cloudListState, persistCloudListState } from "$lib/cloudListState.svelte";
  import type {
    CloudCatalogPreview,
    CloudCatalogProfile,
    CloudStatus,
    FilterFacet,
    KvField,
    LocalMigrationOverview,
  } from "$lib/types";

  let status = $state<CloudStatus | null>(null);
  let serverUrl = $state("");
  let loading = $state(true);
  let busy = $state<string | null>(null);
  let error = $state<string | null>(null);
  let catalogPreview = $state<CloudCatalogPreview | null>(null);
  let catalogLoading = $state(false);
  let filterPopoverOpen = $state(false);
  let importingId = $state<string | null>(null);
  let migrationOverview = $state<LocalMigrationOverview | null>(null);

  let loggedIn = $derived(status?.loggedIn ?? false);
  let hasFilters = $derived(cloudListState.selectedFilters.length > 0);
  let cloudFields = $derived<KvField[]>(catalogPreview?.fields ?? []);

  function cloudFieldValues(field: KvField, raw: string): string[] {
    const text = (raw ?? "").trim();
    if (!text) return [];
    if (field.fieldType === "multioption" || field.fieldType === "label") {
      try {
        const parsed = JSON.parse(text);
        if (Array.isArray(parsed)) {
          return parsed
            .map((item) => String(item).trim())
            .filter((item) => item.length > 0);
        }
      } catch {
        // fallback ke pemisahan koma
      }
      return text
        .split(",")
        .map((item) => item.trim())
        .filter((item) => item.length > 0);
    }
    if (field.fieldType === "tags") {
      return text
        .split(",")
        .map((item) => item.trim())
        .filter((item) => item.length > 0);
    }
    return [text];
  }

  function cloudFieldValuesForProfile(
    profile: CloudCatalogProfile,
    field: KvField,
  ): string[] {
    if (!field.cloudId) return [];
    if (field.scope === "channel") {
      return profile.channelRows.flatMap((row) =>
        cloudFieldValues(field, row.attributes[field.cloudId!] ?? ""),
      );
    }
    return cloudFieldValues(field, profile.attributes[field.cloudId] ?? "");
  }

  let cloudFacets = $derived.by(() => {
    const profiles = catalogPreview?.profiles ?? [];
    const facets: FilterFacet[] = [];
    const pengelolaCounts = new Map<string, { value: string; count: number }>();
    for (const profile of profiles) {
      const seen = new Set<string>();
      for (const name of profile.pengelola) {
        const trimmed = name.trim();
        const key = trimmed.toLowerCase();
        if (!trimmed || seen.has(key)) continue;
        seen.add(key);
        const existing = pengelolaCounts.get(key);
        if (existing) existing.count += 1;
        else pengelolaCounts.set(key, { value: trimmed, count: 1 });
      }
    }
    if (pengelolaCounts.size > 0) {
      facets.push({
        fieldId: -1,
        fieldName: "Pengelola",
        fieldType: "multioption",
        scope: "profile",
        values: [...pengelolaCounts.values()]
          .sort((a, b) => a.value.localeCompare(b.value))
          .map((item) => ({ value: item.value, profileCount: item.count })),
      });
    }
    for (const field of cloudFields) {
      if (!field.showInFilter || !field.cloudId) continue;
      const counts = new Map<string, { value: string; count: number }>();
      const optionTypes = field.fieldType === "option" ||
        field.fieldType === "multioption" || field.fieldType === "label";
      if (optionTypes) {
        for (const option of field.options) {
          const key = option.name.toLowerCase();
          if (!counts.has(key)) counts.set(key, { value: option.name, count: 0 });
        }
      }
      for (const profile of profiles) {
        const values = cloudFieldValuesForProfile(profile, field);
        const seen = new Set<string>();
        for (const value of values) {
          const key = value.toLowerCase();
          if (!value || seen.has(key)) continue;
          seen.add(key);
          if (optionTypes && !counts.has(key)) continue;
          const existing = counts.get(key);
          if (existing) existing.count += 1;
          else counts.set(key, { value, count: 1 });
        }
      }
      if (counts.size === 0) continue;
      const values = optionTypes
        ? [...counts.values()]
        : [...counts.values()].sort((a, b) => a.value.localeCompare(b.value));
      facets.push({
        fieldId: field.id,
        fieldName: field.name,
        fieldType: field.fieldType,
        scope: field.scope,
        values: values.map((item) => ({ value: item.value, profileCount: item.count })),
      });
    }
    return facets;
  });

  function cloudProfileHaystack(profile: CloudCatalogProfile): string {
    const parts: string[] = [
      profile.name,
      profile.email ?? "",
      profile.accountKey,
      profile.pengelola.join(" "),
    ];
    for (const field of cloudFields) {
      if (!field.cloudId) continue;
      if (field.scope === "profile") {
        const raw = (profile.attributes[field.cloudId] ?? "").trim();
        if (raw) parts.push(field.name, raw);
      }
    }
    for (const row of profile.channelRows) {
      parts.push(row.name, row.url);
      for (const field of cloudFields) {
        if (field.scope !== "channel" || !field.cloudId) continue;
        const raw = (row.attributes[field.cloudId] ?? "").trim();
        if (raw) parts.push(field.name, raw);
      }
    }
    return parts.join(" ").toLowerCase();
  }

  function parseCloudFilterValues(raw: string, field: KvField): string[] {
    return cloudFieldValues(field, raw).map((value) => value.toLowerCase());
  }

  function groupedSelections(): Map<number, string[]> {
    const grouped = new Map<number, string[]>();
    for (const selection of cloudListState.selectedFilters) {
      const list = grouped.get(selection.fieldId) ?? [];
      list.push(selection.value.toLowerCase());
      grouped.set(selection.fieldId, list);
    }
    return grouped;
  }

  function cloudProfileMatches(profile: CloudCatalogProfile): boolean {
    const tokens = cloudListState.searchQuery
      .trim()
      .toLowerCase()
      .split(/\s+/)
      .filter(Boolean);
    if (tokens.length > 0) {
      const haystack = cloudProfileHaystack(profile);
      if (!tokens.every((token) => haystack.includes(token))) return false;
    }
    const grouped = groupedSelections();
    const profileFieldIds: number[] = [];
    const channelFieldIds: number[] = [];
    for (const fieldId of grouped.keys()) {
      if (fieldId === -1) {
        profileFieldIds.push(fieldId);
        continue;
      }
      const field = cloudFields.find((item) => item.id === fieldId);
      if (!field) continue;
      if (field.scope === "channel") channelFieldIds.push(fieldId);
      else profileFieldIds.push(fieldId);
    }
    for (const fieldId of profileFieldIds) {
      const selected = grouped.get(fieldId) ?? [];
      if (fieldId === -1) {
        const values = profile.pengelola.map((name) => name.toLowerCase());
        if (!selected.some((value) => values.includes(value))) return false;
        continue;
      }
      const field = cloudFields.find((item) => item.id === fieldId);
      if (!field?.cloudId) return false;
      const values = parseCloudFilterValues(
        profile.attributes[field.cloudId] ?? "",
        field,
      );
      if (!selected.some((value) => values.includes(value))) return false;
    }
    if (channelFieldIds.length > 0) {
      const rowMatches = profile.channelRows.some((row) =>
        channelFieldIds.every((fieldId) => {
          const field = cloudFields.find((item) => item.id === fieldId);
          if (!field?.cloudId) return false;
          const selected = grouped.get(fieldId) ?? [];
          const values = parseCloudFilterValues(
            row.attributes[field.cloudId] ?? "",
            field,
          );
          return selected.some((value) => values.includes(value));
        }),
      );
      if (!rowMatches) return false;
    }
    return true;
  }

  let filteredCloudProfiles = $derived.by(() =>
    (catalogPreview?.profiles ?? []).filter(cloudProfileMatches),
  );

  function facetName(fieldId: number): string {
    return cloudFacets.find((facet) => facet.fieldId === fieldId)?.fieldName ?? "Filter";
  }

  function isFilterSelected(fieldId: number, value: string): boolean {
    return cloudListState.selectedFilters.some(
      (selection) => selection.fieldId === fieldId && selection.value === value,
    );
  }

  function toggleFilterValue(fieldId: number, value: string) {
    cloudListState.selectedFilters = isFilterSelected(fieldId, value)
      ? cloudListState.selectedFilters.filter(
          (selection) => !(selection.fieldId === fieldId && selection.value === value),
        )
      : [...cloudListState.selectedFilters, { fieldId, value }];
  }

  function resetField(fieldId: number) {
    cloudListState.selectedFilters = cloudListState.selectedFilters.filter(
      (selection) => selection.fieldId !== fieldId,
    );
  }

  function clearFilters() {
    cloudListState.selectedFilters = [];
    cloudListState.searchQuery = "";
  }

  function formatTime(unix: number | null): string {
    if (!unix) return "Belum pernah";
    return new Date(unix * 1000).toLocaleString("id-ID");
  }

  async function loadMigrationOverview() {
    try {
      migrationOverview = await api.cloudLocalMigrationOverview();
    } catch {
      migrationOverview = null;
    }
  }

  async function loadCatalog(showError = false) {
    catalogLoading = true;
    try {
      catalogPreview = await api.cloudCatalogPreview({ pengelola: [], gmail: [] });
      const validFieldIds = new Set([-1, ...(catalogPreview.fields ?? []).map((field) => field.id)]);
      cloudListState.selectedFilters = cloudListState.selectedFilters.filter((selection) =>
        validFieldIds.has(selection.fieldId),
      );
    } catch (e) {
      if (showError) showToast("error", errorMessage(e));
    } finally {
      catalogLoading = false;
    }
  }

  async function loadStatus(seedInputs = false) {
    try {
      const next = await api.cloudStatus();
      status = next;
      if (seedInputs || !serverUrl) serverUrl = next.serverUrl;
      await loadMigrationOverview();
      if (next.loggedIn) await loadCatalog(false);
    } catch (e) {
      error = errorMessage(e);
    } finally {
      loading = false;
    }
  }

  onMount(() => {
    void loadStatus(true);
    const onFocus = () => void loadStatus(false);
    const onCloudSync = () => void loadStatus(false);
    const idleTimer = window.setInterval(() => {
      if (document.visibilityState === "visible" && !busy && !catalogLoading) {
        void loadStatus(false);
      }
    }, 60_000);
    window.addEventListener("focus", onFocus);
    window.addEventListener("swaloka:cloud-synced", onCloudSync);
    return () => {
      window.clearInterval(idleTimer);
      window.removeEventListener("focus", onFocus);
      window.removeEventListener("swaloka:cloud-synced", onCloudSync);
    };
  });

  $effect(() => {
    persistCloudListState();
  });

  async function runAction(name: string, fn: () => Promise<void>) {
    if (busy) return;
    busy = name;
    error = null;
    try {
      await fn();
    } catch (e) {
      error = errorMessage(e);
      showToast("error", errorMessage(e));
    } finally {
      busy = null;
    }
  }

  async function saveSettings() {
    await runAction("save", async () => {
      const next = await api.setCloudSettings(serverUrl, "");
      status = next;
      showToast("success", "URL server disimpan.");
    });
  }

  async function login() {
    if (!serverUrl.trim()) {
      error = "Isi URL server studio terlebih dahulu.";
      return;
    }
    await runAction("login", async () => {
      const next = await api.cloudLogin(serverUrl.trim());
      status = next;
      await loadCatalog(false);
      showToast("success", "Login SSO berhasil.");
    });
  }

  async function logout() {
    await runAction("logout", async () => {
      status = await api.cloudLogout();
      catalogPreview = null;
      cloudListState.selectedFilters = [];
      cloudListState.searchQuery = "";
      filterPopoverOpen = false;
      showToast("success", "Logout SSO selesai.");
    });
  }

  async function syncNow() {
    await runAction("sync", async () => {
      const result = await api.cloudSyncNow(false);
      window.dispatchEvent(new CustomEvent("swaloka:cloud-synced", { detail: result }));
      await loadStatus(false);
      let text = `Sinkronisasi selesai: ${result.pushed} dikirim, ${result.pulled} ditarik.`;
      if (result.conflicts > 0) text += ` ${result.conflicts} konflik menunggu review.`;
      showToast(result.conflicts > 0 ? "error" : "success", text);
    });
  }

  async function importCloudProfile(profile: CloudCatalogProfile) {
    if (!loggedIn || importingId) return;
    importingId = profile.cloudId;
    try {
      const result = await api.cloudImport({ pengelola: [], gmail: [] }, [profile.cloudId]);
      showToast(
        "success",
        `Import selesai: ${result.profiles} profil, ${result.channelRows} baris channel, ${result.definitions} atribut.`,
      );
      await loadCatalog(false);
      await loadMigrationOverview();
    } catch (e) {
      showToast("error", errorMessage(e));
    } finally {
      importingId = null;
    }
  }

  async function migrateLocal(profileIds: string[] | null) {
    await runAction(
      profileIds ? `migrate-profile-${profileIds[0]}` : "migrate-local",
      async () => {
        const result = await api.cloudMigrateLocal(profileIds);
        window.dispatchEvent(new CustomEvent("swaloka:cloud-synced"));
        await loadStatus(false);
        const message =
          `Migrasi lokal selesai: ${result.createdAttributes} atribut, ` +
          `${result.createdProfiles} profil, ${result.createdChannels} channel baru` +
          (result.pendingProfiles > 0
            ? `, ${result.pendingProfiles} profil menunggu Gmail.`
            : ".");
        showToast(result.pendingProfiles > 0 ? "error" : "success", message);
      },
    );
  }
</script>

<svelte:window
  onkeydown={(event) => {
    if (event.key === "Escape") filterPopoverOpen = false;
  }}
/>

<div class="page">
  <header class="page-header">
    <div>
      <h1>Cloud Sync</h1>
      <p class="page-subtitle">
        Sinkronkan metadata profil dan channel dengan server studio. Folder Chrome dan login
        Chrome tetap lokal di komputer ini.
      </p>
    </div>
    <div class="page-actions">
      {#if loggedIn}
        <button
          class="btn primary"
          type="button"
          onclick={syncNow}
          disabled={busy !== null}
        >
          {busy === "sync" ? "Menyinkronkan..." : "Sync Sekarang"}
        </button>
      {/if}
    </div>
  </header>

  {#if error}
    <div class="alert error">{error}</div>
  {/if}

  {#if loading && !status}
    <div class="empty-state">
      <h3>Memuat status cloud...</h3>
    </div>
  {:else}
    <section class="cloud-card">
      <div class="section-head">
        <span class="section-title">Status & Login Studio</span>
      </div>
      <div class="cloud-status-grid">
        <div>
          <span class="cloud-label">Status login</span>
          <strong>{status?.loggedIn ? status.email ?? "Sudah login" : "Belum login"}</strong>
        </div>
        <div>
          <span class="cloud-label">Sync terakhir</span>
          <strong>{formatTime(status?.lastSyncAt ?? null)}</strong>
        </div>
      </div>

      <div class="cloud-form-grid">
        <div class="form-field">
          <label class="form-label" for="cloud-server-url">URL server studio</label>
          <input
            id="cloud-server-url"
            class="input"
            type="url"
            placeholder="https://manager-studio.example.com"
            bind:value={serverUrl}
          />
        </div>
      </div>
      <div class="cloud-actions">
        <button class="btn" type="button" onclick={saveSettings} disabled={busy !== null}>
          {busy === "save" ? "Menyimpan..." : "Simpan URL"}
        </button>
        {#if !loggedIn}
          <button class="btn primary" type="button" onclick={login} disabled={busy !== null}>
            {busy === "login" ? "Menunggu browser..." : "Login SSO"}
          </button>
        {:else}
          <button class="btn danger" type="button" onclick={logout} disabled={busy !== null}>
            {busy === "logout" ? "Logout..." : "Logout"}
          </button>
        {/if}
      </div>
      <p class="hint">
        Login membuka browser dan memakai akun studio yang sudah ada. Sync berjalan otomatis saat
        startup, kembali fokus, dan setelah perubahan lokal.
      </p>
    </section>

    {#if migrationOverview && (migrationOverview.pendingProfiles > 0 || migrationOverview.pendingAttributes > 0)}
      <section class="cloud-card">
        <div class="section-head">
          <span class="section-title">Migrasi Data Lokal ke Cloud</span>
        </div>
        <p class="hint">
          Data lokal lama atau profil yang dibuat saat offline/belum login perlu dimigrasikan satu
          arah. Definisi data yang belum ada di server dibuat otomatis, profil dengan Gmail
          yang cocok memakai data server, profil baru dibuat di cloud. Folder Chrome lokal tidak diubah.
        </p>
        <div class="cloud-status-grid">
          <div>
            <span class="cloud-label">Profil lokal belum dimigrasi</span>
            <strong>{migrationOverview.pendingProfiles}</strong>
          </div>
          <div>
            <span class="cloud-label">Data lokal belum tersinkron</span>
            <strong>{migrationOverview.pendingAttributes}</strong>
          </div>
        </div>
        <div class="cloud-actions">
          <button
            class="btn primary"
            type="button"
            onclick={() => migrateLocal(null)}
            disabled={!loggedIn || busy !== null}
          >
            {busy === "migrate-local" ? "Memigrasikan..." : "Migrasi Data Lokal ke Cloud"}
          </button>
          <button class="btn ghost small" type="button" onclick={() => loadStatus(false)} disabled={busy !== null}>
            Cek ulang
          </button>
        </div>
        {#if migrationOverview.profiles.some((profile) => profile.migrationNeeded)}
          <div class="cloud-list">
            {#each migrationOverview.profiles.filter((profile) => profile.migrationNeeded) as profile (profile.profileId)}
              <div class="cloud-list-item">
                <div class="cloud-item-head">
                  <strong>{profile.name}</strong>
                  <span class="chip">Lokal</span>
                </div>
                <div class="hint">
                  {profile.email || "Tanpa email"}
                  {" · "}{profile.dataDir || "tanpa folder"}
                </div>
                <div class="cloud-actions">
                  <button
                    class="btn small"
                    type="button"
                    onclick={() => migrateLocal([profile.profileId])}
                    disabled={!loggedIn || busy !== null}
                  >
                    {busy === `migrate-profile-${profile.profileId}` ? "Memigrasikan..." : "Migrasi Profil Ini"}
                  </button>
                </div>
              </div>
            {/each}
          </div>
        {/if}
      </section>
    {/if}

    <section class="cloud-card">
      <div class="section-head">
        <span class="section-title">Import Profil Cloud</span>
        <button
          class="btn ghost small"
          type="button"
          onclick={() => loadCatalog(true)}
          disabled={!loggedIn || catalogLoading}
        >
          {catalogLoading ? "Memuat..." : "Muat Ulang"}
        </button>
      </div>
      <p class="hint">
        Daftar profil cloud dengan tampilan seperti daftar profil lokal. Klik kartu untuk melihat
        dan mengedit detail profil di cloud; klik Import Profile untuk menyalin profil ke desktop.
      </p>

      <div class="toolbar">
        <div class="search-wrap">
          <input
            class="search-input"
            type="search"
            placeholder="Cari nama, Gmail, pengelola, atau atribut..."
            bind:value={cloudListState.searchQuery}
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
              <span class="filter-trigger-badge">{cloudListState.selectedFilters.length}</span>
            {/if}
            <span class="filter-caret">{filterPopoverOpen ? "▴" : "▾"}</span>
          </button>
          {#if filterPopoverOpen}
            <FilterPopover
              facets={cloudFacets}
              selectedFilters={cloudListState.selectedFilters}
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
            {#each cloudListState.selectedFilters as selection (selection.fieldId + ":" + selection.value)}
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

      {#if !loggedIn}
        <div class="empty-state">
          <h3>Belum login ke studio</h3>
          <p>Login SSO terlebih dahulu untuk melihat dan mengimpor profil cloud.</p>
        </div>
      {:else if catalogLoading && !catalogPreview}
        <div class="empty-state">
          <h3>Memuat katalog cloud...</h3>
        </div>
      {:else if !catalogPreview}
        <div class="empty-state">
          <h3>Katalog belum dimuat</h3>
          <p>Klik Muat Ulang untuk mengambil daftar profil cloud.</p>
        </div>
      {:else}
        <div class="list-meta">
          <span>{filteredCloudProfiles.length} dari {catalogPreview.total} profil cloud</span>
          <span>· {catalogPreview.matchedLocal} sudah di desktop</span>
          <span>· {catalogPreview.cloudOnly} belum di desktop</span>
          {#if catalogLoading}<span class="loading-text">Memuat...</span>{/if}
        </div>
        {#if filteredCloudProfiles.length === 0}
          <div class="empty-state">
            <h3>Tidak ada profil yang cocok</h3>
            <p>Ubah kata kunci atau reset filter.</p>
          </div>
        {:else}
          <CloudProfileList
            profiles={filteredCloudProfiles}
            importingId={importingId}
            onImport={importCloudProfile}
          />
        {/if}
      {/if}
    </section>
  {/if}
</div>
