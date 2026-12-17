<script lang="ts">
  import { update } from "$lib/updateStore.svelte";
</script>

<svelte:window
  onkeydown={(e) => {
    if (e.key === "Escape" && update.open && !update.installing) update.open = false;
  }}
/>

{#if update.open}
  <div
    class="modal-backdrop"
    role="presentation"
    onclick={(e) => {
      if (e.target === e.currentTarget && !update.installing) update.open = false;
    }}
  >
    <div class="modal modal-small" role="dialog" aria-modal="true" aria-label="Pembaruan tersedia">
      <div class="modal-header">
        <div>
          <h2>Pembaruan tersedia</h2>
          {#if update.available}
            <p>
              Versi <strong>{update.available.version}</strong> sudah tersedia. Aplikasi akan
              dijalankan ulang setelah pemasangan selesai.
            </p>
          {/if}
        </div>
        <button
          class="icon-btn"
          type="button"
          title="Tutup"
          aria-label="Tutup"
          onclick={() => (update.open = false)}
          disabled={update.installing}
        >
          ×
        </button>
      </div>

      {#if update.available}
        <div class="modal-body">
          {#if update.available.body}
            <div class="update-notes">
              <pre>{update.available.body}</pre>
            </div>
          {/if}

          {#if update.installing}
            <div class="update-progress" role="status" aria-live="polite">
              <div class="update-progress-head">
                <span>Mengunduh pembaruan...</span>
                <span>{update.percent}%</span>
              </div>
              <div class="update-progress-track">
                <div class="update-progress-bar" style={`width:${update.percent}%`}></div>
              </div>
            </div>
          {/if}

          {#if update.error}
            <div class="alert error" role="alert">{update.error}</div>
          {/if}
        </div>
      {/if}

      <div class="modal-footer">
        <div></div>
        <div style="display: flex; gap: 8px;">
          <button
            class="btn"
            type="button"
            disabled={update.installing}
            onclick={() => (update.open = false)}
          >
            Nanti
          </button>
          <button
            class="btn primary"
            type="button"
            disabled={update.installing || !update.available}
            onclick={() => update.install()}
          >
            {update.error ? "Coba lagi" : "Perbarui"}
          </button>
        </div>
      </div>
    </div>
  </div>
{/if}
