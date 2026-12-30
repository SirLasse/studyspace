<script lang="ts">
  import { save } from '@tauri-apps/plugin-dialog';
  import { Plus, Trash2, Download } from 'lucide-svelte';
  import { exportNotesMd } from '../lib/api';
  import { store } from '../lib/stores.svelte';

  let draft = $state('');
  let exportHint = $state('');

  function subjectFor(id: string | null) {
    if (!id) return null;
    return store.subjects.find((s) => s.id === id) ?? null;
  }

  async function submitNote() {
    if (!draft.trim()) return;
    await store.addNote(draft, store.selectedSubjectId);
    draft = '';
  }

  async function exportMarkdown() {
    try {
      const target = await save({
        title: 'Export Brain Dump as Markdown',
        defaultPath: 'studyspace-brain-dump.md',
        filters: [{ name: 'Markdown', extensions: ['md'] }],
      });
      if (target) {
        await exportNotesMd(target);
        exportHint = 'Saved as Markdown';
        setTimeout(() => (exportHint = ''), 3000);
      }
    } catch (err) {
      exportHint = `Error: ${String(err)}`;
    }
  }
</script>

<div class="notes-wrap">
  <div class="top-row">
    <span class="count">{store.notes.length} notes (saved across sessions)</span>
    <button
      type="button"
      class="glass-btn small"
      onclick={exportMarkdown}
      title="Export all notes as .md (e.g. for Obsidian)"
    >
      <Download size={13} /> .md
    </button>
  </div>

  {#if exportHint}
    <div class="export-banner">{exportHint}</div>
  {/if}

  <form
    class="add-form"
    onsubmit={(e) => {
      e.preventDefault();
      void submitNote();
    }}
  >
    <input
      class="glass-input"
      placeholder="Quick thought, bullet point, idea..."
      bind:value={draft}
    />
    <button class="glass-btn primary" type="submit" title="Save note">
      <Plus size={16} />
    </button>
  </form>

  <div class="note-list">
    {#if store.notes.length === 0}
      <p class="empty-hint">
        Clear your head: jot down stray thoughts or quick notes here — they persist across sessions until you delete them.
      </p>
    {:else}
      {#each store.notes as note (note.id)}
        {@const sub = subjectFor(note.subject_id)}
        <div class="note-item">
          <div class="note-main">
            <p class="note-text">{note.content}</p>
            <div class="note-meta">
              {#if sub}
                <span class="subject-tag" style="border-color: {sub.color}55; color: {sub.color};">
                  {sub.name}
                </span>
              {/if}
              <span class="note-date">{note.created_at.slice(0, 16).replace('T', ' ')}</span>
            </div>
          </div>
          <button
            type="button"
            class="del-btn"
            onclick={() => store.removeNote(note.id)}
            title="Delete note"
          >
            <Trash2 size={14} />
          </button>
        </div>
      {/each}
    {/if}
  </div>
</div>

<style>
  .notes-wrap {
    display: flex;
    flex-direction: column;
    gap: 9px;
  }

  .top-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }

  .count {
    font-size: 0.72rem;
    color: var(--text-muted);
  }

  .small {
    padding: 4px 8px;
    font-size: 0.72rem;
  }

  .export-banner {
    font-size: 0.74rem;
    color: var(--success);
    background: rgba(140, 192, 132, 0.14);
    padding: 5px 8px;
    border-radius: 7px;
  }

  .add-form {
    display: flex;
    gap: 6px;
  }

  .note-list {
    display: flex;
    flex-direction: column;
    gap: 6px;
    max-height: 290px;
    overflow-y: auto;
  }

  .empty-hint {
    font-size: 0.78rem;
    color: var(--text-muted);
    text-align: center;
    padding: 14px 6px;
    line-height: 1.45;
  }

  .note-item {
    display: flex;
    align-items: flex-start;
    gap: 8px;
    padding: 8px 10px;
    border-radius: 10px;
    background: rgba(255, 255, 255, 0.04);
  }

  .note-main {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .note-text {
    font-size: 0.84rem;
    line-height: 1.4;
    word-break: break-word;
    user-select: text;
  }

  .note-meta {
    display: flex;
    align-items: center;
    gap: 6px;
    flex-wrap: wrap;
  }

  .subject-tag {
    font-size: 0.66rem;
    padding: 1px 6px;
    border-radius: 999px;
    border: 1px solid;
  }

  .note-date {
    font-family: var(--font-mono);
    font-size: 0.66rem;
    color: var(--text-muted);
  }

  .del-btn {
    color: var(--text-muted);
    padding: 4px;
    border-radius: 6px;
    flex-shrink: 0;
  }

  .del-btn:hover {
    color: var(--danger);
    background: rgba(224, 108, 117, 0.14);
  }
</style>
