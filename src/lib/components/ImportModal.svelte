<script lang="ts">
  import { onMount } from "svelte";
  import { api, errorMessage } from "$lib/api";
  import type { ChromeProfileCandidate, ImportOutcome } from "$lib/types";

  let {
    onClose,
    onImported,
  }: {
    onClose: () => void;
    onImported: (outcomes: ImportOutcome[]) => void | Promise<void>;
  } = $props();

  let candidates = $state<ChromeProfileCandidate[] | null>(null);
  let selectedDirs = $state<string[]>([]);
  let error = $state<string | null>(null);
  let importing = $state(false);
  let results = $state<ImportOutcome[]>([]);

  let allSelected = $derived(
    candidates !== null && candidates.length > 0 && selectedDirs.length === candidates.length,
  );

  onMount(async () => {
    try {
      candidates = await api.listDetectedChromeProfiles();
    } catch (e) {
      candidates = [];
      error = errorMessage(e);
    }
  });

  function toggleDir(dirName: string) {
    selectedDirs = selectedDirs.includes(dirName)
      ? selectedDirs.filter((dir) => dir !== dirName)
      : [...selectedDirs, dirName];
  }

  function toggleAll() {
    if (!candidates) return;
    selectedDirs = allSelected ? [] : candidates.map((candidate) => candidate.dirName);
  }

  async function runImport() {
    if (selectedDirs.length === 0 || importing) return;
    importing = true;
    error = null;
    results = [];
    try {
      const outcomes = await api.importChromeProfiles(selectedDirs);
      results = outcomes;
      const importedCount = outcomes.filter((outcome) => outcome.profileId).length;
      await onImported(outcomes);
      const allClean = outcomes.every(
        (outcome) => !outcome.error && outcome.warnings.length === 0,
      );
      if (allClean) {
        onClose();
      } else if (importedCount > 0) {
        selectedDirs = [];
      }
    } catch (e) {
      error = errorMessage(e);
    } finally {
      importing = false;
    }
  }
</script>

<svelte:window
  onkeydown={(e) => {
    if (e.key === "Escape" && !importing) onClose();
  }}
/>

<div
  class="modal-backdrop"
  role="presentation"
  onclick={(e) => {
    if (e.target === e.currentTarget && !importing) onClose();
  }}
>
  <div class="modal" role="dialog" aria-modal="true" aria-label="Impor profil Chrome">
    <div class="modal-header">
      <div>
        <h2>Impor Profil dari Chrome</h2>
        <p>
          Setiap profil disalin ke direktori data terisolasi sendiri dan dijalankan dengan
          --user-data-dir terpisah.
        </p>
      </div>
      <button
        class="icon-btn"
        type="button"
        title="Tutup"
        aria-label="Tutup"
        onclick={onClose}
        disabled={importing}
      >
        ×
      </button>
    </div>

    <div class="modal-body">
      {#if error}
        <div class="alert error">{error}</div>
      {/if}

      {#if results.length > 0}
        <div
          class="alert {results.every((outcome) => !outcome.error && outcome.warnings.length === 0)
            ? 'success'
            : 'warning'}"
        >
          Impor selesai: {results.filter((outcome) => outcome.profileId).length} profil berhasil.
        </div>
        <div class="outcome-list">
          {#each results as outcome (outcome.sourceDir)}
            <div class="outcome-item">
              <strong>{outcome.name ?? outcome.sourceDir}</strong>
              {#if outcome.email}<span>{outcome.email}</span>{/if}
              {#if outcome.error}
                <div class="alert error">{outcome.error}</div>
              {/if}
              {#if outcome.warnings.length > 0}
                <ul>
                  {#each outcome.warnings as warning}<li>{warning}</li>{/each}
                </ul>
              {/if}
            </div>
          {/each}
        </div>
      {/if}

      {#if candidates === null}
        <div class="loading-text">Mendeteksi profil Chrome...</div>
      {:else if candidates.length === 0 && !error}
        <div class="empty-state">
          <h3>Tidak ada profil Chrome yang terdeteksi</h3>
          <p>
            Pastikan Google Chrome sudah pernah dijalankan dan memiliki profil di direktori
            data pengguna Chrome.
          </p>
        </div>
      {:else if candidates.length > 0}
        <div class="candidate-list">
          {#each candidates as candidate (candidate.dirName)}
            <label
              class="candidate-row"
              class:selected={selectedDirs.includes(candidate.dirName)}
            >
              <input
                type="checkbox"
                checked={selectedDirs.includes(candidate.dirName)}
                onchange={() => toggleDir(candidate.dirName)}
                disabled={importing}
              />
              <span class="candidate-info">
                <span class="candidate-name">{candidate.name}</span>
                {#if candidate.email}
                  <span class="candidate-email">{candidate.email}</span>
                {/if}
                <span class="candidate-dir">{candidate.dirName}</span>
              </span>
            </label>
          {/each}
        </div>
      {/if}
    </div>

    <div class="modal-footer">
      <div>
        {#if candidates && candidates.length > 0}
          <button
            class="btn ghost small"
            type="button"
            onclick={toggleAll}
            disabled={importing}
          >
            {allSelected ? "Batal pilih semua" : "Pilih semua"}
          </button>
        {/if}
      </div>
      <div style="display: flex; gap: 8px;">
        <button class="btn" type="button" onclick={onClose} disabled={importing}>Tutup</button>
        <button
          class="btn primary"
          type="button"
          onclick={runImport}
          disabled={importing || selectedDirs.length === 0}
        >
          {importing ? "Mengimpor..." : `Impor (${selectedDirs.length})`}
        </button>
      </div>
    </div>
  </div>
</div>
