<script lang="ts">
  import { confirmStore } from "$lib/confirm.svelte";

  function close(result: boolean) {
    confirmStore.current?.resolve(result);
  }
</script>

<svelte:window
  onkeydown={(e) => {
    if (e.key === "Escape") close(false);
  }}
/>

{#if confirmStore.current}
  {@const options = confirmStore.current.options}
  <div
    class="modal-backdrop confirm-backdrop"
    role="presentation"
    onclick={(e) => {
      if (e.target === e.currentTarget) close(false);
    }}
  >
    <div
      class="modal modal-small"
      role="alertdialog"
      aria-modal="true"
      aria-label={options.title ?? "Konfirmasi"}
    >
      <div class="modal-header">
        <div>
          <h2>{options.title ?? "Konfirmasi"}</h2>
        </div>
      </div>
      <div class="modal-body">
        <p class="confirm-message">{options.message}</p>
      </div>
      <div class="modal-footer">
        <div></div>
        <div style="display: flex; gap: 8px;">
          <button class="btn" type="button" onclick={() => close(false)}>
            {options.cancelLabel ?? "Batal"}
          </button>
          <button class="btn danger-solid" type="button" onclick={() => close(true)}>
            {options.confirmLabel ?? "Hapus"}
          </button>
        </div>
      </div>
    </div>
  </div>
{/if}
