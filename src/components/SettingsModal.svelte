<script lang="ts">
  import { onMount } from 'svelte';
  import { X, RotateCcw } from 'lucide-svelte';
  import { getAppPaths } from '../lib/api';
  import { store, eventToShortcut, formatShortcutLabel } from '../lib/stores.svelte';
  import type { AppPaths, ShortcutsConfig } from '../lib/types';

  let paths = $state<AppPaths | null>(null);
  let recordingAction = $state<keyof ShortcutsConfig | null>(null);

  const shortcutItems: { key: keyof ShortcutsConfig; label: string }[] = [
    { key: 'toggle_timer', label: 'Start / Pause Timer' },
    { key: 'reset_timer', label: 'Reset Timer' },
    { key: 'toggle_mini', label: 'Toggle Mini Timer' },
    { key: 'toggle_fullscreen', label: 'Toggle Fullscreen' },
    { key: 'toggle_stats', label: 'Open / Close Stats' },
    { key: 'toggle_settings', label: 'Open Settings' },
  ];

  function handleWindowKeyDown(e: KeyboardEvent) {
    if (recordingAction) {
      e.preventDefault();
      e.stopPropagation();
      if (e.key === 'Escape') {
        recordingAction = null;
        return;
      }
      const binding = eventToShortcut(e);
      if (binding) {
        store.updateShortcut(recordingAction, binding);
        recordingAction = null;
      }
      return;
    }
    if (e.key === 'Escape') {
      store.showSettingsModal = false;
    }
  }

  onMount(async () => {
    try {
      paths = await getAppPaths();
    } catch {
      paths = null;
    }
  });
</script>

<svelte:window onkeydown={handleWindowKeyDown} />

<div class="modal-backdrop" role="presentation" onclick={() => (store.showSettingsModal = false)}>
  <div
    class="modal glass-panel"
    role="dialog"
    aria-modal="true"
    tabindex="-1"
    onclick={(e) => e.stopPropagation()}
    onkeydown={(e) => e.stopPropagation()}
  >
    <header class="modal-header">
      <h2>Settings</h2>
      <button class="close-btn" onclick={() => (store.showSettingsModal = false)}>
        <X size={18} />
      </button>
    </header>

    <div class="settings-grid">
      <label class="field">
        <span>Pomodoro Focus (min)</span>
        <input
          type="number"
          min="1"
          max="180"
          class="glass-input"
          value={store.config.pomodoro_minutes}
          onchange={(e) =>
            store.updateConfigPatch({ pomodoro_minutes: Math.max(1, parseInt(e.currentTarget.value) || 25) })}
        />
      </label>

      <label class="field">
        <span>Short Break (min)</span>
        <input
          type="number"
          min="1"
          max="60"
          class="glass-input"
          value={store.config.short_break_minutes}
          onchange={(e) =>
            store.updateConfigPatch({ short_break_minutes: Math.max(1, parseInt(e.currentTarget.value) || 5) })}
        />
      </label>

      <label class="field">
        <span>Long Break (min)</span>
        <input
          type="number"
          min="1"
          max="90"
          class="glass-input"
          value={store.config.long_break_minutes}
          onchange={(e) =>
            store.updateConfigPatch({ long_break_minutes: Math.max(1, parseInt(e.currentTarget.value) || 15) })}
        />
      </label>

      <label class="field">
        <span>Cycles before Long Break</span>
        <input
          type="number"
          min="1"
          max="12"
          class="glass-input"
          value={store.config.long_break_interval}
          onchange={(e) =>
            store.updateConfigPatch({ long_break_interval: Math.max(1, parseInt(e.currentTarget.value) || 4) })}
        />
      </label>

      <label class="field">
        <span>Daily Goal (min)</span>
        <input
          type="number"
          min="10"
          max="960"
          class="glass-input"
          value={store.config.daily_goal_minutes}
          onchange={(e) =>
            store.updateConfigPatch({ daily_goal_minutes: Math.max(10, parseInt(e.currentTarget.value) || 120) })}
        />
      </label>
    </div>

    <div class="toggles">
      <label class="toggle-row">
        <input
          type="checkbox"
          checked={store.config.lite_mode}
          onchange={(e) => store.updateConfigPatch({ lite_mode: e.currentTarget.checked })}
        />
        <span>Performance / Lite Mode (disable glass blur for smoothest Linux FPS)</span>
      </label>

      <label class="toggle-row">
        <input
          type="checkbox"
          checked={store.config.auto_start_breaks}
          onchange={(e) => store.updateConfigPatch({ auto_start_breaks: e.currentTarget.checked })}
        />
        <span>Auto-start breaks</span>
      </label>

      <label class="toggle-row">
        <input
          type="checkbox"
          checked={store.config.auto_start_focus}
          onchange={(e) => store.updateConfigPatch({ auto_start_focus: e.currentTarget.checked })}
        />
        <span>Auto-start next focus block</span>
      </label>

      <label class="toggle-row">
        <input
          type="checkbox"
          checked={store.config.notifications_enabled}
          onchange={(e) => store.updateConfigPatch({ notifications_enabled: e.currentTarget.checked })}
        />
        <span>Linux desktop notifications</span>
      </label>

      <label class="toggle-row">
        <input
          type="checkbox"
          checked={store.config.chime_enabled}
          onchange={(e) => store.updateConfigPatch({ chime_enabled: e.currentTarget.checked })}
        />
        <span>Completion chime sound</span>
      </label>
    </div>

    {#if paths}
      <div class="paths-box">
        <div class="paths-title">XDG Storage Paths (100% local & offline)</div>
        <code>Config: {paths.config_path}</code>
        <code>SQLite DB: {paths.db_path}</code>
      </div>
    {/if}

    <div class="shortcuts-box">
      <div class="shortcuts-head">
        <span class="paths-title">Keyboard Shortcuts (click to rebind)</span>
        <button
          type="button"
          class="glass-btn tiny"
          onclick={() => {
            recordingAction = null;
            store.resetShortcuts();
          }}
          title="Restore default shortcuts"
        >
          <RotateCcw size={12} /> Reset
        </button>
      </div>
      <div class="shortcut-list">
        {#each shortcutItems as item}
          <div class="shortcut-row">
            <span>{item.label}</span>
            <button
              type="button"
              class="shortcut-btn"
              class:recording={recordingAction === item.key}
              onclick={() => (recordingAction = recordingAction === item.key ? null : item.key)}
            >
              {recordingAction === item.key
                ? 'Press a key...'
                : formatShortcutLabel(store.config.shortcuts?.[item.key] ?? '')}
            </button>
          </div>
        {/each}
      </div>
    </div>
  </div>
</div>

<style>
  .modal-backdrop {
    position: fixed;
    inset: 0;
    z-index: 40;
    background: rgba(8, 6, 5, 0.72);
    backdrop-filter: blur(8px);
    display: grid;
    place-items: center;
    padding: 20px;
  }

  .modal {
    width: min(520px, 100%);
    max-height: 88vh;
    overflow-y: auto;
    padding: 20px 24px;
    display: flex;
    flex-direction: column;
    gap: 16px;
    background: var(--glass-bg-strong);
  }

  .modal-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }

  .modal-header h2 {
    font-size: 1.1rem;
  }

  .close-btn {
    padding: 6px;
    border-radius: 8px;
    color: var(--text-secondary);
  }

  .close-btn:hover {
    background: rgba(255, 255, 255, 0.1);
  }

  .settings-grid {
    display: grid;
    grid-template-columns: repeat(2, 1fr);
    gap: 10px;
  }

  .field {
    display: flex;
    flex-direction: column;
    gap: 4px;
    font-size: 0.78rem;
    color: var(--text-secondary);
  }

  .toggles {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .toggle-row {
    display: flex;
    align-items: center;
    gap: 9px;
    font-size: 0.84rem;
    cursor: pointer;
  }

  .toggle-row input {
    accent-color: var(--accent);
    width: 15px;
    height: 15px;
  }

  .paths-box,
  .shortcuts-box {
    padding: 10px 12px;
    border-radius: 10px;
    background: rgba(0, 0, 0, 0.28);
    display: flex;
    flex-direction: column;
    gap: 4px;
    font-size: 0.75rem;
    color: var(--text-secondary);
  }

  .paths-title {
    font-weight: 600;
    color: var(--accent);
    margin-bottom: 2px;
  }

  code {
    font-family: var(--font-mono);
    font-size: 0.72rem;
    color: var(--text-primary);
    word-break: break-all;
  }

  .shortcuts-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-bottom: 4px;
  }

  .tiny {
    padding: 3px 8px;
    font-size: 0.7rem;
  }

  .shortcut-list {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .shortcut-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    font-size: 0.78rem;
  }

  .shortcut-btn {
    font-family: var(--font-mono);
    font-size: 0.74rem;
    padding: 4px 10px;
    border-radius: 7px;
    background: rgba(255, 245, 235, 0.08);
    border: 1px solid rgba(248, 212, 168, 0.16);
    color: var(--accent-strong);
    min-width: 96px;
    text-align: center;
    transition: border-color 0.15s, background 0.15s;
  }

  .shortcut-btn:hover {
    border-color: var(--accent);
  }

  .shortcut-btn.recording {
    border-color: var(--accent);
    background: var(--accent-soft);
    color: var(--text-primary);
  }
</style>
