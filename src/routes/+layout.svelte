<script lang="ts">
  import "../app.css";
  import { onMount } from "svelte";
  import Sidebar from "$lib/components/Sidebar.svelte";
  import ConfirmDialog from "$lib/components/ConfirmDialog.svelte";
  import UpdateDialog from "$lib/components/UpdateDialog.svelte";
  import { api, errorMessage } from "$lib/api";
  import { showToast, toastStore } from "$lib/toast.svelte";
  import { update } from "$lib/updateStore.svelte";
  import type { AppInfo } from "$lib/types";

  let { children } = $props();
  let appInfo = $state<AppInfo | null>(null);

  onMount(async () => {
    try {
      appInfo = await api.getAppInfo();
    } catch (e) {
      showToast("error", errorMessage(e));
    }
    void update.check();
  });
</script>

<div class="app-shell">
  <Sidebar {appInfo} />
  <main class="main">
    {@render children()}
  </main>
  {#if toastStore.current}
    <div class="toast {toastStore.current.kind}" role="status">{toastStore.current.text}</div>
  {/if}
  <ConfirmDialog />
  <UpdateDialog />
</div>
