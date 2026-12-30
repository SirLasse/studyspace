<script lang="ts">
  import { open } from '@tauri-apps/plugin-dialog';
  import { ImagePlus, Trash2, Film, Sparkles } from 'lucide-svelte';
  import { BUILTIN_SCENES } from '../lib/types';
  import { store } from '../lib/stores.svelte';

  async function importBackground() {
    try {
      const selected = await open({
        multiple: false,
        title: 'Choose Background Image or Video Loop',
        filters: [
          {
            name: 'Media',
            extensions: ['png', 'jpg', 'jpeg', 'webp', 'gif', 'mp4', 'webm'],
          },
        ],
      });
      if (typeof selected === 'string') {
        const base = selected.split('/').pop() ?? 'Background';
        const ext = base.split('.').pop()?.toLowerCase() ?? '';
        const isVideo = ext === 'mp4' || ext === 'webm';
        store.addCustomBackground({
          id: crypto.randomUUID(),
          name: base.replace(/\.[^.]+$/, ''),
          path: selected,
          kind: isVideo ? 'video' : 'image',
        });
      }
    } catch (err) {
      console.error('Background import failed:', err);
    }
  }
</script>

<div class="scenes-wrap">
  <div class="section-title">Built-in Scenes</div>
  <div class="scene-grid">
    {#each BUILTIN_SCENES as sc}
      <button
        class="scene-card"
        class:active={store.config.active_scene === sc.id}
        onclick={() => store.updateConfigPatch({ active_scene: sc.id })}
      >
        <Sparkles size={14} />
        <div>
          <div class="sc-name">{sc.name}</div>
          <div class="sc-sub">{sc.subtitle}</div>
        </div>
      </button>
    {/each}
  </div>

  <div class="section-header">
    <span class="section-title">Local Images / Video Loops</span>
    <button class="glass-btn small" onclick={importBackground}>
      <ImagePlus size={14} /> Import
    </button>
  </div>

  {#if store.config.custom_backgrounds.length > 0}
    <div class="custom-list">
      {#each store.config.custom_backgrounds as bg (bg.id)}
        <div
          class="custom-row"
          class:active={store.config.active_scene === `custom:${bg.id}`}
        >
          <button
            class="custom-select"
            onclick={() => store.updateConfigPatch({ active_scene: `custom:${bg.id}` })}
          >
            <Film size={13} />
            <span>{bg.name}</span>
          </button>
          <button class="del-btn" onclick={() => store.removeCustomBackground(bg.id)}>
            <Trash2 size={13} />
          </button>
        </div>
      {/each}
    </div>
  {:else}
    <p class="empty-hint">Import local wallpapers, GIFs, or MP4/WebM loops directly from disk.</p>
  {/if}

  <div class="sliders">
    <label class="slider-row">
      <span>Dimming</span>
      <input
        type="range"
        min="0"
        max="0.75"
        step="0.02"
        value={store.config.background_dim}
        oninput={(e) => store.updateConfigPatch({ background_dim: parseFloat(e.currentTarget.value) })}
      />
    </label>
    <label class="slider-row">
      <span>Background Blur</span>
      <input
        type="range"
        min="0"
        max="12"
        step="0.5"
        value={store.config.background_blur}
        oninput={(e) => store.updateConfigPatch({ background_blur: parseFloat(e.currentTarget.value) })}
      />
    </label>
    <label class="slider-row">
      <span>Video Speed ({(store.config.background_video_speed ?? 1).toFixed(2)}×)</span>
      <input
        type="range"
        min="0.25"
        max="1.5"
        step="0.05"
        value={store.config.background_video_speed ?? 1}
        oninput={(e) =>
          store.updateConfigPatch({ background_video_speed: parseFloat(e.currentTarget.value) })}
      />
    </label>
  </div>
</div>

<style>
  .scenes-wrap {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .section-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-top: 4px;
  }

  .section-title {
    font-size: 0.72rem;
    text-transform: uppercase;
    letter-spacing: 0.05em;
    color: var(--text-muted);
    font-weight: 600;
  }

  .small {
    padding: 4px 8px;
    font-size: 0.74rem;
  }

  .scene-grid {
    display: grid;
    grid-template-columns: 1fr;
    gap: 6px;
  }

  .scene-card {
    display: flex;
    align-items: center;
    gap: 10px;
    text-align: left;
    padding: 8px 10px;
    border-radius: 10px;
    background: rgba(255, 255, 255, 0.04);
    border: 1px solid transparent;
    transition: all 0.15s;
  }

  .scene-card:hover {
    background: rgba(255, 255, 255, 0.08);
  }

  .scene-card.active {
    border-color: var(--accent);
    background: var(--accent-soft);
  }

  .sc-name {
    font-size: 0.83rem;
    font-weight: 600;
  }

  .sc-sub {
    font-size: 0.72rem;
    color: var(--text-secondary);
  }

  .custom-list {
    display: flex;
    flex-direction: column;
    gap: 5px;
    max-height: 120px;
    overflow-y: auto;
  }

  .custom-row {
    display: flex;
    align-items: center;
    padding: 5px 8px;
    border-radius: 8px;
    background: rgba(255, 255, 255, 0.04);
    border: 1px solid transparent;
  }

  .custom-row.active {
    border-color: var(--accent);
    background: var(--accent-soft);
  }

  .custom-select {
    flex: 1;
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 0.8rem;
    text-align: left;
    min-width: 0;
  }

  .custom-select span {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .del-btn {
    color: var(--text-muted);
    padding: 3px;
  }

  .del-btn:hover {
    color: var(--danger);
  }

  .empty-hint {
    font-size: 0.76rem;
    color: var(--text-muted);
  }

  .sliders {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding-top: 8px;
    border-top: 1px solid rgba(248, 212, 168, 0.1);
  }

  .slider-row {
    display: flex;
    align-items: center;
    gap: 10px;
    font-size: 0.78rem;
    color: var(--text-secondary);
  }

  .slider-row span {
    width: 108px;
  }

  .slider-row input {
    flex: 1;
  }
</style>
