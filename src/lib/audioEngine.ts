import { toAssetUrl } from './api';

export type BuiltinSoundId = 'brown' | 'pink' | 'white' | 'rain' | 'fireplace';

interface BuiltinNode {
  gain: GainNode;
  stop: () => void;
}

interface CustomTrackNode {
  audio: HTMLAudioElement;
  volume: number;
  playing: boolean;
}

export class OfflineAudioEngine {
  private ctx: AudioContext | null = null;
  private masterGain: GainNode | null = null;
  private builtins = new Map<BuiltinSoundId, BuiltinNode>();
  private customTracks = new Map<string, CustomTrackNode>();
  private masterVolume = 0.85;

  private ensureContext(): AudioContext {
    if (!this.ctx) {
      this.ctx = new AudioContext();
      this.masterGain = this.ctx.createGain();
      this.masterGain.gain.value = this.masterVolume;
      this.masterGain.connect(this.ctx.destination);
    }
    if (this.ctx.state === 'suspended') {
      void this.ctx.resume();
    }
    return this.ctx;
  }

  setMasterVolume(vol: number) {
    this.masterVolume = Math.max(0, Math.min(1, vol));
    if (this.masterGain && this.ctx) {
      this.masterGain.gain.setTargetAtTime(this.masterVolume, this.ctx.currentTime, 0.04);
    }
    for (const track of this.customTracks.values()) {
      track.audio.volume = track.volume * this.masterVolume;
    }
  }

  setBuiltinVolume(id: BuiltinSoundId, volume: number) {
    const clamped = Math.max(0, Math.min(1, volume));
    if (clamped <= 0.005) {
      const existing = this.builtins.get(id);
      if (existing) {
        existing.stop();
        this.builtins.delete(id);
      }
      return;
    }

    const ctx = this.ensureContext();
    let node = this.builtins.get(id);
    if (!node) {
      node = this.createBuiltinNode(ctx, id);
      this.builtins.set(id, node);
    }
    node.gain.gain.setTargetAtTime(clamped * 0.45, ctx.currentTime, 0.08);
  }

  private createNoiseBuffer(ctx: AudioContext, type: 'white' | 'pink' | 'brown'): AudioBuffer {
    const sampleRate = ctx.sampleRate;
    const length = sampleRate * 4;
    const buffer = ctx.createBuffer(2, length, sampleRate);

    for (let ch = 0; ch < 2; ch++) {
      const data = buffer.getChannelData(ch);
      if (type === 'white') {
        for (let i = 0; i < length; i++) {
          data[i] = Math.random() * 2 - 1;
        }
      } else if (type === 'pink') {
        let b0 = 0, b1 = 0, b2 = 0, b3 = 0, b4 = 0, b5 = 0, b6 = 0;
        for (let i = 0; i < length; i++) {
          const white = Math.random() * 2 - 1;
          b0 = 0.99886 * b0 + white * 0.0555179;
          b1 = 0.99332 * b1 + white * 0.0750759;
          b2 = 0.96900 * b2 + white * 0.1538520;
          b3 = 0.86650 * b3 + white * 0.3104856;
          b4 = 0.55000 * b4 + white * 0.5329522;
          b5 = -0.7616 * b5 - white * 0.0168980;
          data[i] = (b0 + b1 + b2 + b3 + b4 + b5 + b6 + white * 0.5362) * 0.11;
          b6 = white * 0.115926;
        }
      } else {
        let lastOut = 0;
        for (let i = 0; i < length; i++) {
          const white = Math.random() * 2 - 1;
          data[i] = (lastOut + 0.02 * white) / 1.02;
          lastOut = data[i];
          data[i] *= 3.2;
        }
      }
    }
    return buffer;
  }

  private createBuiltinNode(ctx: AudioContext, id: BuiltinSoundId): BuiltinNode {
    const gain = ctx.createGain();
    gain.gain.value = 0;
    gain.connect(this.masterGain!);

    const src = ctx.createBufferSource();
    src.loop = true;

    if (id === 'white' || id === 'pink' || id === 'brown') {
      src.buffer = this.createNoiseBuffer(ctx, id);
      const filter = ctx.createBiquadFilter();
      filter.type = 'lowpass';
      filter.frequency.value = id === 'brown' ? 420 : id === 'pink' ? 2400 : 8500;
      src.connect(filter);
      filter.connect(gain);
      src.start();
      return {
        gain,
        stop: () => {
          try { src.stop(); } catch {}
          src.disconnect();
          filter.disconnect();
          gain.disconnect();
        },
      };
    }

    if (id === 'rain') {
      src.buffer = this.createNoiseBuffer(ctx, 'pink');
      const bp = ctx.createBiquadFilter();
      bp.type = 'bandpass';
      bp.frequency.value = 1150;
      bp.Q.value = 0.65;

      const lfo = ctx.createOscillator();
      const lfoGain = ctx.createGain();
      lfo.frequency.value = 0.14;
      lfoGain.gain.value = 220;
      lfo.connect(lfoGain);
      lfoGain.connect(bp.frequency);

      src.connect(bp);
      bp.connect(gain);
      src.start();
      lfo.start();
      return {
        gain,
        stop: () => {
          try { src.stop(); lfo.stop(); } catch {}
          src.disconnect();
          lfo.disconnect();
          bp.disconnect();
          gain.disconnect();
        },
      };
    }

    // fireplace: warm low brown rumble + soft crackle modulation
    src.buffer = this.createNoiseBuffer(ctx, 'brown');
    const lp = ctx.createBiquadFilter();
    lp.type = 'lowpass';
    lp.frequency.value = 260;

    const lfo = ctx.createOscillator();
    const lfoGain = ctx.createGain();
    lfo.frequency.value = 0.4;
    lfoGain.gain.value = 70;
    lfo.connect(lfoGain);
    lfoGain.connect(lp.frequency);

    src.connect(lp);
    lp.connect(gain);
    src.start();
    lfo.start();
    return {
      gain,
      stop: () => {
        try { src.stop(); lfo.stop(); } catch {}
        src.disconnect();
        lfo.disconnect();
        lp.disconnect();
        gain.disconnect();
      },
    };
  }

  setCustomTrack(id: string, path: string, volume: number) {
    const clamped = Math.max(0, Math.min(1, volume));
    let entry = this.customTracks.get(id);

    if (clamped <= 0.005) {
      if (entry) {
        entry.audio.pause();
        entry.playing = false;
        entry.volume = 0;
      }
      return;
    }

    if (!entry) {
      const audio = new Audio(toAssetUrl(path));
      audio.loop = true;
      audio.preload = 'auto';
      entry = { audio, volume: clamped, playing: false };
      this.customTracks.set(id, entry);
    }

    entry.volume = clamped;
    entry.audio.volume = clamped * this.masterVolume;
    if (!entry.playing) {
      entry.playing = true;
      void entry.audio.play().catch(() => {
        if (entry) entry.playing = false;
      });
    }
  }

  removeCustomTrack(id: string) {
    const entry = this.customTracks.get(id);
    if (entry) {
      entry.audio.pause();
      entry.audio.src = '';
      this.customTracks.delete(id);
    }
  }

  stopAll() {
    for (const node of this.builtins.values()) {
      node.stop();
    }
    this.builtins.clear();
    for (const entry of this.customTracks.values()) {
      entry.audio.pause();
      entry.playing = false;
    }
  }
}

export const audioEngine = new OfflineAudioEngine();
