<script lang="ts">
  import { Play, Pause, Maximize2, RotateCcw } from 'lucide-svelte';
  import { store, formatTime } from '../lib/stores.svelte';

  let displaySeconds = $derived(
    store.mode === 'stopwatch' ? store.elapsedSeconds : store.remainingSeconds,
  );

  let activeGoal = $derived(store.goals.find((g) => g.id === store.activeGoalId) ?? null);
</script>

<div class="mini-root glass-panel">
  <div class="mini-top">
    <span class="mini-badge">
      {store.mode === 'pomodoro'
        ? store.phase === 'focus'
          ? 'Focus'
          : 'Break'
        : store.mode === 'countdown'
          ? 'Countdown'
          : 'Stopwatch'}
    </span>
    <button
      class="glass-btn expand-btn"
      onclick={() => store.toggleMiniMode()}
      title="Restore full view (M)"
    >
      <Maximize2 size={14} />
    </button>
  </div>

  <div class="mini-time">{formatTime(displaySeconds)}</div>

  {#if activeGoal}
    <div class="mini-goal">{activeGoal.title}</div>
  {/if}

  <div class="mini-controls">
    <button class="glass-btn primary play-btn" onclick={() => store.toggleTimer()}>
      {#if store.running}
        <Pause size={16} /> Pause
      {:else}
        <Play size={16} /> Start
      {/if}
    </button>
    <button class="glass-btn" onclick={() => store.resetTimer(true)} title="Reset">
      <RotateCcw size={15} />
    </button>
  </div>
</div>

<style>
  .mini-root {
    position: fixed;
    inset: 10px;
    z-index: 20;
    display: flex;
    flex-direction: column;
    justify-content: space-between;
    padding: 14px 16px;
  }

  .mini-top {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }

  .mini-badge {
    font-size: 0.72rem;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--accent);
    font-weight: 600;
  }

  .expand-btn {
    padding: 5px 7px;
  }

  .mini-time {
    font-family: var(--font-mono);
    font-size: 2.5rem;
    font-weight: 600;
    text-align: center;
    letter-spacing: -0.02em;
  }

  .mini-goal {
    font-size: 0.76rem;
    color: var(--text-secondary);
    text-align: center;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .mini-controls {
    display: flex;
    gap: 8px;
  }

  .play-btn {
    flex: 1;
  }
</style>
