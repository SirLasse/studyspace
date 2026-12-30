<script lang="ts">
  import { Play, Pause, RotateCcw, Check, Plus, ChevronDown, Trash2 } from 'lucide-svelte';
  import { store, formatTime } from '../lib/stores.svelte';

  let showNewSubject = $state(false);
  let showSubjectMenu = $state(false);
  let newSubjectName = $state('');
  let newSubjectColor = $state('#f0a868');

  let selectedSubject = $derived(
    store.subjects.find((s) => s.id === store.selectedSubjectId) ?? null,
  );

  let displaySeconds = $derived(
    store.mode === 'stopwatch' ? store.elapsedSeconds : store.remainingSeconds,
  );

  let progress = $derived.by(() => {
    if (store.mode === 'stopwatch') {
      return (store.elapsedSeconds % 3600) / 3600;
    }
    if (store.totalDurationSeconds <= 0) return 0;
    return 1 - store.remainingSeconds / store.totalDurationSeconds;
  });

  let activeGoal = $derived(store.goals.find((g) => g.id === store.activeGoalId) ?? null);

  let ringColor = $derived(
    store.mode === 'pomodoro' && store.phase !== 'focus' ? 'var(--break-accent)' : 'var(--accent)',
  );

  const circumference = 2 * Math.PI * 86;

  async function submitSubject() {
    if (!newSubjectName.trim()) return;
    await store.addSubject(newSubjectName, newSubjectColor);
    newSubjectName = '';
    showNewSubject = false;
  }
</script>

<div class="timer-wrap">
  <!-- Mode Tabs -->
  <div class="mode-tabs">
    <button class:active={store.mode === 'pomodoro'} onclick={() => store.setMode('pomodoro')}>
      Pomodoro
    </button>
    <button class:active={store.mode === 'countdown'} onclick={() => store.setMode('countdown')}>
      Countdown
    </button>
    <button class:active={store.mode === 'stopwatch'} onclick={() => store.setMode('stopwatch')}>
      Stopwatch
    </button>
  </div>

  <!-- Sub-phase selector for Pomodoro -->
  {#if store.mode === 'pomodoro'}
    <div class="phase-pills">
      <button class:active={store.phase === 'focus'} onclick={() => store.setPhase('focus')}>
        Focus ({store.config.pomodoro_minutes}m)
      </button>
      <button
        class:active={store.phase === 'short_break'}
        onclick={() => store.setPhase('short_break')}
      >
        Short ({store.config.short_break_minutes}m)
      </button>
      <button
        class:active={store.phase === 'long_break'}
        onclick={() => store.setPhase('long_break')}
      >
        Long ({store.config.long_break_minutes}m)
      </button>
    </div>
  {:else if store.mode === 'countdown'}
    <div class="phase-pills">
      {#each [15, 30, 45, 60, 90] as m}
        <button
          class:active={store.config.countdown_minutes === m}
          onclick={() => store.setCustomCountdownMinutes(m)}
        >
          {m}m
        </button>
      {/each}
    </div>
  {/if}

  <!-- Progress Ring & Time -->
  <div class="clock-ring">
    <svg viewBox="0 0 200 200">
      <circle cx="100" cy="100" r="86" class="ring-track" />
      <circle
        cx="100"
        cy="100"
        r="86"
        class="ring-fill"
        style="stroke: {ringColor}; stroke-dasharray: {circumference}; stroke-dashoffset: {circumference * (1 - progress)};"
      />
    </svg>
    <div class="clock-inner">
      <div class="time-text">{formatTime(displaySeconds)}</div>
      <div class="cycle-label">
        {#if store.mode === 'pomodoro'}
          Cycle #{store.pomodoroCycle} · {store.phase === 'focus' ? 'Focus' : 'Break'}
        {:else if store.mode === 'countdown'}
          Countdown
        {:else}
          Open Session
        {/if}
      </div>
    </div>
  </div>

  {#if activeGoal}
    <div class="active-goal-pill">
      <span>Focus Goal:</span>
      <strong>{activeGoal.title}</strong>
    </div>
  {/if}

  <!-- Controls -->
  <div class="controls">
    <button class="glass-btn primary main-play" onclick={() => store.toggleTimer()}>
      {#if store.running}
        <Pause size={18} /> Pause
      {:else}
        <Play size={18} /> Start
      {/if}
    </button>

    {#if store.mode === 'stopwatch' && store.elapsedSeconds >= 15}
      <button class="glass-btn" onclick={() => store.finishStopwatch()} title="Save session">
        <Check size={16} /> Save
      </button>
    {:else}
      <button
        class="glass-btn"
        onclick={() => store.resetTimer(true)}
        title="Reset (focus time >= 30s is saved)"
      >
        <RotateCcw size={16} />
      </button>
    {/if}
  </div>

  <!-- Custom Colored Subject Dropdown -->
  <div class="subject-row">
    <div class="subject-dropdown">
      <button
        type="button"
        class="glass-input subject-trigger"
        onclick={() => (showSubjectMenu = !showSubjectMenu)}
      >
        <span class="trigger-label">
          <span
            class="color-dot"
            style="background: {selectedSubject?.color ?? '#8a7c71'};"
          ></span>
          <span>{selectedSubject?.name ?? 'No Subject'}</span>
        </span>
        <ChevronDown size={15} class="chev" />
      </button>

      {#if showSubjectMenu}
        <div class="subject-menu glass-panel">
          <button
            type="button"
            class="subject-option"
            class:selected={store.selectedSubjectId === null}
            onclick={() => {
              store.selectedSubjectId = null;
              showSubjectMenu = false;
            }}
          >
            <span class="color-dot" style="background: #8a7c71;"></span>
            <span class="opt-name">No Subject</span>
          </button>

          {#each store.subjects as sub (sub.id)}
            <div
              class="subject-option-row"
              class:selected={store.selectedSubjectId === sub.id}
            >
              <button
                type="button"
                class="subject-option-main"
                onclick={() => {
                  store.selectedSubjectId = sub.id;
                  showSubjectMenu = false;
                }}
              >
                <span class="color-dot" style="background: {sub.color};"></span>
                <span class="opt-name">{sub.name}</span>
              </button>
              <button
                type="button"
                class="opt-delete"
                title="Delete subject"
                onclick={(e) => {
                  e.stopPropagation();
                  void store.removeSubject(sub.id);
                }}
              >
                <Trash2 size={13} />
              </button>
            </div>
          {/each}
        </div>
      {/if}
    </div>

    <button
      type="button"
      class="glass-btn icon-only"
      onclick={() => {
        showNewSubject = !showNewSubject;
        showSubjectMenu = false;
      }}
      title="Add new subject"
    >
      <Plus size={16} />
    </button>
  </div>

  {#if showNewSubject}
    <form
      class="new-subject-form"
      onsubmit={(e) => {
        e.preventDefault();
        void submitSubject();
      }}
    >
      <input
        class="glass-input"
        placeholder="Subject name (e.g. Networks)..."
        bind:value={newSubjectName}
      />
      <input type="color" class="color-picker" bind:value={newSubjectColor} />
      <button class="glass-btn primary" type="submit">OK</button>
    </form>
  {/if}
</div>

<style>
  .timer-wrap {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 12px;
  }

  .mode-tabs {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 4px;
    width: 100%;
    padding: 4px;
    border-radius: 10px;
    background: rgba(0, 0, 0, 0.28);
  }

  .mode-tabs button {
    padding: 6px 8px;
    border-radius: 7px;
    font-size: 0.78rem;
    font-weight: 500;
    color: var(--text-secondary);
    transition: all 0.15s;
  }

  .mode-tabs button.active {
    background: rgba(240, 168, 104, 0.22);
    color: var(--accent-strong);
  }

  .phase-pills {
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    gap: 6px;
  }

  .phase-pills button {
    padding: 4px 10px;
    border-radius: 999px;
    font-size: 0.74rem;
    color: var(--text-secondary);
    background: rgba(255, 255, 255, 0.05);
    border: 1px solid transparent;
  }

  .phase-pills button.active {
    border-color: var(--accent);
    color: var(--text-primary);
    background: var(--accent-soft);
  }

  .clock-ring {
    position: relative;
    width: 184px;
    height: 184px;
    display: grid;
    place-items: center;
  }

  .clock-ring svg {
    width: 100%;
    height: 100%;
    transform: rotate(-90deg);
  }

  .ring-track {
    fill: none;
    stroke: rgba(248, 212, 168, 0.11);
    stroke-width: 7;
  }

  .ring-fill {
    fill: none;
    stroke-width: 7;
    stroke-linecap: round;
    transition: stroke-dashoffset 0.5s linear, stroke 0.25s ease;
  }

  .clock-inner {
    position: absolute;
    text-align: center;
  }

  .time-text {
    font-family: var(--font-mono);
    font-size: 2.25rem;
    font-weight: 600;
    letter-spacing: -0.02em;
  }

  .cycle-label {
    font-size: 0.75rem;
    color: var(--text-secondary);
    margin-top: 2px;
  }

  .active-goal-pill {
    width: 100%;
    padding: 6px 10px;
    border-radius: 8px;
    background: var(--accent-soft);
    border: 1px solid rgba(240, 168, 104, 0.25);
    font-size: 0.78rem;
    display: flex;
    gap: 6px;
    align-items: center;
    overflow: hidden;
  }

  .active-goal-pill span {
    color: var(--text-secondary);
    flex-shrink: 0;
  }

  .active-goal-pill strong {
    color: var(--accent-strong);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .controls {
    display: flex;
    gap: 8px;
    width: 100%;
  }

  .main-play {
    flex: 1;
    padding: 10px 16px;
    font-size: 0.92rem;
  }

  .subject-row {
    display: flex;
    gap: 6px;
    width: 100%;
    position: relative;
  }

  .subject-dropdown {
    flex: 1;
    position: relative;
  }

  .subject-trigger {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    cursor: pointer;
    text-align: left;
  }

  .trigger-label {
    display: flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
  }

  .trigger-label span:last-child {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .color-dot {
    width: 10px;
    height: 10px;
    border-radius: 50%;
    flex-shrink: 0;
    box-shadow: 0 0 6px rgba(0, 0, 0, 0.45);
  }

  .subject-menu {
    position: relative;
    margin-top: 6px;
    padding: 5px;
    border-radius: 12px;
    background: var(--glass-bg-strong);
    display: flex;
    flex-direction: column;
    gap: 2px;
    max-height: 190px;
    overflow-y: auto;
    z-index: 30;
  }

  .subject-option,
  .subject-option-row {
    display: flex;
    align-items: center;
    gap: 6px;
    border-radius: 8px;
    transition: background 0.12s;
  }

  .subject-option {
    width: 100%;
    padding: 6px 8px;
    font-size: 0.82rem;
    text-align: left;
  }

  .subject-option-main {
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 6px 8px;
    font-size: 0.82rem;
    text-align: left;
  }

  .opt-name {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .subject-option:hover,
  .subject-option-row:hover {
    background: rgba(255, 255, 255, 0.08);
  }

  .subject-option.selected,
  .subject-option-row.selected {
    background: var(--accent-soft);
  }

  .opt-delete {
    padding: 5px 7px;
    color: var(--text-muted);
    display: grid;
    place-items: center;
    border-radius: 6px;
  }

  .opt-delete:hover {
    color: var(--danger);
    background: rgba(224, 108, 117, 0.14);
  }

  .icon-only {
    padding: 7px 9px;
  }

  .new-subject-form {
    display: flex;
    gap: 6px;
    width: 100%;
    align-items: center;
  }

  .color-picker {
    width: 34px;
    height: 34px;
    padding: 2px;
    border: 1px solid var(--glass-border);
    border-radius: 8px;
    background: transparent;
    cursor: pointer;
  }
</style>
