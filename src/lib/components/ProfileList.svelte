<script lang="ts">
  import type { ProfileSummary } from "$lib/types";

  let {
    profiles,
    loading,
    launchingId,
    onLaunch,
  }: {
    profiles: ProfileSummary[];
    loading: boolean;
    launchingId: string | null;
    onLaunch: (id: string) => void;
  } = $props();
</script>

<div class="list-meta">
  <span>{profiles.length} profil</span>
  {#if loading}
    <span class="loading-text">Memuat...</span>
  {/if}
</div>

{#if profiles.length === 0}
  <div class="empty-state">
    <h3>{loading ? "Memuat profil..." : "Belum ada profil"}</h3>
    <p>
      Klik "Impor Profil" untuk mengambil profil dari Chrome, klik "+ Profil Baru" untuk
      membuat profile baru, atau ubah kata kunci/filter.
    </p>
  </div>
{:else}
  <div class="profile-grid">
    {#each profiles as profile (profile.id)}
      <article class="profile-card">
        <a class="profile-card-link" href={`/profiles/${profile.id}`}>
          <div class="avatar">
            {(profile.name || profile.email || "?").slice(0, 1).toUpperCase()}
          </div>
          <div class="profile-card-body">
            <div class="profile-name-row">
              <span class="profile-name" title={profile.name}>{profile.name}</span>
              {#if profile.email}
                <span class="profile-email" title={profile.email}>{profile.email}</span>
              {:else}
                <span class="profile-email">Email belum tersedia</span>
              {/if}
              {#if !profile.dataDir.trim()}
                <span class="chip" title="Profil hanya metadata cloud; folder Chrome lokal belum ada">Cloud</span>
              {/if}
            </div>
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
          <button
            class="btn primary small card-launch"
            type="button"
            title={profile.dataDir.trim()
              ? "Buka Chrome untuk profil ini"
              : "Profil cloud belum memiliki folder Chrome lokal"}
            onclick={() => onLaunch(profile.id)}
            disabled={launchingId === profile.id || !profile.dataDir.trim()}
          >
            {launchingId === profile.id
              ? "Membuka..."
              : profile.dataDir.trim()
                ? "Buka Chrome"
                : "Tanpa folder lokal"}
          </button>
        </div>
      </article>
    {/each}
  </div>
{/if}
