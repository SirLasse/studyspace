<script lang="ts">
  import { onMount } from 'svelte';
  import { listen } from '@tauri-apps/api/event';
  import {
    Timer,
    CheckSquare,
    Headphones,
    Disc3,
    Image,
    BarChart3,
    Settings,
    Minimize2,
    Maximize,
    Flame,
    Quote,
    Wind,
    StickyNote,
  } from 'lucide-svelte';
  import BackgroundCanvas from './components/BackgroundCanvas.svelte';
  import FloatingWidget from './components/FloatingWidget.svelte';
  import TimerWidget from './components/TimerWidget.svelte';
  import GoalsWidget from './components/GoalsWidget.svelte';
  import AudioMixerWidget from './components/AudioMixerWidget.svelte';
  import SpotifyWidget from './components/SpotifyWidget.svelte';
  import ScenePickerWidget from './components/ScenePickerWidget.svelte';
  import QuotesWidget from './components/QuotesWidget.svelte';
  import BreathingWidget from './components/BreathingWidget.svelte';
  import ScratchpadWidget from './components/ScratchpadWidget.svelte';
  import StatsModal from './components/StatsModal.svelte';
  import SettingsModal from './components/SettingsModal.svelte';
  import MiniTimerView from './components/MiniTimerView.svelte';
  import { store, formatDurationHuman, eventToShortcut } from './lib/stores.svelte';

  onMount(() => {
    void store.init();

    let unlistenTimer: (() => void) | null = null;
    let unlistenMini: (() => void) | null = null;

    void listen('tray-toggle-timer', () => {
      store.toggleTimer();
    }).then((fn) => (unlistenTimer = fn));

    void listen('tray-toggle-mini', () => {
      void store.toggleMiniMode();
    }).then((fn) => (unlistenMini = fn));

    function onKeyDown(e: KeyboardEvent) {
      if (store.showSettingsModal) return;
      const tag = (e.target as HTMLElement | null)?.tagName;
      if (tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT') return;

      const pressed = eventToShortcut(e);
      if (!pressed) return;
      const sc = store.config.shortcuts;

      if (pressed === sc.toggle_timer) {
        e.preventDefault();
        store.toggleTimer();
      } else if (pressed === sc.reset_timer) {
        e.preventDefault();
        void store.resetTimer(true);
      } else if (pressed === sc.toggle_mini) {
        e.preventDefault();
        void store.toggleMiniMode();
      } else if (pressed === sc.toggle_fullscreen) {
        e.preventDefault();
        void store.toggleFullscreen();
      } else if (pressed === sc.toggle_stats) {
        e.preventDefault();
        if (!store.showStatsModal) void store.refreshStats();
        store.showStatsModal = !store.showStatsModal;
      } else if (pressed === sc.toggle_settings) {
        e.preventDefault();
        store.showSettingsModal = true;
      }
    }

    function onBeforeUnload() {
      void store.flushPartialSession();
    }

    window.addEventListener('keydown', onKeyDown);
    window.addEventListener('beforeunload', onBeforeUnload);
    return () => {
      window.removeEventListener('keydown', onKeyDown);
      window.removeEventListener('beforeunload', onBeforeUnload);
      unlistenTimer?.();
      unlistenMini?.();
    };
  });
</script>

<BackgroundCanvas />

{#if store.miniMode}
  <MiniTimerView />
{:else}
  <!-- Top compact status pill -->
  <div class="top-bar">
    <div class="brand-pill glass-panel">
      <span class="brand-dot"></span>
      <span class="brand-name">StudySpace</span>
      {#if store.stats}
        <span class="divider">·</span>
        <span class="stat-chip">Today {formatDurationHuman(store.stats.today_seconds)}</span>
        <span class="divider">·</span>
        <span class="stat-chip streak">
          <Flame size={13} /> {store.stats.current_streak_days}d
        </span>
      {/if}
    </div>
  </div>

  <!-- Floating Overlay Widgets -->
  {#if store.config.widget_visibility.timer}
    <FloatingWidget
      id="timer"
      title="Timer"
      defaultX={42}
      defaultY={74}
      width={330}
      minWidth={320}
      onClose={() => store.toggleWidget('timer')}
    >
      <TimerWidget />
    </FloatingWidget>
  {/if}

  {#if store.config.widget_visibility.goals}
    <FloatingWidget
      id="goals"
      title="Goals"
      defaultX={900}
      defaultY={74}
      width={330}
      minWidth={300}
      onClose={() => store.toggleWidget('goals')}
    >
      <GoalsWidget />
    </FloatingWidget>
  {/if}

  {#if store.config.widget_visibility.spotify}
    <FloatingWidget
      id="spotify"
      title="Spotify / MPRIS"
      defaultX={42}
      defaultY={572}
      width={330}
      minWidth={300}
      onClose={() => store.toggleWidget('spotify')}
    >
      <SpotifyWidget />
    </FloatingWidget>
  {/if}

  {#if store.config.widget_visibility.audio}
    <FloatingWidget
      id="audio"
      title="Ambient Mixer"
      defaultX={420}
      defaultY={74}
      width={350}
      minWidth={330}
      onClose={() => store.toggleWidget('audio')}
    >
      <AudioMixerWidget />
    </FloatingWidget>
  {/if}

  {#if store.config.widget_visibility.scenes}
    <FloatingWidget
      id="scenes"
      title="Scenes & Background"
      defaultX={420}
      defaultY={420}
      width={350}
      minWidth={320}
      onClose={() => store.toggleWidget('scenes')}
    >
      <ScenePickerWidget />
    </FloatingWidget>
  {/if}

  {#if store.config.widget_visibility.quotes}
    <FloatingWidget
      id="quotes"
      title="Wisdom & Focus"
      defaultX={420}
      defaultY={74}
      width={380}
      minWidth={310}
      minHeight={180}
      onClose={() => store.toggleWidget('quotes')}
    >
      <QuotesWidget />
    </FloatingWidget>
  {/if}

  {#if store.config.widget_visibility.breathing}
    <FloatingWidget
      id="breathing"
      title="Breath Guide"
      defaultX={420}
      defaultY={120}
      width={380}
      minWidth={350}
      minHeight={380}
      onClose={() => store.toggleWidget('breathing')}
    >
      <BreathingWidget />
    </FloatingWidget>
  {/if}

  {#if store.config.widget_visibility.notes}
    <FloatingWidget
      id="notes"
      title="Brain Dump"
      defaultX={900}
      defaultY={420}
      width={340}
      minWidth={300}
      minHeight={220}
      onClose={() => store.toggleWidget('notes')}
    >
      <ScratchpadWidget />
    </FloatingWidget>
  {/if}

  <!-- Bottom Floating Glass Dock -->
  <nav class="dock glass-panel" aria-label="StudySpace Tools">
    <button
      class="dock-btn"
      class:active={store.config.widget_visibility.timer}
      onclick={() => store.toggleWidget('timer')}
      title="Timer"
    >
      <Timer size={18} />
      <span>Timer</span>
    </button>

    <button
      class="dock-btn"
      class:active={store.config.widget_visibility.goals}
      onclick={() => store.toggleWidget('goals')}
      title="Goals"
    >
      <CheckSquare size={18} />
      <span>Goals</span>
    </button>

    <button
      class="dock-btn"
      class:active={store.config.widget_visibility.audio}
      onclick={() => store.toggleWidget('audio')}
      title="Ambient Audio Mixer"
    >
      <Headphones size={18} />
      <span>Audio</span>
    </button>

    <button
      class="dock-btn"
      class:active={store.config.widget_visibility.spotify}
      onclick={() => store.toggleWidget('spotify')}
      title="Spotify / MPRIS"
    >
      <Disc3 size={18} />
      <span>Spotify</span>
    </button>

    <button
      class="dock-btn"
      class:active={store.config.widget_visibility.scenes}
      onclick={() => store.toggleWidget('scenes')}
      title="Scenes & Backgrounds"
    >
      <Image size={18} />
      <span>Scenes</span>
    </button>

    <button
      class="dock-btn"
      class:active={store.config.widget_visibility.quotes}
      onclick={() => store.toggleWidget('quotes')}
      title="Wisdom & Quotes"
    >
      <Quote size={18} />
      <span>Quotes</span>
    </button>

    <button
      class="dock-btn"
      class:active={store.config.widget_visibility.breathing}
      onclick={() => store.toggleWidget('breathing')}
      title="Breath Guide (Pranayama & Breathwork)"
    >
      <Wind size={18} />
      <span>Breath</span>
    </button>

    <button
      class="dock-btn"
      class:active={store.config.widget_visibility.notes}
      onclick={() => store.toggleWidget('notes')}
      title="Brain Dump & Notes"
    >
      <StickyNote size={18} />
      <span>Notes</span>
    </button>

    <div class="dock-sep"></div>

    <button
      class="dock-btn"
      onclick={() => {
        void store.refreshStats();
        store.showStatsModal = true;
      }}
      title="Statistics"
    >
      <BarChart3 size={18} />
      <span>Stats</span>
    </button>

    <button
      class="dock-btn"
      onclick={() => (store.showSettingsModal = true)}
      title="Settings"
    >
      <Settings size={18} />
      <span>Setup</span>
    </button>

    <button
      class="dock-btn"
      onclick={() => store.toggleMiniMode()}
      title="Mini Timer Mode (M)"
    >
      <Minimize2 size={18} />
      <span>Mini</span>
    </button>

    <button
      class="dock-btn"
      onclick={() => store.toggleFullscreen()}
      title="Fullscreen (F11)"
    >
      <Maximize size={18} />
    </button>
  </nav>

  {#if store.showStatsModal}
    <StatsModal />
  {/if}

  {#if store.showSettingsModal}
    <SettingsModal />
  {/if}
{/if}

<style>
  .top-bar {
    position: fixed;
    top: 16px;
    left: 50%;
    transform: translateX(-50%);
    z-index: 15;
  }

  .brand-pill {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 7px 16px;
    border-radius: 999px;
    font-size: 0.8rem;
  }

  .brand-dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: var(--accent);
    box-shadow: 0 0 10px var(--accent);
  }

  .brand-name {
    font-weight: 600;
    letter-spacing: 0.02em;
  }

  .divider {
    color: var(--text-muted);
  }

  .stat-chip {
    color: var(--text-secondary);
    display: inline-flex;
    align-items: center;
    gap: 4px;
  }

  .stat-chip.streak {
    color: var(--accent-strong);
    font-weight: 600;
  }

  .dock {
    position: fixed;
    bottom: 18px;
    left: 50%;
    transform: translateX(-50%);
    z-index: 20;
    display: flex;
    align-items: center;
    gap: 4px;
    padding: 6px 10px;
    border-radius: 18px;
  }

  .dock-btn {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 2px;
    padding: 6px 10px;
    border-radius: 11px;
    color: var(--text-secondary);
    font-size: 0.68rem;
    transition: background 0.15s, color 0.15s;
  }

  .dock-btn:hover {
    background: rgba(255, 245, 235, 0.1);
    color: var(--text-primary);
  }

  .dock-btn.active {
    background: var(--accent-soft);
    color: var(--accent-strong);
  }

  .dock-sep {
    width: 1px;
    height: 26px;
    background: rgba(248, 212, 168, 0.16);
    margin: 0 4px;
  }
</style>
