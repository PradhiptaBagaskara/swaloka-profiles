<script lang="ts">
  import { onMount } from "svelte";
  import { page } from "$app/state";
  import { getVersion } from "@tauri-apps/api/app";
  import { update } from "$lib/updateStore.svelte";
  import type { AppInfo } from "$lib/types";

  let { appInfo }: { appInfo: AppInfo | null } = $props();

  const navItems = [
    {
      href: "/",
      label: "Profil",
      icon: "M4 7a2 2 0 0 1 2-2h4l2 2h6a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2z",
    },
    {
      href: "/cloud",
      label: "Cloud",
      icon: "M7 18h10a4 4 0 0 0 .5-7.97A6 6 0 0 0 6 10a4 4 0 0 0 1 8z",
    },
  ];

  let collapsed = $state(false);
  let version = $state("");
  let pathname = $derived(page.url.pathname);

  onMount(() => {
    try {
      collapsed = localStorage.getItem("swaloka.sidebar.collapsed") === "1";
    } catch {
      collapsed = false;
    }
    void getVersion()
      .then((value) => (version = value))
      .catch(() => {});
  });

  function toggleCollapsed() {
    collapsed = !collapsed;
    try {
      localStorage.setItem("swaloka.sidebar.collapsed", collapsed ? "1" : "0");
    } catch {
      // abaikan bila localStorage tidak tersedia
    }
  }

  function isActive(href: string): boolean {
    if (href === "/") {
      return pathname === "/" || pathname.startsWith("/profiles");
    }
    return pathname === href || pathname.startsWith(`${href}/`);
  }
</script>

<aside class="sidebar" class:collapsed>
  <div class="sidebar-top">
    <div class="brand">
      <div class="brand-logo">S</div>
      <div class="brand-text">
        <div class="brand-title">Swaloka Profiles</div>
        <div class="brand-subtitle">Manajer Profil Chrome</div>
      </div>
    </div>
    <button
      class="collapse-btn"
      type="button"
      onclick={toggleCollapsed}
      title={collapsed ? "Perluas sidebar" : "Ciutkan sidebar"}
      aria-label={collapsed ? "Perluas sidebar" : "Ciutkan sidebar"}
    >
      {collapsed ? "»" : "«"}
    </button>
  </div>

  <nav class="nav" aria-label="Navigasi utama">
    {#each navItems as item (item.href)}
      <a
        class="nav-link"
        class:active={isActive(item.href)}
        href={item.href}
        title={collapsed ? item.label : undefined}
      >
        <span class="nav-icon" aria-hidden="true">
          <svg
            viewBox="0 0 24 24"
            width="18"
            height="18"
            fill="none"
            stroke="currentColor"
            stroke-width="1.8"
            stroke-linecap="round"
            stroke-linejoin="round"
          >
            <path d={item.icon} />
          </svg>
        </span>
        <span class="nav-label">{item.label}</span>
      </a>
    {/each}
  </nav>

  <div class="sidebar-footer">
    {#if appInfo}
      <div><span class="footer-label">Direktori data</span></div>
      <div class="footer-path" title={appInfo.dataDir}>{appInfo.dataDir}</div>
      <div class="footer-path" title={appInfo.chromeExecutable ?? ""}>
        Chrome: {appInfo.chromeExecutable ? "terdeteksi" : "tidak ditemukan"}
      </div>
    {:else}
      <div>Memuat info...</div>
    {/if}
    {#if version}
      <div class="footer-version">v{version}</div>
    {/if}
    <button
      class="btn ghost small sidebar-update-btn"
      type="button"
      disabled={update.checking || update.installing}
      onclick={() => update.check(true)}
    >
      {update.checking ? "Memeriksa..." : update.installing ? "Memasang..." : "Cek pembaruan"}
    </button>
  </div>
</aside>
