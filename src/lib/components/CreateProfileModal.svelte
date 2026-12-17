<script lang="ts">
  import { api, errorMessage } from "$lib/api";
  import type { ProfileSummary } from "$lib/types";

  let {
    onClose,
    onCreated,
  }: {
    onClose: () => void;
    onCreated: (profile: ProfileSummary) => void | Promise<void>;
  } = $props();

  let name = $state("");
  let email = $state("");
  let submitting = $state(false);
  let error = $state<string | null>(null);

  async function submit(e: Event) {
    e.preventDefault();
    const trimmedName = name.trim();
    if (!trimmedName || submitting) return;
    submitting = true;
    error = null;
    try {
      const trimmedEmail = email.trim();
      const profile = await api.createProfile(
        trimmedName,
        trimmedEmail ? trimmedEmail : null,
      );
      await onCreated(profile);
    } catch (err) {
      error = errorMessage(err);
    } finally {
      submitting = false;
    }
  }
</script>

<svelte:window
  onkeydown={(e) => {
    if (e.key === "Escape" && !submitting) onClose();
  }}
/>

<div
  class="modal-backdrop"
  role="presentation"
  onclick={(e) => {
    if (e.target === e.currentTarget && !submitting) onClose();
  }}
>
  <div class="modal modal-small" role="dialog" aria-modal="true" aria-label="Buat profil baru">
    <div class="modal-header">
      <div>
        <h2>Buat Profil Baru</h2>
        <p>Profil baru dimulai kosong dengan direktori data terisolasi sendiri.</p>
      </div>
      <button
        class="icon-btn"
        type="button"
        title="Tutup"
        aria-label="Tutup"
        onclick={onClose}
        disabled={submitting}
      >
        ×
      </button>
    </div>
    <form class="modal-form" onsubmit={submit}>
      <div class="modal-body">
        {#if error}
          <div class="alert error">{error}</div>
        {/if}
        <label class="form-field">
          <span class="form-label">Nama profil <span class="required">*</span></span>
          <input
            class="input"
            placeholder="mis. Kerja Baru"
            bind:value={name}
            disabled={submitting}
          />
        </label>
        <label class="form-field">
          <span class="form-label">Email Google (opsional)</span>
          <input
            class="input"
            type="email"
            placeholder="nama@gmail.com"
            bind:value={email}
            disabled={submitting}
          />
        </label>
      </div>
      <div class="modal-footer">
        <div></div>
        <div style="display: flex; gap: 8px;">
          <button class="btn" type="button" onclick={onClose} disabled={submitting}>Batal</button>
          <button class="btn primary" type="submit" disabled={submitting || !name.trim()}>
            {submitting ? "Membuat..." : "Buat Profil"}
          </button>
        </div>
      </div>
    </form>
  </div>
</div>
