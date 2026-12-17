<script lang="ts">
  import { untrack } from "svelte";
  import { api, errorMessage } from "$lib/api";
  import { askConfirm } from "$lib/confirm.svelte";
  import { showToast } from "$lib/toast.svelte";
  import { FIELD_TYPE_LABELS } from "$lib/types";
  import type { AttributeScope, KvField, KvFieldOption, KvFieldType } from "$lib/types";

  let {
    field,
    optionCounts,
    onChanged,
    onDeleted,
    onClose,
  }: {
    field: KvField;
    optionCounts: Record<string, number>;
    onChanged: () => void | Promise<void>;
    onDeleted: () => void | Promise<void>;
    onClose: () => void;
  } = $props();

  const TYPE_DESCRIPTIONS: Record<KvFieldType, string> = {
    str: "Teks bebas satu nilai.",
    angka: "Angka bulat atau desimal.",
    date: "Tanggal (YYYY-MM-DD).",
    datetime: "Tanggal dan waktu.",
    option: "Pilihan tunggal dari daftar opsi.",
    multioption: "Pilihan banyak dari daftar opsi.",
    tags: "Tag teks bebas (comma-separated), diisi per profil atau per channel.",
    label: "Label dari opsi umum yang dibuat di sini, dipilih per profil atau per channel.",
  };

  let nameDraft = $state(untrack(() => field.name));
  let optionText = $state("");
  let adding = $state(false);
  let changingScope = $state(false);

  async function changeScope(scope: AttributeScope) {
    if (changingScope || field.scope === scope) return;
    changingScope = true;
    try {
      await api.setFilterFieldScope(field.id, scope);
      await onChanged();
      showToast(
        "success",
        scope === "channel"
          ? "Atribut dipindahkan ke Atribut Channel."
          : "Atribut dipindahkan ke Atribut Profil.",
      );
    } catch (e) {
      showToast("error", errorMessage(e));
    } finally {
      changingScope = false;
    }
  }

  async function saveName() {
    const trimmed = nameDraft.trim();
    if (!trimmed) {
      nameDraft = field.name;
      showToast("error", "Nama atribut tidak boleh kosong.");
      return;
    }
    if (trimmed === field.name) return;
    try {
      await api.renameFilterField(field.id, trimmed);
      await onChanged();
      showToast("success", "Nama atribut diperbarui.");
    } catch (e) {
      showToast("error", errorMessage(e));
      nameDraft = field.name;
    }
  }

  function handleNameKeydown(event: KeyboardEvent) {
    if (event.key === "Enter") {
      event.preventDefault();
      (event.currentTarget as HTMLInputElement).blur();
    } else if (event.key === "Escape") {
      nameDraft = field.name;
      (event.currentTarget as HTMLInputElement).blur();
    }
  }

  async function toggleShowInFilter() {
    const next = !field.showInFilter;
    try {
      await api.setFilterFieldShowInFilter(field.id, next);
      await onChanged();
      showToast(
        "success",
        next
          ? field.scope === "channel"
            ? "Atribut ditampilkan di filter channel."
            : "Atribut ditampilkan di filter profil."
          : field.scope === "channel"
            ? "Atribut disembunyikan dari filter channel."
            : "Atribut disembunyikan dari filter profil.",
      );
    } catch (e) {
      showToast("error", errorMessage(e));
    }
  }

  async function toggleShowInCard() {
    const next = !field.showInCard;
    try {
      await api.setFilterFieldShowInCard(field.id, next);
      await onChanged();
      showToast(
        "success",
        next
          ? "Atribut ditampilkan di kartu profil."
          : "Atribut disembunyikan dari kartu profil.",
      );
    } catch (e) {
      showToast("error", errorMessage(e));
    }
  }

  function parseOptionInput(raw: string): string[] {
    const existing = new Set(field.options.map((option) => option.name.toLowerCase()));
    const seen = new Set<string>();
    const names: string[] = [];
    for (const part of raw.split(/[\n,]+/)) {
      const name = part.trim();
      if (!name) continue;
      const lower = name.toLowerCase();
      if (existing.has(lower) || seen.has(lower)) continue;
      seen.add(lower);
      names.push(name);
    }
    return names;
  }

  async function addOptions(e: Event) {
    e.preventDefault();
    const names = parseOptionInput(optionText);
    if (names.length === 0 || adding) {
      if (optionText.trim() && names.length === 0) {
        showToast("error", "Opsi tersebut sudah ada.");
      }
      return;
    }
    adding = true;
    let added = 0;
    let firstError: string | null = null;
    for (const name of names) {
      try {
        await api.createFilterFieldOption(field.id, name);
        added += 1;
      } catch (err) {
        if (!firstError) firstError = errorMessage(err);
      }
    }
    optionText = "";
    adding = false;
    await onChanged();
    if (added > 0) {
      showToast(
        "success",
        `${added} opsi ditambahkan${firstError ? `; ${names.length - added} dilewati` : ""}.`,
      );
    } else {
      showToast("error", firstError ?? "Gagal menambah opsi.");
    }
  }

  async function removeOption(option: KvFieldOption) {
    const ok = await askConfirm({
      message:
        field.scope === "channel"
          ? `Hapus opsi "${option.name}"? Nilai opsi ini pada channel di semua profil akan dibersihkan.`
          : `Hapus opsi "${option.name}"? Nilai opsi ini pada atribut "${field.name}" di semua profil akan dibersihkan.`,
      confirmLabel: "Hapus",
    });
    if (!ok) return;
    try {
      await api.deleteFilterFieldOption(option.id);
      await onChanged();
    } catch (e) {
      showToast("error", errorMessage(e));
    }
  }

  async function removeField() {
    const ok = await askConfirm({
      message:
        field.scope === "channel"
          ? `Hapus atribut channel "${field.name}"? Kolom dan semua nilai atribut ini di semua baris channel akan ikut terhapus.`
          : `Hapus atribut "${field.name}"? Semua nilai atribut ini di semua profil akan ikut terhapus.`,
      confirmLabel: "Hapus",
    });
    if (!ok) return;
    try {
      await api.deleteFilterField(field.id);
      showToast("success", "Atribut dihapus.");
      await onDeleted();
    } catch (e) {
      showToast("error", errorMessage(e));
    }
  }

  function optionCount(option: KvFieldOption): number {
    return optionCounts[`${field.id}:${option.name}`] ?? 0;
  }

  function hasOptions(fieldType: KvFieldType): boolean {
    return fieldType === "option" || fieldType === "multioption" || fieldType === "label";
  }
</script>

<svelte:window
  onkeydown={(e) => {
    if (e.key === "Escape") onClose();
  }}
/>

<aside class="attribute-drawer" aria-label={`Detail atribut ${field.name}`}>
  <div class="attribute-drawer-head">
    <div class="attribute-drawer-title">
      <span class="attribute-drawer-name">{field.name}</span>
      <span class="type-badge">{FIELD_TYPE_LABELS[field.fieldType]}</span>
      <span class="scope-badge">
        {field.scope === "channel" ? "Atribut Channel" : "Atribut Profil"}
      </span>
      {#if field.isBuiltin}
        <span class="builtin-badge">Bawaan</span>
      {/if}
    </div>
    <button class="icon-btn" type="button" title="Tutup" aria-label="Tutup" onclick={onClose}>
      ×
    </button>
  </div>

  <p class="attribute-type-desc">{TYPE_DESCRIPTIONS[field.fieldType]}</p>

  <div class="attribute-field-group">
    <span class="form-label">Scope atribut</span>
    {#if field.isBuiltin}
      <span class="hint">
        Atribut bawaan selalu ber-scope {field.scope === "channel"
          ? "Atribut Channel"
          : "Atribut Profil"}.
      </span>
    {:else}
      <div class="scope-tabs" role="group" aria-label="Scope atribut">
        <button
          type="button"
          class="scope-tab"
          class:active={field.scope === "profile"}
          onclick={() => changeScope("profile")}
          disabled={changingScope}
        >
          Atribut Profil
        </button>
        <button
          type="button"
          class="scope-tab"
          class:active={field.scope === "channel"}
          onclick={() => changeScope("channel")}
          disabled={changingScope}
        >
          Atribut Channel
        </button>
      </div>
      <span class="hint">
        Atribut Channel menjadi kolom tabel channel di detail profil dan bisa difilter di tabel
        channel maupun daftar profil; tidak tampil sebagai input Atribut Profil.
      </span>
    {/if}
  </div>

  <div class="attribute-field-group">
    <label class="form-label" for="attribute-name">Nama atribut</label>
    <input
      id="attribute-name"
      class="input"
      bind:value={nameDraft}
      onchange={saveName}
      onkeydown={handleNameKeydown}
    />
    <span class="hint">Enter untuk simpan, Escape untuk batal.</span>
  </div>

  <div class="attribute-field-group">
    <label class="attribute-switch">
      <input
        type="checkbox"
        checked={field.showInFilter}
        onchange={toggleShowInFilter}
      />
      <span class="attribute-switch-track" aria-hidden="true">
        <span class="attribute-switch-thumb"></span>
      </span>
      <span class="attribute-switch-text">
        <span class="attribute-switch-title">
          {field.scope === "channel"
            ? "Tampilkan di filter channel"
            : "Tampilkan di filter profil"}
        </span>
        <span class="hint">
          {field.scope === "channel"
            ? "Jika aktif, atribut ini muncul di popover filter baris channel pada detail profil dan di popover filter daftar profil."
            : "Jika aktif, atribut ini muncul sebagai pilihan filter di halaman daftar profil."}
        </span>
      </span>
    </label>
    {#if field.scope === "profile"}
      <label class="attribute-switch">
        <input
          type="checkbox"
          checked={field.showInCard}
          onchange={toggleShowInCard}
        />
        <span class="attribute-switch-track" aria-hidden="true">
          <span class="attribute-switch-thumb"></span>
        </span>
        <span class="attribute-switch-text">
          <span class="attribute-switch-title">Tampilkan di kartu profil</span>
          <span class="hint">
            Jika aktif, nilai atribut ini tampil di kartu profil pada halaman daftar profil.
          </span>
        </span>
      </label>
    {/if}
  </div>

  {#if field.scope === "channel"}
    <div class="scope-note">
      Atribut Channel menjadi kolom tabel channel di detail profil. Nilainya diisi per channel
      dan tidak tampil sebagai input Atribut Profil.
    </div>
  {/if}

  {#if hasOptions(field.fieldType)}
    <div class="attribute-field-group">
      <div class="attribute-options-head">
        <span class="section-title">Opsi atribut</span>
        <span class="count-badge">{field.options.length} opsi</span>
      </div>
      {#if field.scope === "channel"}
        <div class="hint">
          Opsi ini menjadi pilihan pada kolom atribut ini di tabel channel detail profil.
        </div>
      {/if}
      {#if field.options.length === 0}
        <div class="hint">Belum ada opsi. Tambahkan melalui form di bawah.</div>
      {:else}
        <div class="attribute-options-list">
          {#each field.options as option (option.id)}
            <div class="attribute-option-row">
              <span class="attribute-option-name">{option.name}</span>
              <span class="count-badge">{optionCount(option)} profil</span>
              <button
                class="icon-btn"
                type="button"
                title="Hapus opsi"
                aria-label={`Hapus opsi ${option.name}`}
                onclick={() => removeOption(option)}
              >
                ×
              </button>
            </div>
          {/each}
        </div>
      {/if}
      <form class="attribute-bulk-form" onsubmit={addOptions}>
        <textarea
          class="input attribute-bulk-input"
          rows="2"
          placeholder="Tambah opsi (pisahkan dengan koma atau baris baru)..."
          bind:value={optionText}
          disabled={adding}
        ></textarea>
        <div class="attribute-bulk-actions">
          <span class="hint">Contoh: Budi, Siti, Andi</span>
          <button class="btn primary small" type="submit" disabled={adding || !optionText.trim()}>
            {adding ? "Menambah..." : "+ Tambah Opsi"}
          </button>
        </div>
      </form>
    </div>
  {:else if field.fieldType === "tags"}
    <div class="hint">
      {field.scope === "channel"
        ? "Atribut Tags diisi tag bebas comma-separated per channel di kolom tabel channel detail profil."
        : "Atribut Tags diisi tag bebas comma-separated per profil di halaman detail profil."}
    </div>
  {:else}
    <div class="hint">
      {field.scope === "channel"
        ? `Nilai atribut tipe ${FIELD_TYPE_LABELS[field.fieldType]} diisi per channel di kolom tabel channel detail profil.`
        : `Nilai atribut tipe ${FIELD_TYPE_LABELS[field.fieldType]} diisi per profil di halaman detail profil.`}
    </div>
  {/if}

  <div class="attribute-drawer-footer">
    {#if field.isBuiltin}
      <span class="hint">Atribut bawaan tidak dapat dihapus.</span>
    {:else}
      <button class="btn danger small" type="button" onclick={removeField}>
        Hapus Atribut
      </button>
    {/if}
  </div>
</aside>
