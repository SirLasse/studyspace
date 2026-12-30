<script lang="ts">
  import { onMount } from 'svelte';
  import { store } from '../lib/stores.svelte';
  import { toAssetUrl } from '../lib/api';

  let canvasEl = $state<HTMLCanvasElement | null>(null);
  let posterCanvasEl = $state<HTMLCanvasElement | null>(null);
  let videoEl = $state<HTMLVideoElement | null>(null);
  let mediaError = $state('');
  let isLoopRestarting = false;

  let customBg = $derived.by(() => {
    const active = store.config.active_scene;
    if (!active.startsWith('custom:')) return null;
    const id = active.slice('custom:'.length);
    return store.config.custom_backgrounds.find((b) => b.id === id) ?? null;
  });

  function applyVideoSpeed() {
    if (!videoEl) return;
    const speed = Math.max(0.25, Math.min(1.5, store.config.background_video_speed ?? 1.0));
    videoEl.defaultPlaybackRate = speed;
    if (Math.abs(videoEl.playbackRate - speed) > 0.001) {
      videoEl.playbackRate = speed;
    }
  }

  function capturePosterFrame() {
    if (!videoEl || !posterCanvasEl || videoEl.videoWidth === 0) return;
    if (posterCanvasEl.width !== videoEl.videoWidth || posterCanvasEl.height !== videoEl.videoHeight) {
      posterCanvasEl.width = videoEl.videoWidth;
      posterCanvasEl.height = videoEl.videoHeight;
    }
    const pctx = posterCanvasEl.getContext('2d');
    if (pctx) {
      pctx.drawImage(videoEl, 0, 0, posterCanvasEl.width, posterCanvasEl.height);
    }
  }

  function handleVideoEnded() {
    if (!videoEl || isLoopRestarting) return;
    isLoopRestarting = true;
    // Hold exact final frame on the backing canvas while seeking to exact keyframe 0
    capturePosterFrame();
    videoEl.currentTime = 0;
    applyVideoSpeed();
    void videoEl.play().catch(() => {});
  }

  function handleVideoSeeked() {
    isLoopRestarting = false;
    applyVideoSpeed();
  }

  $effect(() => {
    const _scene = store.config.active_scene;
    const _speed = store.config.background_video_speed;
    mediaError = '';
    isLoopRestarting = false;
    applyVideoSpeed();
  });

  onMount(() => {
    let rafId = 0;
    const SCALE = 0.65; // Renders smoothly at ~42% pixel fillrate while staying soft & crisp
    let width = Math.max(320, Math.round(window.innerWidth * SCALE));
    let height = Math.max(200, Math.round(window.innerHeight * SCALE));

    interface Particle {
      x: number;
      y: number;
      r: number;
      alpha: number;
      hue: number;
      phase: number;
    }

    const particles: Particle[] = [];

    function seedParticles(count: number) {
      particles.length = 0;
      for (let i = 0; i < count; i++) {
        particles.push({
          x: Math.random() * width,
          y: Math.random() * height,
          r: Math.random() * 2.0 + 0.7,
          alpha: Math.random() * 0.65 + 0.15,
          hue: 24 + Math.random() * 24,
          phase: Math.random() * Math.PI * 2,
        });
      }
    }

    function resize() {
      if (!canvasEl) return;
      width = Math.max(320, Math.round(window.innerWidth * SCALE));
      height = Math.max(200, Math.round(window.innerHeight * SCALE));
      canvasEl.width = width;
      canvasEl.height = height;
      seedParticles(85);
    }

    resize();
    window.addEventListener('resize', resize);

    let t = 0;
    let lastTs = performance.now();
    let lightningFlash = 0;
    const FRAME_INTERVAL_MS = 1000 / 30; // Smooth 30fps cap keeps CPU/GPU cool on Linux

    function draw(ts: number) {
      rafId = requestAnimationFrame(draw);

      // Pause canvas rendering completely when window is hidden or custom media is active
      if (document.hidden || !canvasEl || (customBg && !mediaError)) {
        lastTs = ts;
        return;
      }

      const elapsedMs = ts - lastTs;
      if (elapsedMs < FRAME_INTERVAL_MS) return;

      // Smooth delta-time (clamped to prevent jumps after tab switch)
      const dt = Math.min(0.08, Math.max(0.001, elapsedMs / 1000));
      lastTs = ts;
      t += dt * 0.75;
      const stepScale = dt * 60;

      const ctx = canvasEl.getContext('2d', { alpha: false });
      if (!ctx) return;

      const scene = store.config.active_scene;

      if (scene === 'ocean') {
        const sky = ctx.createLinearGradient(0, 0, 0, height * 0.56);
        sky.addColorStop(0, '#0b1628');
        sky.addColorStop(0.65, '#19324d');
        sky.addColorStop(1, '#3b4a5e');
        ctx.fillStyle = sky;
        ctx.fillRect(0, 0, width, height * 0.56);

        const moonX = width * 0.68;
        const moonY = height * 0.28;
        const glow = ctx.createRadialGradient(moonX, moonY, 6, moonX, moonY, 105);
        glow.addColorStop(0, 'rgba(255, 232, 196, 0.65)');
        glow.addColorStop(0.3, 'rgba(240, 190, 130, 0.22)');
        glow.addColorStop(1, 'rgba(0,0,0,0)');
        ctx.fillStyle = glow;
        ctx.beginPath();
        ctx.arc(moonX, moonY, 105, 0, Math.PI * 2);
        ctx.fill();

        const sea = ctx.createLinearGradient(0, height * 0.52, 0, height);
        sea.addColorStop(0, '#16324a');
        sea.addColorStop(0.5, '#0e2236');
        sea.addColorStop(1, '#071320');
        ctx.fillStyle = sea;
        ctx.fillRect(0, height * 0.52, width, height * 0.48);

        for (let i = 0; i < 20; i++) {
          const ry = height * 0.55 + i * ((height * 0.42) / 20);
          const rw = 16 + i * 3.5 + Math.sin(t * 2 + i) * 9;
          const rx = moonX - rw / 2 + Math.sin(t * 1.4 + i * 0.7) * 7;
          ctx.fillStyle = `rgba(252, 218, 168, ${Math.max(0.03, 0.22 - i * 0.008)})`;
          ctx.fillRect(rx, ry, rw, 1.8);
        }

        const waveColors = [
          'rgba(24, 58, 84, 0.45)',
          'rgba(18, 45, 68, 0.55)',
          'rgba(12, 32, 52, 0.68)',
          'rgba(8, 22, 36, 0.85)',
        ];
        waveColors.forEach((col, idx) => {
          ctx.fillStyle = col;
          ctx.beginPath();
          const baseY = height * (0.58 + idx * 0.1);
          ctx.moveTo(0, height);
          for (let x = 0; x <= width; x += 18) {
            const y =
              baseY +
              Math.sin(x * (0.006 + idx * 0.0018) + t * (0.9 + idx * 0.25) + idx) * (6 + idx * 2.2);
            ctx.lineTo(x, y);
          }
          ctx.lineTo(width, height);
          ctx.closePath();
          ctx.fill();
        });
      } else if (scene === 'sun') {
        const sky = ctx.createLinearGradient(0, 0, 0, height);
        sky.addColorStop(0, '#2a1c2e');
        sky.addColorStop(0.38, '#6b3842');
        sky.addColorStop(0.72, '#c86d48');
        sky.addColorStop(1, '#331c18');
        ctx.fillStyle = sky;
        ctx.fillRect(0, 0, width, height);

        const sunX = width * 0.5;
        const sunY = height * 0.48;
        const pulse = 1 + Math.sin(t * 0.8) * 0.04;
        const corona = ctx.createRadialGradient(sunX, sunY, 16, sunX, sunY, 230 * pulse);
        corona.addColorStop(0, 'rgba(255, 240, 200, 0.92)');
        corona.addColorStop(0.18, 'rgba(255, 198, 122, 0.55)');
        corona.addColorStop(0.55, 'rgba(240, 128, 72, 0.18)');
        corona.addColorStop(1, 'rgba(0,0,0,0)');
        ctx.fillStyle = corona;
        ctx.beginPath();
        ctx.arc(sunX, sunY, 230 * pulse, 0, Math.PI * 2);
        ctx.fill();

        for (let i = 0; i < 6; i++) {
          const cx = ((i * 210 + t * (10 + (i % 3) * 4)) % (width + 260)) - 130;
          const cy = height * (0.22 + (i % 4) * 0.14);
          const cg = ctx.createRadialGradient(cx, cy, 8, cx, cy, 90);
          cg.addColorStop(0, 'rgba(255, 214, 176, 0.14)');
          cg.addColorStop(1, 'rgba(0,0,0,0)');
          ctx.fillStyle = cg;
          ctx.beginPath();
          ctx.ellipse(cx, cy, 110, 28, 0, 0, Math.PI * 2);
          ctx.fill();
        }

        ctx.fillStyle = 'rgba(34, 18, 18, 0.82)';
        ctx.beginPath();
        ctx.moveTo(0, height);
        for (let x = 0; x <= width; x += 20) {
          const y = height * 0.78 + Math.sin(x * 0.006) * 18 + Math.cos(x * 0.013) * 9;
          ctx.lineTo(x, y);
        }
        ctx.lineTo(width, height);
        ctx.closePath();
        ctx.fill();
      } else if (scene === 'forest') {
        const sky = ctx.createLinearGradient(0, 0, 0, height);
        sky.addColorStop(0, '#0c1816');
        sky.addColorStop(0.55, '#172b26');
        sky.addColorStop(1, '#0d1915');
        ctx.fillStyle = sky;
        ctx.fillRect(0, 0, width, height);

        const mist = ctx.createRadialGradient(width * 0.5, height * 0.65, 16, width * 0.5, height * 0.65, width * 0.6);
        mist.addColorStop(0, 'rgba(130, 185, 165, 0.12)');
        mist.addColorStop(1, 'rgba(0,0,0,0)');
        ctx.fillStyle = mist;
        ctx.fillRect(0, 0, width, height);

        const layers = [
          { y: 0.66, step: 28, h: 65, col: '#11221e' },
          { y: 0.75, step: 38, h: 85, col: '#0c1a16' },
          { y: 0.86, step: 50, h: 105, col: '#07110e' },
        ];
        layers.forEach((l, li) => {
          ctx.fillStyle = l.col;
          const base = height * l.y;
          ctx.fillRect(0, base, width, height - base);
          for (let x = -l.step; x < width + l.step; x += l.step) {
            const jitter = Math.sin(x * 0.24 + li * 3) * 12;
            const peakY = base - l.h - jitter;
            ctx.beginPath();
            ctx.moveTo(x, peakY);
            ctx.lineTo(x - l.step * 0.65, base + 10);
            ctx.lineTo(x + l.step * 0.65, base + 10);
            ctx.closePath();
            ctx.fill();
          }
        });

        for (let i = 0; i < 28; i++) {
          const p = particles[i];
          if (!p) continue;
          p.x += Math.sin(t * 0.7 + p.phase) * 0.32 * stepScale;
          p.y += Math.cos(t * 0.5 + p.phase * 1.3) * 0.24 * stepScale;
          if (p.x < 0) p.x = width;
          if (p.x > width) p.x = 0;
          if (p.y < height * 0.25) p.y = height * 0.92;
          if (p.y > height) p.y = height * 0.4;
          const glowA = 0.2 + 0.8 * Math.abs(Math.sin(t * 1.6 + p.phase));
          ctx.fillStyle = `rgba(218, 245, 148, ${glowA * 0.65})`;
          ctx.beginPath();
          ctx.arc(p.x, p.y, 2.2, 0, Math.PI * 2);
          ctx.fill();
        }
      } else if (scene === 'storm') {
        if (lightningFlash > 0.01) {
          lightningFlash *= Math.pow(0.88, stepScale);
        } else if (Math.random() < 0.0025 * stepScale) {
          lightningFlash = 0.42 + Math.random() * 0.28;
        }

        const sky = ctx.createLinearGradient(0, 0, 0, height);
        sky.addColorStop(0, '#090d14');
        sky.addColorStop(0.55, '#141c29');
        sky.addColorStop(1, '#10141c');
        ctx.fillStyle = sky;
        ctx.fillRect(0, 0, width, height);

        if (lightningFlash > 0.02) {
          ctx.fillStyle = `rgba(195, 220, 255, ${lightningFlash * 0.35})`;
          ctx.fillRect(0, 0, width, height);
        }

        for (let i = 0; i < 6; i++) {
          const cx = ((i * 200 + t * 22) % (width + 300)) - 150;
          const cy = height * (0.1 + (i % 3) * 0.11);
          const cg = ctx.createRadialGradient(cx, cy, 14, cx, cy, 130);
          cg.addColorStop(0, `rgba(38, 48, 66, ${0.42 + lightningFlash * 0.3})`);
          cg.addColorStop(1, 'rgba(0,0,0,0)');
          ctx.fillStyle = cg;
          ctx.beginPath();
          ctx.ellipse(cx, cy, 150, 50, 0, 0, Math.PI * 2);
          ctx.fill();
        }

        ctx.strokeStyle = `rgba(190, 214, 238, ${0.32 + lightningFlash * 0.3})`;
        ctx.lineWidth = 1.0;
        ctx.beginPath();
        for (const p of particles) {
          p.x -= 2.8 * stepScale;
          p.y += (9.0 + p.r * 2.0) * stepScale;
          if (p.y > height + 20) {
            p.y = -20;
            p.x = Math.random() * (width + 180);
          }
          if (p.x < -20) p.x = width + 20;
          ctx.moveTo(p.x, p.y);
          ctx.lineTo(p.x + 5.5, p.y - 16 - p.r * 2.5);
        }
        ctx.stroke();
      } else if (scene === 'rainy-window') {
        const grad = ctx.createLinearGradient(0, 0, 0, height);
        grad.addColorStop(0, '#0d131a');
        grad.addColorStop(0.55, '#18212c');
        grad.addColorStop(1, '#1d181a');
        ctx.fillStyle = grad;
        ctx.fillRect(0, 0, width, height);

        for (let i = 0; i < 8; i++) {
          const bx = (i * 157) % width;
          const by = height * 0.62 + Math.sin(t * 0.4 + i) * 12;
          const br = 26 + (i % 4) * 12;
          const g = ctx.createRadialGradient(bx, by, 2, bx, by, br);
          g.addColorStop(0, i % 2 === 0 ? 'rgba(240, 168, 104, 0.18)' : 'rgba(126, 196, 207, 0.14)');
          g.addColorStop(1, 'rgba(0,0,0,0)');
          ctx.fillStyle = g;
          ctx.beginPath();
          ctx.arc(bx, by, br, 0, Math.PI * 2);
          ctx.fill();
        }

        ctx.strokeStyle = 'rgba(200, 224, 240, 0.24)';
        ctx.lineWidth = 0.9;
        ctx.beginPath();
        for (const p of particles) {
          p.x -= 0.9 * stepScale;
          p.y += (4.5 + p.r * 1.5) * stepScale;
          if (p.y > height + 15) {
            p.y = -15;
            p.x = Math.random() * (width + 80);
          }
          if (p.x < -15) p.x = width + 15;
          ctx.moveTo(p.x, p.y);
          ctx.lineTo(p.x + 2.2, p.y - 10 - p.r * 2);
        }
        ctx.stroke();
      } else if (scene === 'starfield') {
        const grad = ctx.createLinearGradient(0, 0, 0, height);
        grad.addColorStop(0, '#0b0c16');
        grad.addColorStop(0.6, '#151424');
        grad.addColorStop(1, '#21181c');
        ctx.fillStyle = grad;
        ctx.fillRect(0, 0, width, height);

        for (const p of particles) {
          const twinkle = 0.35 + 0.65 * Math.abs(Math.sin(t * 0.9 + p.phase));
          ctx.fillStyle = `rgba(255, 236, 214, ${p.alpha * twinkle})`;
          ctx.beginPath();
          ctx.arc(p.x, p.y, p.r * 0.75, 0, Math.PI * 2);
          ctx.fill();
        }
      } else if (scene === 'warm-library') {
        const grad = ctx.createRadialGradient(
          width * 0.5,
          height * 0.38,
          24,
          width * 0.5,
          height * 0.5,
          Math.max(width, height) * 0.8,
        );
        grad.addColorStop(0, '#3d281c');
        grad.addColorStop(0.5, '#221713');
        grad.addColorStop(1, '#120d0c');
        ctx.fillStyle = grad;
        ctx.fillRect(0, 0, width, height);

        for (const p of particles) {
          p.x += Math.sin(t * 0.5 + p.phase) * 0.18 * stepScale;
          p.y -= (0.14 + p.r * 0.05) * stepScale;
          if (p.y < -10) {
            p.y = height + 10;
            p.x = Math.random() * width;
          }
          ctx.fillStyle = `rgba(246, 198, 138, ${p.alpha * 0.5})`;
          ctx.beginPath();
          ctx.arc(p.x, p.y, p.r * 0.9, 0, Math.PI * 2);
          ctx.fill();
        }
      } else {
        // lofi-night
        const grad = ctx.createLinearGradient(0, 0, 0, height);
        grad.addColorStop(0, '#14111b');
        grad.addColorStop(0.52, '#241a24');
        grad.addColorStop(1, '#2f1e1a');
        ctx.fillStyle = grad;
        ctx.fillRect(0, 0, width, height);

        const moonX = width * 0.78;
        const moonY = height * 0.22;
        const halo = ctx.createRadialGradient(moonX, moonY, 8, moonX, moonY, 150);
        halo.addColorStop(0, 'rgba(248, 196, 134, 0.32)');
        halo.addColorStop(0.45, 'rgba(240, 148, 96, 0.10)');
        halo.addColorStop(1, 'rgba(0, 0, 0, 0)');
        ctx.fillStyle = halo;
        ctx.beginPath();
        ctx.arc(moonX, moonY, 150, 0, Math.PI * 2);
        ctx.fill();

        for (let i = 0; i < 24; i++) {
          const p = particles[i];
          if (!p) continue;
          p.x += Math.sin(t * 0.35 + p.phase) * 0.16 * stepScale;
          p.y -= (0.16 + (i % 3) * 0.06) * stepScale;
          if (p.y < -20) {
            p.y = height + 20;
            p.x = Math.random() * width;
          }
          const radius = 5 + (i % 4) * 4;
          ctx.fillStyle = `hsla(${p.hue}, 82%, 72%, ${p.alpha * 0.22})`;
          ctx.beginPath();
          ctx.arc(p.x, p.y, radius, 0, Math.PI * 2);
          ctx.fill();
        }
      }
    }

    rafId = requestAnimationFrame(draw);
    return () => {
      cancelAnimationFrame(rafId);
      window.removeEventListener('resize', resize);
    };
  });
</script>

<div
  class="bg-root"
  style={store.config.background_blur > 0 ? `filter: blur(${store.config.background_blur}px);` : ''}
>
  <canvas
    bind:this={canvasEl}
    class="bg-canvas"
    style="display: {customBg && !mediaError ? 'none' : 'block'};"
  ></canvas>

  {#if customBg}
    {#if customBg.kind === 'video'}
      <!-- Frozen last-frame fallback canvas behind video so a seek never flashes black -->
      <canvas bind:this={posterCanvasEl} class="bg-poster"></canvas>
    {/if}

    {#key customBg.path}
      {#if customBg.kind === 'video'}
        <video
          bind:this={videoEl}
          class="bg-media"
          src={toAssetUrl(customBg.path)}
          autoplay
          muted
          playsinline
          preload="auto"
          onloadedmetadata={applyVideoSpeed}
          onloadeddata={() => {
            applyVideoSpeed();
            capturePosterFrame();
          }}
          onplaying={applyVideoSpeed}
          onseeked={handleVideoSeeked}
          onended={handleVideoEnded}
          onerror={() => (mediaError = `Failed to load video (${customBg.name}).`)}
        ></video>
      {:else}
        <img
          class="bg-media"
          src={toAssetUrl(customBg.path)}
          alt={customBg.name}
          onerror={() => (mediaError = `Failed to load image (${customBg.name}).`)}
        />
      {/if}
    {/key}
  {/if}
</div>

{#if mediaError}
  <div class="media-error-pill">{mediaError}</div>
{/if}

<div class="bg-dim" style="background: rgba(10, 8, 7, {store.config.background_dim});"></div>

<style>
  .bg-root {
    position: fixed;
    inset: 0;
    z-index: 0;
    pointer-events: none;
    overflow: hidden;
  }

  .bg-canvas,
  .bg-poster,
  .bg-media {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
    display: block;
    transform: translateZ(0);
  }

  .bg-poster {
    z-index: 0;
  }

  .bg-media {
    z-index: 1;
  }

  .bg-dim {
    position: fixed;
    inset: 0;
    z-index: 1;
    pointer-events: none;
    transition: background 0.2s ease;
  }

  .media-error-pill {
    position: fixed;
    top: 62px;
    left: 50%;
    transform: translateX(-50%);
    z-index: 30;
    padding: 6px 14px;
    border-radius: 999px;
    background: rgba(224, 108, 117, 0.24);
    border: 1px solid rgba(224, 108, 117, 0.5);
    color: #ffd4d8;
    font-size: 0.78rem;
  }
</style>
