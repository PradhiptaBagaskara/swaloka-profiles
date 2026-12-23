<script lang="ts">
  import { onMount } from "svelte";
  import { page } from "$app/state";
  import { goto } from "$app/navigation";
  import FilterPopover from "$lib/components/FilterPopover.svelte";
  import PasswordEyeIcon from "$lib/components/PasswordEyeIcon.svelte";
  import TableCellEditor from "$lib/components/TableCellEditor.svelte";
  import { Tabs, TabsList, TabsTrigger, TabsContent } from "$lib/components/ui/tabs";
  import { Button } from "$lib/components/ui/button";
  import { Badge } from "$lib/components/ui/badge";
  import { Input } from "$lib/components/ui/input";
  import {
    Table,
    TableBody,
    TableCell,
    TableHead,
    TableHeader,
    TableRow,
  } from "$lib/components/ui/table";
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
  import type {
    ChannelRow,
    LocalProfileMigrationItem,
    ProfileDetail,
    ProfileFieldValue,
  } from "$lib/types";

  let profileId = $derived(page.params.id ?? "");
  let isCloudMode = $derived(page.url.searchParams.get("source") === "cloud");

  let detail = $state<ProfileDetail | null>(null);
  let profileDisplayName = $derived(
    detail ? detail.profile.name || detail.profile.email || "Profil Cloud" : "",
  );
  let loading = $state(true);
  let error = $state<string | null>(null);
  let launching = $state(false);
  let deleting = $state(false);
  let migrating = $state(false);
  let importing = $state(false);
  let migrationStatus = $state<LocalProfileMigrationItem | null>(null);
  let activeTab = $state<"channel" | "profile">("channel");
  let tagDrafts = $state<Record<number, string>>({});
  let passwordVisible = $state<Record<number, boolean>>({});
  let tableSearch = $state("");
  let channelFilterPopoverOpen = $state(false);
  let channelFilters = $state<ChannelFilterSelection[]>([]);
  let reloadSeq = 0;
  let pendingReload = false;
  let savingCount = 0;
  let pengelolaOptions = $state<string[]>([]);

  let pengelolaChoices = $derived.by(() => {
    const names = new Set<string>(pengelolaOptions);
    for (const name of detail?.pengelola ?? []) names.add(name);
    return [...names].sort((a, b) => a.localeCompare(b));
  });

  function isPasswordField(field: ProfileFieldValue): boolean {
    return field.fieldType === "password";
  }

  function togglePasswordVisibility(fieldId: number) {
    passwordVisible[fieldId] = !passwordVisible[fieldId];
  }

  function isEditingField(): boolean {
    const el = document.activeElement as HTMLElement | null;
    if (!el) return false;
    return (
      el.tagName === "INPUT" ||
      el.tagName === "TEXTAREA" ||
      el.tagName === "SELECT" ||
      el.isContentEditable
    );
  }

  async function trackedSave(task: () => Promise<void>): Promise<void> {
    savingCount += 1;
    try {
      await task();
    } finally {
      savingCount -= 1;
      if (savingCount === 0 && pendingReload && !isEditingField()) {
        pendingReload = false;
        window.setTimeout(() => void reload(false), 0);
      }
    }
  }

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

  async function loadMigrationStatus(id: string) {
    try {
      migrationStatus = id ? await api.cloudProfileMigrationStatus(id) : null;
    } catch {
      migrationStatus = null;
    }
  }

  async function loadPengelolaOptions() {
    try {
      pengelolaOptions = await api.listPengelolaOptions();
    } catch {
      pengelolaOptions = [];
    }
  }

  async function load(id: string) {
    reloadSeq += 1;
    loading = true;
    error = null;
    tableSearch = "";
    channelFilters = [];
    channelFilterPopoverOpen = false;
    passwordVisible = {};
    try {
      if (isCloudMode) {
        detail = await api.cloudProfileDetail(id);
        migrationStatus = null;
        await loadPengelolaOptions();
      } else {
        detail = await api.getProfile(id);
        await Promise.all([loadMigrationStatus(id), loadPengelolaOptions()]);
      }
    } catch (e) {
      detail = null;
      error = errorMessage(e);
    } finally {
      loading = false;
    }
  }

  async function reload(force = false) {
    if (!profileId) return;
    if (!force && (savingCount > 0 || isEditingField())) {
      pendingReload = true;
      return;
    }
    const seq = ++reloadSeq;
    try {
      const nextDetail = isCloudMode
        ? await api.cloudProfileDetail(profileId)
        : await api.getProfile(profileId);
      let nextMigration: LocalProfileMigrationItem | null = null;
      if (!isCloudMode) {
        try {
          nextMigration = await api.cloudProfileMigrationStatus(profileId);
        } catch {
          nextMigration = null;
        }
      }
      let nextOptions: string[] = [];
      try {
        nextOptions = await api.listPengelolaOptions();
      } catch {
        nextOptions = [];
      }
      if (seq !== reloadSeq) return;
      if (!force && (savingCount > 0 || isEditingField())) {
        pendingReload = true;
        return;
      }
      detail = nextDetail;
      migrationStatus = nextMigration;
      pengelolaOptions = nextOptions;
      pendingReload = false;
    } catch (e) {
      if (force) showToast("error", errorMessage(e));
    }
  }

  async function migrateProfile() {
    if (!profileId || migrating) return;
    migrating = true;
    try {
      const result = await api.cloudMigrateLocal([profileId]);
      window.dispatchEvent(new CustomEvent("swaloka:cloud-synced"));
      await reload(true);
      if (result.pendingProfiles > 0) {
        showToast(
          "error",
          "Profil belum memiliki Gmail. Login di Chrome profil ini lalu coba migrasi lagi.",
        );
      } else {
        showToast(
          "success",
          `Migrasi selesai: ${result.createdProfiles} profil, ${result.createdChannels} channel, ${result.createdAttributes} atribut baru.`,
        );
      }
    } catch (e) {
      showToast("error", errorMessage(e));
      await reload(true);
    } finally {
      migrating = false;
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
      if (profileId) void reload(false);
    };
    const refreshOnCloudSync = () => {
      if (profileId) void reload(false);
    };
    const flushPendingOnBlur = () => {
      window.setTimeout(() => {
        if (pendingReload && savingCount === 0 && !isEditingField()) {
          pendingReload = false;
          void reload(false);
        }
      }, 150);
    };
    const idleTimer = window.setInterval(() => {
      if (
        document.visibilityState === "visible" &&
        savingCount === 0 &&
        !isEditingField()
      ) {
        void reload(false);
      }
    }, 60_000);
    window.addEventListener("focus", refreshOnFocus);
    window.addEventListener("swaloka:cloud-synced", refreshOnCloudSync);
    document.addEventListener("focusout", flushPendingOnBlur);
    return () => {
      window.clearInterval(idleTimer);
      window.removeEventListener("focus", refreshOnFocus);
      window.removeEventListener("swaloka:cloud-synced", refreshOnCloudSync);
      document.removeEventListener("focusout", flushPendingOnBlur);
    };
  });

  async function persistProfileValue(field: ProfileFieldValue, value: string) {
    if (isCloudMode) {
      if (!field.cloudId) throw new Error("Atribut cloud tidak memiliki ID.");
      await api.cloudSetProfileField(profileId, field.cloudId, value);
    } else {
      await api.setProfileFieldValue(profileId, field.id, value);
    }
  }

  async function saveField(field: ProfileFieldValue) {
    try {
      await trackedSave(() => persistProfileValue(field, field.value));
    } catch (e) {
      showToast("error", errorMessage(e));
      await reload(true);
    }
  }

  async function copyText(value: string) {
    if (!value) {
      showToast("error", "Teks kosong.");
      return;
    }
    try {
      await navigator.clipboard.writeText(value);
      showToast("success", "Teks disalin.");
    } catch {
      showToast("error", "Gagal menyalin teks.");
    }
  }

  async function copyFieldValue(field: ProfileFieldValue) {
    await copyText(field.value);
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
    const serialized = next.length > 0 ? JSON.stringify(next) : "";
    field.value = serialized;
    try {
      await trackedSave(() => persistProfileValue(field, serialized));
    } catch (e) {
      showToast("error", errorMessage(e));
      await reload(true);
    }
  }

  async function togglePengelola(name: string) {
    if (!detail) return;
    if (!isCloudMode && !migrationStatus?.cloudLinked) {
      showToast("error", "Migrasi profil ini ke cloud terlebih dahulu.");
      return;
    }
    const current = detail.pengelola;
    const next = current.includes(name)
      ? current.filter((item) => item !== name)
      : [...current, name].sort((a, b) => a.localeCompare(b));
    detail.pengelola = next;
    try {
      await trackedSave(() =>
        isCloudMode
          ? api.cloudSetProfilePengelola(profileId, next)
          : api.setProfilePengelola(profileId, next),
      );
    } catch (e) {
      showToast("error", errorMessage(e));
      await reload(true);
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
    const serialized = tags.join(", ");
    field.value = serialized;
    try {
      await trackedSave(() => persistProfileValue(field, serialized));
    } catch (e) {
      showToast("error", errorMessage(e));
      await reload(true);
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
    if (!detail) return;
    const position = detail.channelRows.length;
    const tempId = -Date.now();
    const tempRow: ChannelRow = {
      id: tempId,
      name: `Channel ${position + 1}`,
      url: "",
      position,
      attributes: detail.channelFields.map((field) => ({
        fieldId: field.id,
        value: "",
        cloudId: field.cloudId,
      })),
    };
    detail.channelRows = [...detail.channelRows, tempRow];
    try {
      await trackedSave(async () => {
        if (isCloudMode) {
          const created = await api.cloudAddChannelRow(profileId, position);
          if (!detail) return;
          const createdRow: ChannelRow = {
            id: tempId,
            cloudId: created.cloudId,
            name: created.name || tempRow.name,
            url: created.url || "",
            position: created.position ?? position,
            attributes: detail.channelFields.map((field) => ({
              fieldId: field.id,
              cloudId: field.cloudId,
              value: field.cloudId ? created.attributes[field.cloudId] ?? "" : "",
            })),
          };
          detail.channelRows = detail.channelRows.map((row) =>
            row.id === tempId ? createdRow : row,
          );
        } else {
          const created = await api.addChannelRow(profileId);
          if (!detail) return;
          detail.channelRows = detail.channelRows.map((row) =>
            row.id === tempId ? created : row,
          );
        }
      });
    } catch (e) {
      detail.channelRows = detail.channelRows.filter((row) => row.id !== tempId);
      showToast("error", errorMessage(e));
    }
  }

  function channelRowReady(row: ChannelRow): boolean {
    return isCloudMode ? Boolean(row.cloudId) : row.id > 0;
  }

  async function deleteChannelRow(rowId: number) {
    const rowToDelete = detail?.channelRows.find((item) => item.id === rowId);
    if (!rowToDelete || !channelRowReady(rowToDelete)) return;
    const ok = await askConfirm({
      message: "Hapus channel ini beserta seluruh isinya?",
      confirmLabel: "Hapus",
    });
    if (!ok) return;
    try {
      await trackedSave(async () => {
        if (isCloudMode) {
          const row = detail?.channelRows.find((item) => item.id === rowId);
          if (!row?.cloudId) throw new Error("Baris channel cloud tidak memiliki ID.");
          await api.cloudDeleteChannelRow(row.cloudId);
        } else {
          await api.deleteChannelRow(rowId);
        }
      });
      if (detail) {
        detail.channelRows = detail.channelRows.filter((row) => row.id !== rowId);
      }
    } catch (e) {
      showToast("error", errorMessage(e));
    }
  }

  function setLocalChannelCell(rowId: number, fieldId: number, value: string) {
    const row = detail?.channelRows.find((item) => item.id === rowId);
    if (!row) return;
    const existing = row.attributes.find((item) => item.fieldId === fieldId);
    if (existing) existing.value = value;
    else row.attributes.push({ fieldId, value });
  }

  async function saveChannelCell(rowId: number, fieldId: number, value: string) {
    const targetRow = detail?.channelRows.find((item) => item.id === rowId);
    if (!targetRow || !channelRowReady(targetRow)) return;
    setLocalChannelCell(rowId, fieldId, value);
    try {
      await trackedSave(async () => {
        if (isCloudMode) {
          const row = detail?.channelRows.find((item) => item.id === rowId);
          const field = detail?.channelFields.find((item) => item.id === fieldId);
          if (!row?.cloudId || !field?.cloudId) {
            throw new Error("ID channel cloud tidak lengkap.");
          }
          await api.cloudSetChannelCell(row.cloudId, field.cloudId, value);
        } else {
          await api.setChannelCell(rowId, fieldId, value);
        }
      });
    } catch (e) {
      showToast("error", errorMessage(e));
      await reload(true);
    }
  }

  async function saveChannelName(rowId: number, current: string, value: string) {
    const row = detail?.channelRows.find((item) => item.id === rowId);
    if (!row || !channelRowReady(row)) return;
    const next = value.trim();
    if (next === current) return;
    if (!next) {
      showToast("error", "Nama channel tidak boleh kosong.");
      await reload(true);
      return;
    }
    row.name = next;
    try {
      await trackedSave(async () => {
        if (isCloudMode) {
          if (!row?.cloudId) throw new Error("Baris channel cloud tidak memiliki ID.");
          await api.cloudSetChannelName(row.cloudId, next);
        } else {
          await api.setChannelName(rowId, next);
        }
      });
    } catch (e) {
      showToast("error", errorMessage(e));
      await reload(true);
    }
  }

  async function saveChannelUrl(rowId: number, current: string, value: string) {
    const row = detail?.channelRows.find((item) => item.id === rowId);
    if (!row || !channelRowReady(row)) return;
    const next = value.trim();
    if (next === current) return;
    row.url = next;
    try {
      await trackedSave(async () => {
        if (isCloudMode) {
          if (!row?.cloudId) throw new Error("Baris channel cloud tidak memiliki ID.");
          await api.cloudSetChannelUrl(row.cloudId, next);
        } else {
          await api.setChannelUrl(rowId, next);
        }
      });
    } catch (e) {
      showToast("error", errorMessage(e));
      await reload(true);
    }
  }

  async function launch() {
    if (!detail || launching) return;
    launching = true;
    try {
      await api.launchProfile(profileId);
      showToast("success", `Chrome dibuka untuk ${detail.profile.name}.`);
      await reload(true);
    } catch (e) {
      showToast("error", errorMessage(e));
    } finally {
      launching = false;
    }
  }

  async function importCloudProfile() {
    if (!profileId || importing) return;
    importing = true;
    try {
      const result = await api.cloudImport({ pengelola: [], gmail: [] }, [profileId]);
      window.dispatchEvent(new CustomEvent("swaloka:cloud-synced"));
      showToast(
        "success",
        `Profil diimpor: ${result.profiles} profil, ${result.channelRows} baris channel, ${result.definitions} atribut.`,
      );
      const preview = await api.cloudCatalogPreview({ pengelola: [], gmail: [] });
      const imported = preview.profiles.find((item) => item.cloudId === profileId);
      if (imported?.localProfileId) {
        await goto(`/profiles/${imported.localProfileId}`);
      } else {
        await reload(true);
      }
    } catch (e) {
      showToast("error", errorMessage(e));
    } finally {
      importing = false;
    }
  }

  async function removeProfile() {
    if (!detail || deleting) return;
    const ok = await askConfirm({
      message: `Hapus profil "${profileDisplayName}" dari komputer ini beserta data Chrome lokalnya? Profil di cloud tidak ikut terhapus dan penghapusan profil cloud hanya bisa dilakukan lewat web app server.`,
      confirmLabel: "Hapus Lokal",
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
    <a class="btn ghost small" href={isCloudMode ? "/cloud" : "/"}>
      {isCloudMode ? "← Kembali ke Cloud" : "← Kembali ke daftar"}
    </a>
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
        <div class="avatar">{profileDisplayName.slice(0, 1).toUpperCase()}</div>
        <div class="detail-title">
          <h2>{profileDisplayName}</h2>
          <div class="detail-email">{detail.profile.email ?? "Email belum tersedia"}</div>
          <div class="detail-meta">
            {#if isCloudMode}
              Profil cloud · perubahan langsung tersimpan ke server
            {:else}
              {#if detail.profile.sourceDir}Sumber: {detail.profile.sourceDir} · {/if}
              Terakhir dibuka: {formatTime(detail.profile.lastLaunchedAt)}
            {/if}
          </div>
        </div>
        <div class="detail-actions">
          {#if isCloudMode}
            <button
              class="btn primary small"
              type="button"
              onclick={importCloudProfile}
              disabled={importing}
            >
              {importing ? "Mengimpor..." : "Import Profile"}
            </button>
          {:else}
            <button
              class="btn primary small"
              type="button"
              onclick={launch}
              disabled={launching || !detail.profile.dataDir.trim()}
              title={detail.profile.dataDir.trim()
                ? "Buka Chrome untuk profil ini"
                : "Profil cloud belum memiliki folder Chrome lokal"}
            >
              {launching
                ? "Membuka..."
                : detail.profile.dataDir.trim()
                  ? "Buka Chrome"
                  : "Tanpa folder lokal"}
            </button>
            <button class="btn danger small" type="button" onclick={removeProfile} disabled={deleting}>
              {deleting ? "Menghapus..." : "Hapus"}
            </button>
          {/if}
        </div>
      </div>

      {#if isCloudMode}
        <div class="profile-detail-split">
          <div class="split-card">
            <div class="split-title">Profil Cloud</div>
            <div class="hint">
              Profil ini belum diimpor ke desktop. Semua perubahan atribut dan channel langsung
              disimpan ke server cloud.
            </div>
            <div class="hint">
              Cloud profile ID: <code>{profileId}</code>
            </div>
            <div class="hint">
              Gmail: {detail.profile.email || "belum tersedia"}
            </div>
            <span class="chip cloud">Cloud · belum diimport</span>
          </div>
        </div>
      {:else}
        <div class="profile-detail-split">
          <div class="split-card">
            <div class="split-title">Detail Lokal</div>
            <div class="hint">
              Folder Chrome:
              {#if detail.profile.dataDir.trim()}
                <code>{detail.profile.dataDir}</code>
                {#if migrationStatus?.hasLocalFolder}
                  <span class="chip success">Folder tersedia</span>
                {:else}
                  <span class="chip">Folder belum ada</span>
                {/if}
              {:else}
                <span>Belum ada folder Chrome lokal di komputer ini.</span>
              {/if}
            </div>
            <div class="hint">
              Identitas Chrome:
              {migrationStatus?.email || detail.profile.email || "belum tersedia"}
            </div>
            <div class="hint">
              Status: {migrationStatus?.cloudLinked
                ? "Profil lokal tertaut ke cloud"
                : "Profil lokal / belum dimigrasikan"}
            </div>
          </div>
          <div class="split-card">
            <div class="split-title">Detail Cloud</div>
            {#if migrationStatus?.cloudLinked}
              <div class="hint">
                Cloud profile ID: <code>{migrationStatus.cloudProfileId}</code>
              </div>
              <span class="chip success">Tersinkron ke cloud</span>
              {#if migrationStatus.accountKey}
                <div class="hint">Account key: <code>{migrationStatus.accountKey}</code></div>
              {/if}
            {:else if migrationStatus?.migrationNeeded}
              <div class="alert warning">
                Profil ini sudah di-setup lokal tetapi belum ada di cloud.
              </div>
              <button
                class="btn primary small"
                type="button"
                onclick={migrateProfile}
                disabled={migrating}
              >
                {migrating ? "Memigrasikan..." : "Migrasi ke Cloud"}
              </button>
            {:else}
              <div class="hint">
                Profil belum memiliki data lokal yang perlu dimigrasi atau belum tertaut ke cloud.
              </div>
            {/if}
          </div>
        </div>
      {/if}


      <Tabs bind:value={activeTab} class="detail-tabs-ui">
        <TabsList variant="line" class="detail-tabs-list" aria-label="Detail profil">
          <TabsTrigger value="channel">
            Data Channel
            <Badge variant="secondary">{detail.channelRows.length}</Badge>
          </TabsTrigger>
          <TabsTrigger value="profile">
            Data Profile
            <Badge variant="secondary">{detail.fields.length}</Badge>
          </TabsTrigger>
        </TabsList>

        <TabsContent value="channel" class="detail-tab-content">
        <div class="section">
          <div class="section-head">
            <span class="section-title">Data Channel</span>
            <span class="hint">Edit langsung nama, URL, dan atribut channel lalu Enter/blur untuk simpan</span>
          </div>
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
                    />
                  {/if}
                </div>
                <Input
                  class="table-search-input"
                  type="search"
                  placeholder="Cari nama, URL, atau atribut channel..."
                  bind:value={tableSearch}
                />
                <Button size="sm" type="button" onclick={addCurrentChannelRow}>
                  + Channel
                </Button>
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
                <Button variant="ghost" size="sm" type="button" onclick={clearChannelFilters}>
                  Atur ulang filter
                </Button>
              </div>
            {/if}

            {#if hasChannelNarrowing}
              <div class="table-search-meta">
                {filteredChannelRows.length} dari {detail.channelRows.length} channel cocok
              </div>
            {/if}

            <Table class="custom-table channel-table">
              <TableHeader>
                <TableRow>
                  <TableHead class="row-key-col">Nama Channel</TableHead>
                  <TableHead>URL</TableHead>
                  {#each detail.channelFields as field (field.id)}
                    <TableHead title={`${field.name} (${FIELD_TYPE_LABELS[field.fieldType]})`}>
                      <div class="th-content th-static">{field.name}</div>
                    </TableHead>
                  {/each}
                  <TableHead class="row-delete-cell"></TableHead>
                </TableRow>
              </TableHeader>
              <TableBody>
                {#each filteredChannelRows as row (row.id)}
                  <TableRow>
                    <TableCell class="row-key-cell">
                      <div class="cell-input-row">
                        <Input
                          class="cell-input channel-name-input"
                          value={row.name}
                          disabled={!channelRowReady(row)}
                          aria-label={`Nama channel baris ${row.position + 1}`}
                          onchange={(e) => saveChannelName(row.id, row.name, e.currentTarget.value)}
                          onkeydown={(e) => { if (e.key === "Enter") e.currentTarget.blur(); }}
                        />
                        <button
                          type="button"
                          class="btn ghost small cell-copy-btn"
                          title="Copy nama channel"
                          aria-label={`Copy nama channel baris ${row.position + 1}`}
                          onclick={(e) => {
                            const input = e.currentTarget.parentElement?.querySelector("input");
                            void copyText(input?.value ?? row.name);
                          }}
                        >
                          Copy
                        </button>
                      </div>
                    </TableCell>
                    <TableCell>
                      <div class="cell-input-row">
                        <Input
                          class="cell-input channel-url-input"
                          type="url"
                          value={row.url}
                          disabled={!channelRowReady(row)}
                          placeholder="https://..."
                          aria-label={`URL channel baris ${row.position + 1}`}
                          onchange={(e) => saveChannelUrl(row.id, row.url, e.currentTarget.value)}
                          onkeydown={(e) => { if (e.key === "Enter") e.currentTarget.blur(); }}
                        />
                        <button
                          type="button"
                          class="btn ghost small cell-copy-btn"
                          title="Copy URL channel"
                          aria-label={`Copy URL channel baris ${row.position + 1}`}
                          onclick={(e) => {
                            const input = e.currentTarget.parentElement?.querySelector("input");
                            void copyText(input?.value ?? row.url);
                          }}
                        >
                          Copy
                        </button>
                      </div>
                    </TableCell>
                    {#each detail.channelFields as field (field.id)}
                      {@const cell =
                        row.attributes.find((item) => item.fieldId === field.id) ?? {
                          fieldId: field.id,
                          value: "",
                        }}
                      <TableCell>
                        <TableCellEditor
                          {cell}
                          {field}
                          disabled={!channelRowReady(row)}
                          onSave={(value) => saveChannelCell(row.id, field.id, value)}
                        />
                      </TableCell>
                    {/each}
                    <TableCell class="row-delete-cell">
                      <Button
                        variant="ghost"
                        size="icon-sm"
                        class="icon-btn"
                        type="button"
                        title="Hapus channel"
                        aria-label="Hapus channel"
                        disabled={!channelRowReady(row)}
                        onclick={() => deleteChannelRow(row.id)}
                      >
                        ×
                      </Button>
                    </TableCell>
                  </TableRow>
                {:else}
                  <TableRow>
                    <TableCell
                      colspan={detail.channelFields.length + 3}
                      style="padding: 16px; color: var(--text-muted); font-size: 12px;"
                    >
                      {#if detail.channelRows.length === 0}
                        Belum ada channel. Klik "+ Channel" untuk menambah channel pertama.
                      {:else}
                        Tidak ada channel yang cocok dengan pencarian atau filter.
                      {/if}
                    </TableCell>
                  </TableRow>
                {/each}
              </TableBody>
            </Table>
          </div>
        </div>
        </TabsContent>
        <TabsContent value="profile" class="detail-tab-content">
        <div class="section">
          <div class="section-head">
            <span class="section-title">Data Profile</span>
            <span class="hint">Field Pengelola adalah field tetap; data lain dinamis dari server</span>
          </div>
          <div class="field-item pengelola-fixed-card">
            <div class="field-label-row">
              <span class="field-label">Pengelola</span>
              <span class="type-badge">Field tetap</span>
            </div>
            {#if pengelolaChoices.length === 0}
              <div class="hint">
                Belum ada karyawan aktif. Tambahkan karyawan di halaman server Studio Sync.
              </div>
            {:else}
              <div class="assign-items">
                {#each pengelolaChoices as name (name)}
                  <button
                    type="button"
                    class="assign-chip"
                    class:active={detail.pengelola.includes(name)}
                    onclick={() => togglePengelola(name)}
                    disabled={!isCloudMode && !migrationStatus?.cloudLinked}
                    title={isCloudMode || migrationStatus?.cloudLinked
                      ? "Klik untuk menautkan atau melepas Pengelola"
                      : "Migrasi profil ini ke cloud terlebih dahulu"}
                  >
                    {name}
                  </button>
                {/each}
              </div>
              {#if !isCloudMode && !migrationStatus?.cloudLinked}
                <div class="hint">
                  Migrasi profil ini ke cloud dulu sebelum menautkan Pengelola.
                </div>
              {:else}
                <div class="hint">Klik nama untuk menautkan atau melepas Pengelola.</div>
              {/if}
            {/if}
          </div>
          {#if detail.fields.length === 0}
            <div class="hint">
              Belum ada Data Profile. Atur definisi data di web server terlebih dahulu.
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
                  {#if field.fieldType === "str" || field.fieldType === "password"}
                    <div class="field-input-row">
                      {#if isPasswordField(field)}
                        <input
                          class="input"
                          type={passwordVisible[field.id] ? "text" : "password"}
                          placeholder="Password"
                          autocomplete="off"
                          bind:value={field.value}
                          onchange={() => saveField(field)}
                        />
                        <button
                          type="button"
                          class="btn ghost small field-copy-btn icon-btn"
                          title={passwordVisible[field.id] ? "Sembunyikan password" : "Tampilkan password"}
                          aria-label={passwordVisible[field.id] ? `Sembunyikan ${field.name}` : `Tampilkan ${field.name}`}
                          onclick={() => togglePasswordVisibility(field.id)}
                        >
                          <PasswordEyeIcon visible={passwordVisible[field.id]} />
                        </button>
                      {:else}
                        <input
                          class="input"
                          placeholder="Teks"
                          bind:value={field.value}
                          onchange={() => saveField(field)}
                        />
                      {/if}
                      <button
                        type="button"
                        class="btn ghost small field-copy-btn"
                        title="Copy teks"
                        aria-label={`Copy ${field.name}`}
                        onclick={() => copyFieldValue(field)}
                      >
                        Copy
                      </button>
                    </div>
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
        </TabsContent>
      </Tabs>
    </div>
  {/if}
</div>
