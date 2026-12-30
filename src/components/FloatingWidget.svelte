<script lang="ts">
  import type { Snippet } from 'svelte';
  import { X, GripHorizontal } from 'lucide-svelte';
  import { store } from '../lib/stores.svelte';

  let {
    id,
    title,
    defaultX = 32,
    defaultY = 32,
    width = 340,
    minWidth = 300,
    minHeight = 160,
    onClose,
    children,
  }: {
    id: string;
    title: string;
    defaultX?: number;
    defaultY?: number;
    width?: number;
    minWidth?: number;
    minHeight?: number;
    onClose?: () => void;
    children: Snippet;
  } = $props();

  let sectionEl = $state<HTMLElement | null>(null);
  let headerEl = $state<HTMLElement | null>(null);
  let contentEl = $state<HTMLElement | null>(null);
  let dragging = $state(false);
  let resizing = $state<'se' | 'e' | 's' | null>(null);

  let liveX = $state<number | null>(null);
  let liveY = $state<number | null>(null);
  let liveW = $state<number | null>(null);
  let liveH = $state<number | null>(null);

  let dragOffsetX = 0;
  let dragOffsetY = 0;
  let resizeStartX = 0;
  let resizeStartY = 0;
  let resizeStartW = 0;
  let resizeStartH = 0;
  let resizeMinW = 300;
  let resizeMinH = 160;
  let pendingRaf = 0;
  let latestEvent: PointerEvent | null = null;

  function measureContentMin(): { minW: number; minH: number } {
    const headerH = headerEl ? headerEl.offsetHeight : 42;
    // 28px = 14px top + 14px bottom padding of .widget-body, +2px borders
    const contentH = contentEl ? contentEl.scrollHeight + 30 : 120;
    const contentW = contentEl ? contentEl.scrollWidth + 30 : minWidth;

    const maxReasonableH = Math.max(minHeight, window.innerHeight - 110);
    const maxReasonableW = Math.max(minWidth, window.innerWidth - 24);

    return {
      minW: Math.min(maxReasonableW, Math.max(minWidth, Math.ceil(contentW))),
      minH: Math.min(maxReasonableH, Math.max(minHeight, Math.ceil(headerH + contentH))),
    };
  }

  let currentWidth = $derived.by(() => {
    if (liveW !== null) return liveW;
    const saved = store.config.widget_sizes?.[id];
    const w = saved ? saved.width : width;
    return Math.max(minWidth, Math.min(w, window.innerWidth - 24));
  });

  let currentHeight = $derived.by(() => {
    if (liveH !== null) return liveH > 0 ? liveH : null;
    const saved = store.config.widget_sizes?.[id];
    if (!saved || saved.height <= 0) return null;
    return Math.max(minHeight, Math.min(saved.height, window.innerHeight - 104));
  });

  let pos = $derived.by(() => {
    if (liveX !== null && liveY !== null) {
      return { x: liveX, y: liveY };
    }
    const saved = store.config.widget_positions[id];
    const x = saved ? saved.x : defaultX;
    const y = saved ? saved.y : defaultY;
    const maxX = Math.max(12, window.innerWidth - currentWidth - 12);
    const maxY = Math.max(12, window.innerHeight - 140);
    return {
      x: Math.max(12, Math.min(x, maxX)),
      y: Math.max(12, Math.min(y, maxY)),
    };
  });

  function onPointerDown(e: PointerEvent) {
    if ((e.target as HTMLElement | null)?.closest('button')) return;
    dragging = true;
    liveX = pos.x;
    liveY = pos.y;
    dragOffsetX = e.clientX - pos.x;
    dragOffsetY = e.clientY - pos.y;
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
  }

  function onPointerMove(e: PointerEvent) {
    if (!dragging) return;
    latestEvent = e;
    if (pendingRaf) return;
    pendingRaf = requestAnimationFrame(() => {
      pendingRaf = 0;
      if (!latestEvent || !dragging) return;
      liveX = Math.max(
        12,
        Math.min(latestEvent.clientX - dragOffsetX, window.innerWidth - currentWidth - 12),
      );
      liveY = Math.max(12, Math.min(latestEvent.clientY - dragOffsetY, window.innerHeight - 100));
    });
  }

  function onPointerUp() {
    if (!dragging) return;
    dragging = false;
    if (pendingRaf) {
      cancelAnimationFrame(pendingRaf);
      pendingRaf = 0;
    }
    if (liveX !== null && liveY !== null) {
      store.setWidgetPosition(id, Math.round(liveX), Math.round(liveY));
    }
    liveX = null;
    liveY = null;
  }

  function startResize(dir: 'se' | 'e' | 's', e: PointerEvent) {
    e.stopPropagation();
    resizing = dir;
    resizeStartX = e.clientX;
    resizeStartY = e.clientY;
    const rect = sectionEl?.getBoundingClientRect();
    const bounds = measureContentMin();
    resizeMinW = bounds.minW;
    resizeMinH = bounds.minH;
    resizeStartW = Math.max(resizeMinW, rect ? rect.width : currentWidth);
    resizeStartH = Math.max(resizeMinH, rect ? rect.height : (currentHeight ?? resizeMinH));
    liveW = Math.round(resizeStartW);
    liveH = dir === 'e' ? (currentHeight ?? 0) : Math.round(resizeStartH);
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
  }

  function moveResize(e: PointerEvent) {
    if (!resizing) return;
    latestEvent = e;
    if (pendingRaf) return;
    pendingRaf = requestAnimationFrame(() => {
      pendingRaf = 0;
      if (!latestEvent || !resizing) return;

      // Re-measure live content minimum in case wrapping changed height as width changed
      const liveBounds = measureContentMin();
      const effMinW = Math.max(minWidth, liveBounds.minW);
      const effMinH = Math.max(minHeight, liveBounds.minH);

      const maxW = Math.max(effMinW, window.innerWidth - pos.x - 12);
      const maxH = Math.max(effMinH, window.innerHeight - pos.y - 84);

      if (resizing === 'se' || resizing === 'e') {
        liveW = Math.round(
          Math.max(effMinW, Math.min(maxW, resizeStartW + (latestEvent.clientX - resizeStartX))),
        );
      }
      if (resizing === 'se' || resizing === 's') {
        liveH = Math.round(
          Math.max(effMinH, Math.min(maxH, resizeStartH + (latestEvent.clientY - resizeStartY))),
        );
      } else if (liveH && liveH > 0 && liveH < effMinH) {
        liveH = effMinH;
      }
    });
  }

  function endResize() {
    if (!resizing) return;
    resizing = null;
    if (pendingRaf) {
      cancelAnimationFrame(pendingRaf);
      pendingRaf = 0;
    }
    if (liveW !== null) {
      store.setWidgetSize(id, liveW, liveH ?? 0);
    }
    liveW = null;
    liveH = null;
  }
</script>

<section
  bind:this={sectionEl}
  class="floating-widget glass-panel"
  class:dragging={dragging || resizing !== null}
  style="transform: translate3d({pos.x}px, {pos.y}px, 0); width: {currentWidth}px;{currentHeight ? ` min-height: ${currentHeight}px;` : ''}"
>
  <header
    bind:this={headerEl}
    class="widget-header"
    role="button"
    tabindex="-1"
    onpointerdown={onPointerDown}
    onpointermove={onPointerMove}
    onpointerup={onPointerUp}
  >
    <div class="widget-title">
      <GripHorizontal size={14} class="grip" />
      <span>{title}</span>
    </div>
    {#if onClose}
      <button
        type="button"
        class="close-btn"
        onpointerdown={(e) => e.stopPropagation()}
        onclick={(e) => {
          e.stopPropagation();
          onClose?.();
        }}
        title="Hide"
      >
        <X size={15} />
      </button>
    {/if}
  </header>

  <div class="widget-body">
    <div bind:this={contentEl} class="widget-content">
      {@render children()}
    </div>
  </div>

  <!-- Resize Handles -->
  <div
    class="resize-edge resize-e"
    role="presentation"
    onpointerdown={(e) => startResize('e', e)}
    onpointermove={moveResize}
    onpointerup={endResize}
  ></div>
  <div
    class="resize-edge resize-s"
    role="presentation"
    onpointerdown={(e) => startResize('s', e)}
    onpointermove={moveResize}
    onpointerup={endResize}
  ></div>
  <div
    class="resize-corner"
    role="presentation"
    title="Drag to resize · Double-click to reset size"
    onpointerdown={(e) => startResize('se', e)}
    onpointermove={moveResize}
    onpointerup={endResize}
    ondblclick={() => store.resetWidgetSize(id)}
  ></div>
</section>

<style>
  .floating-widget {
    position: fixed;
    top: 0;
    left: 0;
    z-index: 10;
    display: flex;
    flex-direction: column;
    max-height: calc(100vh - 104px);
    will-change: transform;
    contain: layout style;
  }

  .floating-widget.dragging {
    z-index: 25;
    border-color: var(--accent);
    box-shadow: 0 20px 50px rgba(0, 0, 0, 0.58);
    backdrop-filter: blur(10px);
    -webkit-backdrop-filter: blur(10px);
  }

  .widget-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 10px 14px;
    border-bottom: 1px solid rgba(248, 212, 168, 0.09);
    cursor: grab;
    touch-action: none;
    flex-shrink: 0;
  }

  .widget-header:active {
    cursor: grabbing;
  }

  .widget-title {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 0.82rem;
    font-weight: 600;
    letter-spacing: 0.04em;
    text-transform: uppercase;
    color: var(--text-secondary);
  }

  .close-btn {
    width: 24px;
    height: 24px;
    border-radius: 6px;
    display: grid;
    place-items: center;
    color: var(--text-muted);
    transition: background 0.15s, color 0.15s;
  }

  .close-btn:hover {
    background: rgba(255, 255, 255, 0.09);
    color: var(--text-primary);
  }

  .widget-body {
    flex: 1;
    min-height: 0;
    padding: 14px;
    overflow-y: auto;
  }

  .widget-content {
    width: 100%;
  }

  .resize-edge {
    position: absolute;
    touch-action: none;
    z-index: 15;
  }

  .resize-e {
    top: 12px;
    right: -3px;
    bottom: 14px;
    width: 7px;
    cursor: ew-resize;
  }

  .resize-s {
    left: 12px;
    right: 14px;
    bottom: -3px;
    height: 7px;
    cursor: ns-resize;
  }

  .resize-corner {
    position: absolute;
    right: 2px;
    bottom: 2px;
    width: 16px;
    height: 16px;
    cursor: nwse-resize;
    touch-action: none;
    z-index: 16;
    border-bottom-right-radius: var(--radius-lg);
    background: linear-gradient(
      135deg,
      transparent 48%,
      rgba(248, 212, 168, 0.28) 48%,
      rgba(248, 212, 168, 0.28) 58%,
      transparent 58%,
      transparent 72%,
      rgba(248, 212, 168, 0.42) 72%,
      rgba(248, 212, 168, 0.42) 82%,
      transparent 82%
    );
    opacity: 0.55;
    transition: opacity 0.15s ease;
  }

  .resize-corner:hover {
    opacity: 1;
  }
</style>
