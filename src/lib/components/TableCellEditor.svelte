<script lang="ts">
  import type { ChannelCell, KvField } from "$lib/types";
  import PasswordEyeIcon from "$lib/components/PasswordEyeIcon.svelte";
  import { showToast } from "$lib/toast.svelte";

  let {
    cell,
    field,
    disabled = false,
    onSave,
  }: {
    cell: ChannelCell;
    field: KvField;
    disabled?: boolean;
    onSave: (value: string) => Promise<void> | void;
  } = $props();

  let tagDraft = $state("");
  let passwordVisible = $state(false);
  let saving = $state(false);
  let pendingValue: string | null = null;

  async function save(value: string) {
    if (disabled) return;
    pendingValue = value;
    if (saving) return;
    saving = true;
    try {
      while (pendingValue !== null) {
        const next = pendingValue;
        pendingValue = null;
        await onSave(next);
      }
    } finally {
      saving = false;
      if (pendingValue !== null) void save(pendingValue);
    }
  }

  function parseList(value: string): string[] {
    if (!value) return [];
    try {
      const parsed = JSON.parse(value);
      if (Array.isArray(parsed)) {
        return parsed.filter((item): item is string => typeof item === "string");
      }
    } catch {
      // nilai tidak valid
    }
    return [];
  }

  function parseTags(value: string): string[] {
    if (!value) return [];
    return value
      .split(",")
      .map((tag) => tag.trim())
      .filter((tag) => tag.length > 0);
  }

  function toggleMulti(optionName: string) {
    const current = parseList(cell.value);
    const next = current.includes(optionName)
      ? current.filter((name) => name !== optionName)
      : [...current, optionName];
    void save(next.length > 0 ? JSON.stringify(next) : "");
  }

  function addTags(raw: string) {
    const incoming = parseTags(raw);
    if (incoming.length === 0) {
      tagDraft = "";
      return;
    }
    const current = parseTags(cell.value);
    const merged = [...current];
    for (const tag of incoming) {
      if (!merged.some((existing) => existing.toLowerCase() === tag.toLowerCase())) {
        merged.push(tag);
      }
    }
    tagDraft = "";
    void save(merged.join(", "));
  }

  function handleTagInput(event: Event) {
    const input = event.currentTarget as HTMLInputElement;
    const value = input.value;
    if (!value.includes(",")) {
      tagDraft = value;
      return;
    }
    const lastComma = value.lastIndexOf(",");
    const ready = value.slice(0, lastComma);
    tagDraft = value.slice(lastComma + 1);
    if (ready.trim()) {
      addTags(ready);
    }
  }

  function handleTagKeydown(event: KeyboardEvent) {
    if (event.key === "Enter") {
      event.preventDefault();
      addTags(tagDraft);
      return;
    }
    if (event.key === "Backspace" && !tagDraft) {
      const current = parseTags(cell.value);
      if (current.length > 0) {
        event.preventDefault();
        const next = current.slice(0, -1);
        void save(next.join(", "));
      }
    }
  }

  function removeTag(tag: string) {
    const next = parseTags(cell.value).filter(
      (existing) => existing.toLowerCase() !== tag.toLowerCase(),
    );
    void save(next.join(", "));
  }

  async function copyValue(event: MouseEvent) {
    const button = event.currentTarget as HTMLButtonElement;
    const input = button.parentElement?.querySelector("input") as HTMLInputElement | null;
    const value = input ? input.value : cell.value;
    if (!value) {
      showToast("error", "Teks kosong.");
      return;
    }
    try {
      await navigator.clipboard.writeText(value);
      showToast("success", "Teks disalin.");
    } catch {
      showToast("error", "Gagal menyalin teks.");
    }
  }
</script>

{#if field.fieldType === "str"}
  <div class="cell-input-row">
    <input
      class="cell-input"
      value={cell.value}
      disabled={disabled}
      onchange={(e) => save((e.currentTarget as HTMLInputElement).value)}
    />
    <button
      type="button"
      class="btn ghost small cell-copy-btn"
      title="Copy teks"
      aria-label={`Copy ${field.name}`}
      onclick={copyValue}
    >
      Copy
    </button>
  </div>
{:else if field.fieldType === "password"}
  <div class="cell-input-row">
    <input
      class="cell-input"
      disabled={disabled}
      type={passwordVisible ? "text" : "password"}
      autocomplete="off"
      value={cell.value}
      onchange={(e) => save((e.currentTarget as HTMLInputElement).value)}
    />
    <button
      type="button"
      class="btn ghost small cell-copy-btn icon-btn"
      title={passwordVisible ? "Sembunyikan password" : "Tampilkan password"}
      aria-label={passwordVisible ? `Sembunyikan ${field.name}` : `Tampilkan ${field.name}`}
      onclick={() => (passwordVisible = !passwordVisible)}
    >
      <PasswordEyeIcon visible={passwordVisible} />
    </button>
    <button
      type="button"
      class="btn ghost small cell-copy-btn"
      title="Copy password"
      aria-label={`Copy ${field.name}`}
      onclick={copyValue}
    >
      Copy
    </button>
  </div>
{:else if field.fieldType === "angka"}
  <input
    class="cell-input"
    disabled={disabled}
    type="number"
    step="any"
    value={cell.value}
    onchange={(e) => save((e.currentTarget as HTMLInputElement).value)}
  />
{:else if field.fieldType === "date"}
  <input
    class="cell-input"
    disabled={disabled}
    type="date"
    value={cell.value}
    onchange={(e) => save((e.currentTarget as HTMLInputElement).value)}
  />
{:else if field.fieldType === "datetime"}
  <input
    class="cell-input"
    disabled={disabled}
    type="datetime-local"
    value={cell.value}
    onchange={(e) => save((e.currentTarget as HTMLInputElement).value)}
  />
{:else if field.fieldType === "option"}
  {#if field.options.length === 0}
    <span class="cell-hint">Opsi belum tersedia</span>
  {:else}
    <select
      class="cell-select"
      disabled={disabled}
      value={cell.value}
      onchange={(e) => save((e.currentTarget as HTMLSelectElement).value)}
    >
      <option value="">— Pilih —</option>
      {#each field.options as option (option.id)}
        <option value={option.name}>{option.name}</option>
      {/each}
    </select>
  {/if}
{:else if field.fieldType === "multioption" || field.fieldType === "label"}
  {#if field.options.length === 0}
    <span class="cell-hint">Opsi belum tersedia</span>
  {:else}
    <div class="cell-chips">
      {#each field.options as option (option.id)}
        <button
          type="button"
          class="assign-chip"
          disabled={disabled}
          class:active={parseList(cell.value).includes(option.name)}
          onclick={() => toggleMulti(option.name)}
        >
          {option.name}
        </button>
      {/each}
    </div>
  {/if}
{:else if field.fieldType === "tags"}
  <div class="tags-input cell-tags">
    {#each parseTags(cell.value) as tag (tag)}
      <span class="chip label-chip tags-chip">
        {tag}
        <button
          class="chip-remove"
          type="button"
          title="Hapus tag"
          aria-label={`Hapus tag ${tag}`}
          onclick={() => removeTag(tag)}
        >
          ×
        </button>
      </span>
    {/each}
    <input
      class="tags-input-field"
      disabled={disabled}
      placeholder={parseTags(cell.value).length === 0 ? "Tambah tag..." : ""}
      value={tagDraft}
      oninput={handleTagInput}
      onkeydown={handleTagKeydown}
    />
  </div>
{/if}
