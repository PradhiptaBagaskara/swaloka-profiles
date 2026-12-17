<script lang="ts">
  import type { ChannelCell, KvField } from "$lib/types";

  let {
    cell,
    field,
    onSave,
  }: {
    cell: ChannelCell;
    field: KvField;
    onSave: (value: string) => Promise<void> | void;
  } = $props();

  let tagDraft = $state("");
  let saving = $state(false);

  async function save(value: string) {
    if (saving) return;
    saving = true;
    try {
      await onSave(value);
    } finally {
      saving = false;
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
</script>

{#if field.fieldType === "str"}
  <input
    class="cell-input"
    value={cell.value}
    onchange={(e) => save((e.currentTarget as HTMLInputElement).value)}
  />
{:else if field.fieldType === "angka"}
  <input
    class="cell-input"
    type="number"
    step="any"
    value={cell.value}
    onchange={(e) => save((e.currentTarget as HTMLInputElement).value)}
  />
{:else if field.fieldType === "date"}
  <input
    class="cell-input"
    type="date"
    value={cell.value}
    onchange={(e) => save((e.currentTarget as HTMLInputElement).value)}
  />
{:else if field.fieldType === "datetime"}
  <input
    class="cell-input"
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
      placeholder={parseTags(cell.value).length === 0 ? "Tambah tag..." : ""}
      value={tagDraft}
      oninput={handleTagInput}
      onkeydown={handleTagKeydown}
    />
  </div>
{/if}
