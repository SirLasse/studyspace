<script lang="ts">
  import { onDestroy } from 'svelte';
  import { Play, Pause, RotateCcw, Volume2, VolumeX, ChevronDown, Info } from 'lucide-svelte';

  type PhaseKind = 'inhale' | 'hold' | 'exhale';

  interface BreathPhase {
    label: string;
    hint: string;
    durationSec: number;
    targetScale: number;
    toneHz: number;
    kind: PhaseKind;
  }

  interface BreathPattern {
    id: string;
    name: string;
    tag: string;
    rhythmLabel: string;
    accentColor: string;
    benefit: string;
    howTo: string;
    bestFor: string;
    safetyNote?: string;
    phases: BreathPhase[];
  }

  function buildEnergyRetentionPhases(): BreathPhase[] {
    const out: BreathPhase[] = [];
    for (let i = 1; i <= 20; i++) {
      out.push({
        label: `Deep Inhale (${i}/20)`,
        hint: 'Fill belly and chest smoothly',
        durationSec: 2,
        targetScale: 1.04,
        toneHz: 432,
        kind: 'inhale',
      });
      out.push({
        label: `Soft Exhale (${i}/20)`,
        hint: 'Let go passively without forcing',
        durationSec: 1.5,
        targetScale: 0.62,
        toneHz: 324,
        kind: 'exhale',
      });
    }
    out.push({
      label: 'Retention (Hold)',
      hint: 'Hold gently on empty lungs',
      durationSec: 35,
      targetScale: 0.56,
      toneHz: 288,
      kind: 'hold',
    });
    out.push({
      label: 'Recovery Breath',
      hint: 'Deep inhale & hold gently for 15s',
      durationSec: 15,
      targetScale: 1.06,
      toneHz: 512,
      kind: 'hold',
    });
    return out;
  }

  const PATTERNS: BreathPattern[] = [
    {
      id: 'sigh',
      name: 'Nervous System Reset',
      tag: 'Stress Relief',
      rhythmLabel: '2-1-6',
      accentColor: '#7ec4cf',
      benefit: 'Rapidly lowers heart rate and acute stress within 1–2 minutes by maximizing CO₂ offload and activating the vagus nerve.',
      howTo: 'Inhale deeply through the nose, immediately take a short second top-up inhale, then exhale slowly and softly.',
      bestFor: 'Acute stress, mental overload, quick reset between study blocks.',
      phases: [
        { label: 'Inhale', hint: 'Breathe deeply through your nose', durationSec: 2, targetScale: 0.88, toneHz: 432, kind: 'inhale' },
        { label: 'Top-Up Inhale', hint: 'Short second sip of air to full', durationSec: 1, targetScale: 1.06, toneHz: 486, kind: 'inhale' },
        { label: 'Long Exhale', hint: 'Release slowly and completely', durationSec: 6, targetScale: 0.56, toneHz: 324, kind: 'exhale' },
      ],
    },
    {
      id: 'calm46',
      name: '4-6 Calming Breath',
      tag: 'Beginner',
      rhythmLabel: '4-6',
      accentColor: '#8cc084',
      benefit: 'Gently engages the parasympathetic nervous system without breath holds — effortless and beginner-friendly.',
      howTo: 'Inhale calmly through the nose for 4 seconds, then exhale smoothly for 6 seconds without tension.',
      bestFor: 'Desk breaks, mild restlessness, settling into a calm state.',
      phases: [
        { label: 'Inhale', hint: 'Calmly through the nose', durationSec: 4, targetScale: 1.02, toneHz: 432, kind: 'inhale' },
        { label: 'Exhale', hint: 'Longer, softer exhale', durationSec: 6, targetScale: 0.56, toneHz: 324, kind: 'exhale' },
      ],
    },
    {
      id: 'reset426',
      name: '4-2-6 Focus Reset',
      tag: 'Break',
      rhythmLabel: '4-2-6',
      accentColor: '#f0a868',
      benefit: 'Releases mental tension and restores clear attention during short Pomodoro breaks.',
      howTo: 'Inhale for 4s, pause gently for 2s at the top, and exhale smoothly for 6s while dropping your shoulders.',
      bestFor: '5-minute Pomodoro breaks and after intense problem-solving.',
      phases: [
        { label: 'Inhale', hint: 'Deep into your belly', durationSec: 4, targetScale: 1.02, toneHz: 432, kind: 'inhale' },
        { label: 'Brief Pause', hint: 'Rest effortlessly for 2s', durationSec: 2, targetScale: 1.02, toneHz: 486, kind: 'hold' },
        { label: 'Exhale', hint: 'Let your shoulders drop', durationSec: 6, targetScale: 0.56, toneHz: 324, kind: 'exhale' },
      ],
    },
    {
      id: 'box',
      name: 'Box Breathing',
      tag: 'Focus',
      rhythmLabel: '4-4-4-4',
      accentColor: '#f0a868',
      benefit: 'Stabilizes attention, sharpens mental clarity, and steadies heart rate under pressure.',
      howTo: 'Keep all four phases equal (4 seconds each): inhale, hold full, exhale, hold empty.',
      bestFor: 'Before exams, starting deep work, high-focus presence.',
      phases: [
        { label: 'Inhale', hint: 'Evenly through the nose', durationSec: 4, targetScale: 1.02, toneHz: 432, kind: 'inhale' },
        { label: 'Hold', hint: 'Hold gently without strain', durationSec: 4, targetScale: 1.02, toneHz: 486, kind: 'hold' },
        { label: 'Exhale', hint: 'Smooth & steady exhale', durationSec: 4, targetScale: 0.56, toneHz: 324, kind: 'exhale' },
        { label: 'Hold', hint: 'Rest softly on empty', durationSec: 4, targetScale: 0.56, toneHz: 288, kind: 'hold' },
      ],
    },
    {
      id: 'sama3333',
      name: 'Sama Vritti (Gentle Box)',
      tag: 'Beginner',
      rhythmLabel: '3-3-3-3',
      accentColor: '#e8b97e',
      benefit: 'Delivers the grounding benefits of Box Breathing with an easy 3-second pace and zero air hunger.',
      howTo: 'Follow a gentle 3-second cadence across inhale, hold, exhale, and hold.',
      bestFor: 'Beginners and quick 2-minute centering sessions.',
      phases: [
        { label: 'Inhale', hint: 'Lightly through the nose', durationSec: 3, targetScale: 1.0, toneHz: 432, kind: 'inhale' },
        { label: 'Hold', hint: 'Soft, relaxed pause', durationSec: 3, targetScale: 1.0, toneHz: 486, kind: 'hold' },
        { label: 'Exhale', hint: 'Gentle exhale', durationSec: 3, targetScale: 0.58, toneHz: 324, kind: 'exhale' },
        { label: 'Hold', hint: 'Brief calm stillness', durationSec: 3, targetScale: 0.58, toneHz: 288, kind: 'hold' },
      ],
    },
    {
      id: 'coherent',
      name: 'Coherent Breathing',
      tag: 'Balance',
      rhythmLabel: '5.5-5.5',
      accentColor: '#c9a0dc',
      benefit: 'Synchronizes breath and heart rhythm (~5.5 breaths/min), boosting heart-rate variability and emotional steadiness.',
      howTo: 'Breathe continuously like a smooth wave: 5.5s inhale directly into 5.5s exhale with no pauses.',
      bestFor: 'Sustained calm, yoga warm-ups, balanced focus.',
      phases: [
        { label: 'Inhale', hint: 'Smooth & continuous wave in', durationSec: 5.5, targetScale: 1.04, toneHz: 432, kind: 'inhale' },
        { label: 'Exhale', hint: 'Seamless, soft wave out', durationSec: 5.5, targetScale: 0.56, toneHz: 324, kind: 'exhale' },
      ],
    },
    {
      id: 'ujjayi',
      name: 'Ujjayi (Ocean Breath)',
      tag: 'Yoga',
      rhythmLabel: '5-5',
      accentColor: '#7ec4cf',
      benefit: 'Anchors attention to the subtle sound of your breath, warms the body, and deepens meditative flow.',
      howTo: 'Breathe through the nose with a slight gentle constriction at the back of the throat, creating a soft ocean sound.',
      bestFor: 'Yoga practice, meditation, quieting racing thoughts.',
      phases: [
        { label: 'Ujjayi Inhale', hint: 'Soft ocean sound through nose', durationSec: 5, targetScale: 1.04, toneHz: 432, kind: 'inhale' },
        { label: 'Ujjayi Exhale', hint: 'Steady, audible soft exhale', durationSec: 5, targetScale: 0.56, toneHz: 324, kind: 'exhale' },
      ],
    },
    {
      id: '478',
      name: '4-7-8 Deep Relaxation',
      tag: 'Sleep & Calm',
      rhythmLabel: '4-7-8',
      accentColor: '#9aa8e8',
      benefit: 'Strongly down-regulates the sympathetic nervous system, releasing deep tension and easing sleep.',
      howTo: 'Inhale quietly through the nose for 4s, hold calmly for 7s, exhale audibly through the mouth for 8s.',
      bestFor: 'Winding down after long study days or before sleep.',
      phases: [
        { label: 'Inhale', hint: 'Quietly through the nose', durationSec: 4, targetScale: 1.04, toneHz: 432, kind: 'inhale' },
        { label: 'Hold', hint: 'Calm, relaxed hold', durationSec: 7, targetScale: 1.04, toneHz: 486, kind: 'hold' },
        { label: 'Exhale', hint: 'Long, audible exhale', durationSec: 8, targetScale: 0.55, toneHz: 324, kind: 'exhale' },
      ],
    },
    {
      id: 'nadi',
      name: 'Nadi Shodhana',
      tag: 'Pranayama',
      rhythmLabel: '4-4-4',
      accentColor: '#c9a0dc',
      benefit: 'Classic yogic alternate-nostril breathing — balances mental energy, clears brain fog, and calms emotions.',
      howTo: 'Close right nostril with thumb → inhale left → close both → exhale right → inhale right → hold → exhale left.',
      bestFor: 'Pre-meditation, mental fatigue, restoring clarity.',
      phases: [
        { label: 'Inhale Left', hint: 'Close right nostril gently', durationSec: 4, targetScale: 1.02, toneHz: 432, kind: 'inhale' },
        { label: 'Hold', hint: 'Close both nostrils softly', durationSec: 4, targetScale: 1.02, toneHz: 486, kind: 'hold' },
        { label: 'Exhale Right', hint: 'Release smoothly via right', durationSec: 4, targetScale: 0.56, toneHz: 324, kind: 'exhale' },
        { label: 'Inhale Right', hint: 'Inhale calmly via right', durationSec: 4, targetScale: 1.02, toneHz: 432, kind: 'inhale' },
        { label: 'Hold', hint: 'Close both nostrils softly', durationSec: 4, targetScale: 1.02, toneHz: 486, kind: 'hold' },
        { label: 'Exhale Left', hint: 'Release smoothly via left', durationSec: 4, targetScale: 0.56, toneHz: 324, kind: 'exhale' },
      ],
    },
    {
      id: 'energy',
      name: 'Morning Energy & Retention',
      tag: 'Activation',
      rhythmLabel: '20× + 35s',
      accentColor: '#e88d72',
      benefit: 'Boosts alertness and energy via rhythmic oxygenation, followed by profound stillness during the exhale retention.',
      howTo: 'Take 20 deep rhythmic breaths (active inhale, relaxed exhale), then hold gently on empty for 35s and finish with a 15s recovery breath.',
      bestFor: 'Morning activation and beating afternoon slumps.',
      safetyNote: 'Practice only while seated or lying down — pause immediately if you feel dizzy.',
      phases: buildEnergyRetentionPhases(),
    },
  ];

  let selectedId = $state('sigh');
  let showMenu = $state(false);
  let showDetails = $state(true);
  let running = $state(false);
  let soundEnabled = $state(true);
  let phaseIndex = $state(0);
  let phaseRemaining = $state(2);
  let roundsCompleted = $state(0);
  let orbScale = $state(0.64);
  let transitionDuration = $state(0.45);

  let pattern = $derived(PATTERNS.find((p) => p.id === selectedId) ?? PATTERNS[0]);
  let currentPhase = $derived(pattern.phases[phaseIndex % pattern.phases.length]);

  let phaseProgress = $derived.by(() => {
    if (!running || currentPhase.durationSec <= 0) return 0;
    return Math.min(1, Math.max(0, 1 - phaseRemaining / currentPhase.durationSec));
  });

  let orbColors = $derived.by(() => {
    if (!running) {
      return {
        core: 'rgba(240, 168, 104, 0.24)',
        border: 'rgba(248, 212, 168, 0.45)',
        glow: 'rgba(240, 168, 104, 0.28)',
        ring: '#f0a868',
      };
    }
    if (currentPhase.kind === 'inhale') {
      return {
        core: 'rgba(246, 189, 132, 0.34)',
        border: 'rgba(255, 232, 198, 0.72)',
        glow: 'rgba(240, 168, 104, 0.42)',
        ring: '#f6bd84',
      };
    }
    if (currentPhase.kind === 'hold') {
      return {
        core: 'rgba(201, 160, 220, 0.28)',
        border: 'rgba(228, 196, 245, 0.65)',
        glow: 'rgba(201, 160, 220, 0.34)',
        ring: '#c9a0dc',
      };
    }
    return {
      core: 'rgba(126, 196, 207, 0.28)',
      border: 'rgba(176, 226, 235, 0.62)',
      glow: 'rgba(126, 196, 207, 0.32)',
      ring: '#7ec4cf',
    };
  });

  const ringCirc = 2 * Math.PI * 102;
  let intervalHandle: number | null = null;
  let lastTickMs = 0;

  function playSoftTone(freq: number) {
    if (!soundEnabled) return;
    try {
      const ctx = new AudioContext();
      const osc = ctx.createOscillator();
      const gain = ctx.createGain();
      osc.type = 'sine';
      osc.frequency.value = freq;
      const now = ctx.currentTime;
      gain.gain.setValueAtTime(0.0001, now);
      gain.gain.exponentialRampToValueAtTime(0.055, now + 0.06);
      gain.gain.exponentialRampToValueAtTime(0.0001, now + 0.8);
      osc.connect(gain);
      gain.connect(ctx.destination);
      osc.start(now);
      osc.stop(now + 0.85);
      setTimeout(() => void ctx.close(), 1100);
    } catch {
      // Ignore audio errors
    }
  }

  function applyPhaseVisual(phase: BreathPhase) {
    transitionDuration = Math.max(0.25, phase.durationSec);
    orbScale = phase.targetScale;
    playSoftTone(phase.toneHz);
  }

  function selectPattern(id: string) {
    stop();
    selectedId = id;
    showMenu = false;
    phaseIndex = 0;
    roundsCompleted = 0;
    const p = PATTERNS.find((x) => x.id === id) ?? PATTERNS[0];
    phaseRemaining = p.phases[0].durationSec;
    transitionDuration = 0.35;
    orbScale = 0.64;
  }

  function start() {
    if (running) return;
    running = true;
    showMenu = false;
    lastTickMs = performance.now();
    applyPhaseVisual(currentPhase);

    intervalHandle = window.setInterval(() => {
      const now = performance.now();
      const dt = (now - lastTickMs) / 1000;
      lastTickMs = now;
      phaseRemaining = Math.max(0, phaseRemaining - dt);

      if (phaseRemaining <= 0.02) {
        const nextIdx = phaseIndex + 1;
        if (nextIdx >= pattern.phases.length) {
          phaseIndex = 0;
          roundsCompleted += 1;
        } else {
          phaseIndex = nextIdx;
        }
        const nextPhase = pattern.phases[phaseIndex];
        phaseRemaining = nextPhase.durationSec;
        applyPhaseVisual(nextPhase);
      }
    }, 60);
  }

  function stop() {
    running = false;
    if (intervalHandle !== null) {
      window.clearInterval(intervalHandle);
      intervalHandle = null;
    }
  }

  function reset() {
    stop();
    phaseIndex = 0;
    roundsCompleted = 0;
    phaseRemaining = pattern.phases[0].durationSec;
    transitionDuration = 0.35;
    orbScale = 0.64;
  }

  onDestroy(() => stop());
</script>

<div class="breath-wrap">
  <!-- Custom Dark Glassmorphism Dropdown -->
  <div class="selector-row">
    <div class="pattern-dropdown">
      <button
        type="button"
        class="glass-input pattern-trigger"
        onclick={() => (showMenu = !showMenu)}
      >
        <span class="trigger-left">
          <span class="dot" style="background: {pattern.accentColor};"></span>
          <span class="trigger-name">{pattern.name}</span>
        </span>
        <span class="trigger-right">
          <span class="rhythm-chip">{pattern.rhythmLabel}</span>
          <ChevronDown size={15} />
        </span>
      </button>

      {#if showMenu}
        <div class="pattern-menu glass-panel">
          {#each PATTERNS as p (p.id)}
            <button
              type="button"
              class="pattern-option"
              class:selected={p.id === selectedId}
              onclick={() => selectPattern(p.id)}
            >
              <span class="dot" style="background: {p.accentColor};"></span>
              <span class="opt-main">
                <span class="opt-title">{p.name}</span>
                <span class="opt-tag">{p.tag}</span>
              </span>
              <span class="rhythm-chip">{p.rhythmLabel}</span>
            </button>
          {/each}
        </div>
      {/if}
    </div>

    <button
      type="button"
      class="glass-btn info-toggle"
      class:active-info={showDetails}
      onclick={() => (showDetails = !showDetails)}
      title="Toggle technique guide & benefits"
    >
      <Info size={15} />
    </button>
  </div>

  <!-- Detailed Benefits & Guide Card -->
  {#if showDetails}
    <div class="info-card">
      <div class="info-row">
        <span class="info-label">Benefit</span>
        <p>{pattern.benefit}</p>
      </div>
      <div class="info-row">
        <span class="info-label">Technique</span>
        <p>{pattern.howTo}</p>
      </div>
      <div class="info-row">
        <span class="info-label">Best For</span>
        <p>{pattern.bestFor}</p>
      </div>
      {#if pattern.safetyNote}
        <p class="safety">{pattern.safetyNote}</p>
      {/if}
    </div>
  {/if}

  <!-- Large Atmospheric Breathing Orb Stage -->
  <div class="orb-stage">
    <svg class="phase-svg" viewBox="0 0 220 220">
      <circle cx="110" cy="110" r="102" class="svg-track" />
      <circle
        cx="110"
        cy="110"
        r="102"
        class="svg-fill"
        style="stroke: {orbColors.ring}; stroke-dasharray: {ringCirc}; stroke-dashoffset: {ringCirc * (1 - phaseProgress)};"
      />
    </svg>

    <div
      class="orb-outer-ring"
      style="transform: scale({orbScale}); transition: transform {transitionDuration}s ease-in-out; border-color: {orbColors.border};"
    ></div>

    <div
      class="orb-halo"
      style="transform: scale({orbScale * 1.06}); transition: transform {transitionDuration}s ease-in-out; background: radial-gradient(circle, {orbColors.glow} 0%, rgba(0,0,0,0) 72%);"
    ></div>

    <div
      class="orb-core"
      style="transform: scale({orbScale}); transition: transform {transitionDuration}s ease-in-out; background: radial-gradient(circle at 34% 28%, rgba(255, 245, 232, 0.32), {orbColors.core}); border-color: {orbColors.border}; box-shadow: 0 0 38px {orbColors.glow};"
    ></div>

    <div class="orb-overlay">
      <div class="phase-label">{running ? currentPhase.label : pattern.tag}</div>
      <div class="phase-time">{phaseRemaining.toFixed(1)}s</div>
      <div class="phase-hint">{running ? currentPhase.hint : `Rounds: ${roundsCompleted}`}</div>
    </div>
  </div>

  <!-- Controls -->
  <div class="controls">
    <button
      type="button"
      class="glass-btn primary play-btn"
      onclick={() => (running ? stop() : start())}
    >
      {#if running}
        <Pause size={16} /> Pause
      {:else}
        <Play size={16} /> Start
      {/if}
    </button>
    <button type="button" class="glass-btn" onclick={reset} title="Reset">
      <RotateCcw size={15} />
    </button>
    <button
      type="button"
      class="glass-btn"
      onclick={() => (soundEnabled = !soundEnabled)}
      title={soundEnabled ? 'Mute 432Hz phase chime' : 'Enable 432Hz phase chime'}
    >
      {#if soundEnabled}
        <Volume2 size={15} color="var(--accent)" />
      {:else}
        <VolumeX size={15} />
      {/if}
    </button>
  </div>

  {#if running}
    <div class="round-footer">Completed rounds: {roundsCompleted}</div>
  {/if}
</div>

<style>
  .breath-wrap {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .selector-row {
    display: flex;
    gap: 6px;
    align-items: flex-start;
  }

  .pattern-dropdown {
    flex: 1;
    min-width: 0;
    position: relative;
  }

  .pattern-trigger {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    cursor: pointer;
    text-align: left;
  }

  .trigger-left {
    display: flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
  }

  .trigger-name {
    font-size: 0.84rem;
    font-weight: 500;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .trigger-right {
    display: flex;
    align-items: center;
    gap: 6px;
    flex-shrink: 0;
    color: var(--text-secondary);
  }

  .dot {
    width: 9px;
    height: 9px;
    border-radius: 50%;
    flex-shrink: 0;
  }

  .rhythm-chip {
    font-family: var(--font-mono);
    font-size: 0.68rem;
    padding: 2px 6px;
    border-radius: 999px;
    background: rgba(255, 245, 235, 0.08);
    color: var(--accent-strong);
    flex-shrink: 0;
  }

  .pattern-menu {
    margin-top: 6px;
    padding: 5px;
    border-radius: 12px;
    background: var(--glass-bg-strong);
    display: flex;
    flex-direction: column;
    gap: 2px;
    max-height: 215px;
    overflow-y: auto;
  }

  .pattern-option {
    display: flex;
    align-items: center;
    gap: 8px;
    width: 100%;
    padding: 7px 9px;
    border-radius: 8px;
    text-align: left;
    transition: background 0.12s;
  }

  .pattern-option:hover {
    background: rgba(255, 255, 255, 0.08);
  }

  .pattern-option.selected {
    background: var(--accent-soft);
  }

  .opt-main {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 1px;
  }

  .opt-title {
    font-size: 0.81rem;
    font-weight: 500;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .opt-tag {
    font-size: 0.68rem;
    color: var(--text-muted);
  }

  .info-toggle {
    padding: 8px 9px;
    flex-shrink: 0;
  }

  .info-toggle.active-info {
    border-color: var(--accent);
    color: var(--accent-strong);
    background: var(--accent-soft);
  }

  .info-card {
    padding: 10px 12px;
    border-radius: 12px;
    background: rgba(12, 9, 8, 0.48);
    border: 1px solid rgba(248, 212, 168, 0.1);
    display: flex;
    flex-direction: column;
    gap: 7px;
  }

  .info-row {
    display: flex;
    flex-direction: column;
    gap: 1px;
  }

  .info-label {
    font-size: 0.66rem;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--accent);
  }

  .info-row p {
    font-size: 0.76rem;
    color: var(--text-secondary);
    line-height: 1.42;
  }

  .safety {
    font-size: 0.71rem;
    color: var(--accent-strong);
    background: var(--accent-soft);
    padding: 5px 8px;
    border-radius: 7px;
  }

  .orb-stage {
    position: relative;
    height: 236px;
    display: grid;
    place-items: center;
    margin: 2px 0;
  }

  .phase-svg {
    position: absolute;
    width: 220px;
    height: 220px;
    transform: rotate(-90deg);
    pointer-events: none;
  }

  .svg-track {
    fill: none;
    stroke: rgba(248, 212, 168, 0.09);
    stroke-width: 3;
  }

  .svg-fill {
    fill: none;
    stroke-width: 3.5;
    stroke-linecap: round;
    transition: stroke 0.35s ease;
  }

  .orb-outer-ring,
  .orb-halo,
  .orb-core {
    position: absolute;
    border-radius: 50%;
    will-change: transform;
    pointer-events: none;
  }

  .orb-outer-ring {
    width: 184px;
    height: 184px;
    border: 1px dashed rgba(248, 212, 168, 0.25);
    opacity: 0.55;
  }

  .orb-halo {
    width: 204px;
    height: 204px;
  }

  .orb-core {
    width: 156px;
    height: 156px;
    border: 1.5px solid;
  }

  .orb-overlay {
    position: relative;
    z-index: 2;
    text-align: center;
    pointer-events: none;
    max-width: 175px;
    padding: 0 8px;
  }

  .phase-label {
    font-size: 0.96rem;
    font-weight: 600;
    color: var(--text-primary);
    text-shadow: 0 1px 8px rgba(0, 0, 0, 0.65);
  }

  .phase-time {
    font-family: var(--font-mono);
    font-size: 1.55rem;
    font-weight: 600;
    color: var(--accent-strong);
    margin: 2px 0;
    text-shadow: 0 1px 10px rgba(0, 0, 0, 0.6);
  }

  .phase-hint {
    font-size: 0.72rem;
    color: var(--text-secondary);
    line-height: 1.3;
    text-shadow: 0 1px 6px rgba(0, 0, 0, 0.7);
  }

  .controls {
    display: flex;
    gap: 6px;
  }

  .play-btn {
    flex: 1;
  }

  .round-footer {
    text-align: center;
    font-size: 0.73rem;
    color: var(--text-muted);
  }
</style>
