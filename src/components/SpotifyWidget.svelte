<script lang="ts">
  import { onMount } from 'svelte';
  import { Play, Pause, SkipBack, SkipForward, Disc3 } from 'lucide-svelte';
  import { getMprisState, sendMprisAction } from '../lib/api';
  import { store, formatTime } from '../lib/stores.svelte';
  import type { MprisState } from '../lib/types';

  let mpris = $state<MprisState | null>(null);

  async function poll() {
    if (document.hidden) return;
    try {
      mpris = await getMprisState(store.config.preferred_mpris_player);
    } catch {
      mpris = null;
    }
  }

  async function action(act: 'play_pause' | 'next' | 'previous') {
    if (!mpris?.active_bus_name) return;
    try {
      await sendMprisAction(mpris.active_bus_name, act);
      setTimeout(() => void poll(), 160);
    } catch (err) {
      console.error('MPRIS action error:', err);
    }
  }

  function selectPlayer(busName: string) {
    store.updateConfigPatch({ preferred_mpris_player: busName || null });
    void poll();
  }

  onMount(() => {
    void poll();
    const id = window.setInterval(() => void poll(), 1800);
    return () => window.clearInterval(id);
  });

  let progressPct = $derived.by(() => {
    if (!mpris || mpris.length_us <= 0) return 0;
    return Math.min(100, Math.max(0, (mpris.position_us / mpris.length_us) * 100));
  });
</script>

<div class="spotify-wrap">
  {#if !mpris || !mpris.available}
    <div class="offline-card">
      <Disc3 size={24} color="var(--text-muted)" />
      <div>
        <div class="offline-title">No MPRIS player active</div>
        <div class="offline-sub">
          Start Spotify (desktop, browser, spotifyd, or ncspot) — local D-Bus controls appear automatically.
        </div>
      </div>
    </div>
  {:else}
    <div class="track-header">
      <div class="cover-box">
        {#if mpris.art_url}
          <img src={mpris.art_url} alt="Cover" />
        {:else}
          <Disc3 size={26} color="var(--accent)" />
        {/if}
      </div>

      <div class="meta">
        <div class="track-title" title={mpris.title}>{mpris.title || 'Unknown Track'}</div>
        <div class="track-artist" title={mpris.artist}>{mpris.artist || mpris.player_name}</div>
        <div class="player-badge">{mpris.player_name} · {mpris.playback_status}</div>
      </div>
    </div>

    {#if mpris.length_us > 0}
      <div class="progress-area">
        <div class="progress-bar">
          <div class="progress-fill" style="width: {progressPct}%;"></div>
        </div>
        <div class="time-row">
          <span>{formatTime(mpris.position_us / 1_000_000)}</span>
          <span>{formatTime(mpris.length_us / 1_000_000)}</span>
        </div>
      </div>
    {/if}

    <div class="controls-row">
      <button
        class="glass-btn ctrl-btn"
        onclick={() => action('previous')}
        disabled={!mpris.can_go_previous}
        title="Previous track"
      >
        <SkipBack size={16} />
      </button>
      <button class="glass-btn primary ctrl-play" onclick={() => action('play_pause')}>
        {#if mpris.playback_status === 'Playing'}
          <Pause size={17} />
        {:else}
          <Play size={17} />
        {/if}
      </button>
      <button
        class="glass-btn ctrl-btn"
        onclick={() => action('next')}
        disabled={!mpris.can_go_next}
        title="Next track"
      >
        <SkipForward size={16} />
      </button>
    </div>

    {#if mpris.players.length > 1}
      <select
        class="glass-input player-select"
        value={mpris.active_bus_name ?? ''}
        onchange={(e) => selectPlayer(e.currentTarget.value)}
      >
        {#each mpris.players as p}
          <option value={p.bus_name}>{p.display_name}</option>
        {/each}
      </select>
    {/if}
  {/if}
</div>

<style>
  .spotify-wrap {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .offline-card {
    display: flex;
    gap: 10px;
    align-items: flex-start;
    padding: 6px 2px;
  }

  .offline-title {
    font-size: 0.85rem;
    font-weight: 600;
    color: var(--text-secondary);
  }

  .offline-sub {
    font-size: 0.75rem;
    color: var(--text-muted);
    margin-top: 3px;
    line-height: 1.4;
  }

  .track-header {
    display: flex;
    gap: 12px;
    align-items: center;
  }

  .cover-box {
    width: 54px;
    height: 54px;
    border-radius: 10px;
    overflow: hidden;
    background: rgba(255, 255, 255, 0.06);
    display: grid;
    place-items: center;
    flex-shrink: 0;
  }

  .cover-box img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }

  .meta {
    min-width: 0;
    flex: 1;
  }

  .track-title {
    font-size: 0.88rem;
    font-weight: 600;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .track-artist {
    font-size: 0.78rem;
    color: var(--text-secondary);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    margin-top: 2px;
  }

  .player-badge {
    font-size: 0.68rem;
    color: var(--accent);
    margin-top: 3px;
  }

  .progress-area {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .progress-bar {
    width: 100%;
    height: 4px;
    border-radius: 999px;
    background: rgba(248, 212, 168, 0.16);
    overflow: hidden;
  }

  .progress-fill {
    height: 100%;
    background: var(--accent);
    border-radius: 999px;
    transition: width 0.5s linear;
  }

  .time-row {
    display: flex;
    justify-content: space-between;
    font-family: var(--font-mono);
    font-size: 0.68rem;
    color: var(--text-muted);
  }

  .controls-row {
    display: flex;
    justify-content: center;
    gap: 8px;
  }

  .ctrl-btn {
    padding: 7px 12px;
  }

  .ctrl-play {
    padding: 7px 20px;
  }

  .player-select {
    font-size: 0.76rem;
    padding: 5px 8px;
  }
</style>
