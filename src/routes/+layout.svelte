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

  onMount(() => {
    const loadInfo = async () => {
      try {
        appInfo = await api.getAppInfo();
      } catch (e) {
        showToast("error", errorMessage(e));
      }
    };
    void loadInfo();
    void update.check();

    let syncInFlight = false;
    let syncPending = false;
    const runAutoSync = async () => {
      if (syncInFlight) {
        syncPending = true;
        return;
      }
      if (document.visibilityState === "hidden") return;
      syncInFlight = true;
      try {
        const result = await api.cloudSyncNow(true);
        if (!result.skipped && (result.pushed > 0 || result.pulled > 0 || result.conflicts > 0)) {
          window.dispatchEvent(new CustomEvent("swaloka:cloud-synced", { detail: result }));
          if (result.conflicts > 0) {
            showToast("error", `${result.conflicts} konflik sinkronisasi menunggu diseleksi.`);
          }
        }
      } catch {
        // Sinkronisasi otomatis tidak boleh mengganggu pemakaian lokal.
      } finally {
        syncInFlight = false;
        if (syncPending) {
          syncPending = false;
          void runAutoSync();
        }
      }
    };
    const onFocus = () => {
      if (document.visibilityState === "visible") void runAutoSync();
    };
    const onVisibilityChange = () => {
      if (document.visibilityState === "visible") void runAutoSync();
    };
    const startupTimer = setTimeout(() => void runAutoSync(), 1200);
    const idleTimer = window.setInterval(() => {
      if (document.visibilityState === "visible") void runAutoSync();
    }, 60_000);
    window.addEventListener("focus", onFocus);
    document.addEventListener("visibilitychange", onVisibilityChange);
    return () => {
      clearTimeout(startupTimer);
      clearInterval(idleTimer);
      window.removeEventListener("focus", onFocus);
      document.removeEventListener("visibilitychange", onVisibilityChange);
    };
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
