<script lang="ts">
  import { onMount } from 'svelte';
  import { open } from '@tauri-apps/plugin-dialog';
  import { FolderOpen, Volume2, VolumeX, Trash2, Music } from 'lucide-svelte';
  import { audioEngine, type BuiltinSoundId } from '../lib/audioEngine';
  import { scanAudioFolder } from '../lib/api';
  import { store } from '../lib/stores.svelte';

  const builtinSounds: { id: BuiltinSoundId; label: string }[] = [
    { id: 'rain', label: 'Rain (Synth)' },
    { id: 'brown', label: 'Brown Noise' },
    { id: 'pink', label: 'Pink Noise' },
    { id: 'fireplace', label: 'Fireplace Hum' },
    { id: 'white', label: 'White Noise' },
  ];

  let masterVolume = $state(store.config.master_volume ?? 0.85);
  let builtinVolumes = $state<Record<BuiltinSoundId, number>>({
    rain: store.config.builtin_sound_volumes?.rain ?? 0,
    brown: store.config.builtin_sound_volumes?.brown ?? 0,
    pink: store.config.builtin_sound_volumes?.pink ?? 0,
    fireplace: store.config.builtin_sound_volumes?.fireplace ?? 0,
    white: store.config.builtin_sound_volumes?.white ?? 0,
  });
  let customVolumes = $state<Record<string, number>>({});

  onMount(() => {
    audioEngine.setMasterVolume(masterVolume);
    for (const s of builtinSounds) {
      const vol = builtinVolumes[s.id];
      if (vol > 0.005) {
        audioEngine.setBuiltinVolume(s.id, vol);
      }
    }
  });

  function updateMaster(v: number) {
    masterVolume = v;
    audioEngine.setMasterVolume(v);
    store.updateConfigPatch({ master_volume: v });
  }

  function updateBuiltin(id: BuiltinSoundId, v: number) {
    builtinVolumes[id] = v;
    audioEngine.setBuiltinVolume(id, v);
    store.updateConfigPatch({
      builtin_sound_volumes: { ...builtinVolumes },
    });
  }

  function updateCustom(id: string, path: string, v: number) {
    customVolumes[id] = v;
    audioEngine.setCustomTrack(id, path, v);
  }

  function muteAll() {
    for (const s of builtinSounds) {
      builtinVolumes[s.id] = 0;
    }
    for (const k of Object.keys(customVolumes)) {
      customVolumes[k] = 0;
    }
    audioEngine.stopAll();
    store.updateConfigPatch({
      builtin_sound_volumes: { ...builtinVolumes },
    });
  }

  async function importAudioFolder() {
    try {
      const selected = await open({ directory: true, multiple: false, title: 'Select Audio Folder' });
      if (typeof selected === 'string') {
        const tracks = await scanAudioFolder(selected);
        store.addCustomAudioTracks(tracks);
      }
    } catch (err) {
      console.error('Import folder failed:', err);
    }
  }

  async function importAudioFiles() {
    try {
      const selected = await open({
        multiple: true,
        title: 'Select Audio Files',
        filters: [{ name: 'Audio', extensions: ['mp3', 'ogg', 'opus', 'flac', 'wav', 'm4a'] }],
      });
      const paths = Array.isArray(selected) ? selected : selected ? [selected] : [];
      const items = paths.map((p) => {
        const base = p.split('/').pop() ?? 'Track';
        return {
          id: crypto.randomUUID(),
          name: base.replace(/\.[^.]+$/, ''),
          path: p,
          kind: 'audio' as const,
        };
      });
      store.addCustomAudioTracks(items);
    } catch (err) {
      console.error('Import audio files failed:', err);
    }
  }

  function removeTrack(id: string) {
    audioEngine.removeCustomTrack(id);
    delete customVolumes[id];
    store.removeCustomAudioTrack(id);
  }
</script>

<div class="mixer-wrap">
  <div class="master-row">
    <Volume2 size={16} color="var(--accent)" />
    <span class="label">Master</span>
    <input
      type="range"
      min="0"
      max="1"
      step="0.01"
      value={masterVolume}
      oninput={(e) => updateMaster(parseFloat(e.currentTarget.value))}
    />
    <button class="glass-btn mute-btn" onclick={muteAll} title="Mute all">
      <VolumeX size={14} />
    </button>
  </div>

  <div class="section-title">Offline Ambient Synth</div>
  <div class="track-list">
    {#each builtinSounds as s}
      <div class="track-row">
        <span class="track-name">{s.label}</span>
        <input
          type="range"
          min="0"
          max="1"
          step="0.01"
          value={builtinVolumes[s.id]}
          oninput={(e) => updateBuiltin(s.id, parseFloat(e.currentTarget.value))}
        />
      </div>
    {/each}
  </div>

  <div class="section-header">
    <span class="section-title">Local Audio Tracks</span>
    <div class="import-actions">
      <button class="glass-btn small" onclick={importAudioFiles} title="Import audio files">
        <Music size={13} /> Files
      </button>
      <button class="glass-btn small" onclick={importAudioFolder} title="Scan audio folder">
        <FolderOpen size={13} /> Folder
      </button>
    </div>
  </div>

  {#if store.config.custom_audio_tracks.length === 0}
    <p class="empty-hint">Import local MP3, OGG, FLAC, or WAV files or scan a lo-fi folder.</p>
  {:else}
    <div class="track-list custom-list">
      {#each store.config.custom_audio_tracks as track (track.id)}
        <div class="track-row">
          <span class="track-name" title={track.name}>{track.name}</span>
          <input
            type="range"
            min="0"
            max="1"
            step="0.01"
            value={customVolumes[track.id] ?? 0}
            oninput={(e) => updateCustom(track.id, track.path, parseFloat(e.currentTarget.value))}
          />
          <button class="del-btn" onclick={() => removeTrack(track.id)} title="Remove">
            <Trash2 size={13} />
          </button>
        </div>
      {/each}
    </div>
  {/if}
</div>

<style>
  .mixer-wrap {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .master-row {
    display: flex;
    align-items: center;
    gap: 8px;
    padding-bottom: 8px;
    border-bottom: 1px solid rgba(248, 212, 168, 0.1);
  }

  .master-row input {
    flex: 1;
  }

  .label {
    font-size: 0.8rem;
    font-weight: 600;
  }

  .mute-btn {
    padding: 5px 7px;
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

  .import-actions {
    display: flex;
    gap: 5px;
  }

  .small {
    padding: 4px 8px;
    font-size: 0.74rem;
  }

  .track-list {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .custom-list {
    max-height: 170px;
    overflow-y: auto;
  }

  .track-row {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .track-name {
    width: 118px;
    font-size: 0.8rem;
    color: var(--text-secondary);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .track-row input {
    flex: 1;
  }

  .del-btn {
    color: var(--text-muted);
    padding: 3px;
  }

  .del-btn:hover {
    color: var(--danger);
  }

  .empty-hint {
    font-size: 0.78rem;
    color: var(--text-muted);
    text-align: center;
    padding: 10px 4px;
  }
</style>
