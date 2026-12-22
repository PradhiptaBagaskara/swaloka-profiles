<script lang="ts">
  import { goto } from "$app/navigation";
  import type { CloudCatalogProfile } from "$lib/types";

  let {
    profiles,
    importingId,
    onImport,
  }: {
    profiles: CloudCatalogProfile[];
    importingId: string | null;
    onImport: (profile: CloudCatalogProfile) => void;
  } = $props();

  function displayName(profile: CloudCatalogProfile): string {
    return profile.name || profile.email || profile.cloudId;
  }

  function detailHref(profile: CloudCatalogProfile): string {
    return profile.localProfileId
      ? `/profiles/${profile.localProfileId}`
      : `/profiles/${profile.cloudId}?source=cloud`;
  }
</script>

<div class="profile-grid">
  {#each profiles as profile (profile.cloudId)}
    <article class="profile-card">
      <a class="profile-card-link" href={detailHref(profile)}>
        <div class="avatar">{displayName(profile).slice(0, 1).toUpperCase()}</div>
        <div class="profile-card-body">
          <div class="profile-name-row">
            <span class="profile-name" title={displayName(profile)}>{displayName(profile)}</span>
            {#if profile.email && profile.name}
              <span class="profile-email" title={profile.email}>{profile.email}</span>
            {/if}
            {#if profile.localProfileId}
              <span class="chip success">Sudah di desktop</span>
            {:else}
              <span class="chip cloud">Cloud</span>
            {/if}
          </div>
          {#if profile.pengelola.length > 0 || profile.channelCount > 0}
            <div class="chips profile-card-attrs">
              {#each [...profile.pengelola].sort((a, b) => a.localeCompare(b)) as pengelola (pengelola)}
                <span class="chip card-attr-chip">
                  <span class="card-attr-key">Pengelola</span>
                  <span class="card-attr-sep">:</span>
                  <span class="card-attr-value">{pengelola}</span>
                </span>
              {/each}
              <span class="chip">{profile.channelCount} channel</span>
            </div>
          {/if}
          {#if profile.cardFields.length > 0}
            <div class="chips profile-card-attrs">
              {#each profile.cardFields as attr (attr.fieldId)}
                <span class="chip card-attr-chip" title={`${attr.name}: ${attr.value}`}>
                  <span class="card-attr-key">{attr.name}</span>
                  <span class="card-attr-sep">:</span>
                  <span class="card-attr-value">{attr.value}</span>
                </span>
              {/each}
            </div>
          {/if}
        </div>
      </a>
      <div class="profile-card-actions">
        {#if profile.localProfileId}
          <button
            class="btn primary small card-launch"
            type="button"
            onclick={() => goto(detailHref(profile))}
          >
            Buka Profil
          </button>
        {:else}
          <button
            class="btn primary small card-launch"
            type="button"
            onclick={() => onImport(profile)}
            disabled={importingId === profile.cloudId}
          >
            {importingId === profile.cloudId ? "Mengimpor..." : "Import Profile"}
          </button>
        {/if}
      </div>
    </article>
  {/each}
</div>
