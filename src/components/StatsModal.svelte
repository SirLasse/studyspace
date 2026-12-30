<script lang="ts">
  import { save } from '@tauri-apps/plugin-dialog';
  import { X, Flame, Download, Trophy, Clock } from 'lucide-svelte';
  import { exportData } from '../lib/api';
  import { store, formatDurationHuman } from '../lib/stores.svelte';

  let exportStatus = $state('');

  let dailyGoalPct = $derived.by(() => {
    const today = store.stats?.today_seconds ?? 0;
    const goal = Math.max(1, store.config.daily_goal_minutes * 60);
    return Math.min(100, Math.round((today / goal) * 100));
  });

  let maxDailySec = $derived.by(() => {
    const list = store.stats?.daily_series ?? [];
    return Math.max(60, ...list.map((d) => d.seconds));
  });

  let totalBreakdownSec = $derived.by(() => {
    const list = store.stats?.subject_breakdown ?? [];
    return Math.max(1, list.reduce((acc, s) => acc + s.seconds, 0));
  });

  const monthLabels = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'];

  let heatmapLeadingEmpty = $derived.by(() => {
    const first = store.stats?.heatmap[0]?.date;
    if (!first) return 0;
    const d = new Date(`${first}T00:00:00`);
    // Monday = 0 .. Sunday = 6
    return (d.getDay() + 6) % 7;
  });

  function heatLevel(seconds: number): number {
    const mins = seconds / 60;
    if (mins <= 0) return 0;
    if (mins < 30) return 1;
    if (mins < 60) return 2;
    if (mins < 120) return 3;
    return 4;
  }

  async function doExport(format: 'json' | 'csv') {
    try {
      const target = await save({
        title: `Export StudySpace data as ${format.toUpperCase()}`,
        defaultPath: `studyspace-export.${format}`,
        filters: [{ name: format.toUpperCase(), extensions: [format] }],
      });
      if (target) {
        await exportData(format, target);
        exportStatus = `Exported to ${target}`;
        setTimeout(() => (exportStatus = ''), 4000);
      }
    } catch (err) {
      exportStatus = `Export failed: ${String(err)}`;
    }
  }
</script>

<svelte:window onkeydown={(e) => e.key === 'Escape' && (store.showStatsModal = false)} />

<div class="modal-backdrop" role="presentation" onclick={() => (store.showStatsModal = false)}>
  <div
    class="modal glass-panel"
    role="dialog"
    aria-modal="true"
    tabindex="-1"
    onclick={(e) => e.stopPropagation()}
    onkeydown={(e) => e.stopPropagation()}
  >
    <header class="modal-header">
      <h2>Statistics & Progress</h2>
      <div class="header-actions">
        <button class="glass-btn small" onclick={() => doExport('csv')}>
          <Download size={14} /> CSV
        </button>
        <button class="glass-btn small" onclick={() => doExport('json')}>
          <Download size={14} /> JSON
        </button>
        <button class="close-btn" onclick={() => (store.showStatsModal = false)}>
          <X size={18} />
        </button>
      </div>
    </header>

    {#if exportStatus}
      <div class="status-banner">{exportStatus}</div>
    {/if}

    {#if store.stats}
      <!-- Top KPIs -->
      <div class="kpi-grid">
        <div class="kpi-card">
          <div class="kpi-label"><Clock size={14} /> Today</div>
          <div class="kpi-value">{formatDurationHuman(store.stats.today_seconds)}</div>
          <div class="goal-bar">
            <div class="goal-fill" style="width: {dailyGoalPct}%;"></div>
          </div>
          <div class="kpi-sub">{dailyGoalPct}% of daily goal ({store.config.daily_goal_minutes}m)</div>
        </div>

        <div class="kpi-card">
          <div class="kpi-label">This Week</div>
          <div class="kpi-value">{formatDurationHuman(store.stats.week_seconds)}</div>
          <div class="kpi-sub">Month: {formatDurationHuman(store.stats.month_seconds)}</div>
        </div>

        <div class="kpi-card">
          <div class="kpi-label"><Flame size={14} color="var(--accent)" /> Streak</div>
          <div class="kpi-value">{store.stats.current_streak_days} days</div>
          <div class="kpi-sub">Best: {store.stats.longest_streak_days} days</div>
        </div>

        <div class="kpi-card">
          <div class="kpi-label"><Trophy size={14} color="var(--accent)" /> Total</div>
          <div class="kpi-value">{formatDurationHuman(store.stats.total_seconds)}</div>
          <div class="kpi-sub">{store.stats.sessions_count} sessions</div>
        </div>
      </div>

      <!-- 14-day Bar Chart -->
      <div class="block">
        <h3>Last 14 Days</h3>
        <div class="bar-chart">
          {#each store.stats.daily_series as d}
            <div class="bar-col" title="{d.date}: {formatDurationHuman(d.seconds)}">
              <div class="bar-track">
                <div
                  class="bar-fill"
                  style="height: {Math.max(4, Math.round((d.seconds / maxDailySec) * 100))}%; opacity: {d.seconds > 0 ? 1 : 0.15};"
                ></div>
              </div>
              <span class="bar-label">{d.date.slice(8)}</span>
            </div>
          {/each}
        </div>
      </div>

      <!-- Subject Breakdown -->
      <div class="block">
        <div class="block-header">
          <h3>Breakdown by Subject</h3>
          <div class="range-pills">
            {#each [['day', 'Day'], ['week', 'Week'], ['month', 'Month'], ['all', 'All']] as [r, label]}
              <button
                class:active={store.statsRange === r}
                onclick={() => store.setStatsRange(r as 'day' | 'week' | 'month' | 'all')}
              >
                {label}
              </button>
            {/each}
          </div>
        </div>

        {#if store.stats.subject_breakdown.length === 0}
          <p class="empty-hint">No sessions recorded in this period yet.</p>
        {:else}
          <div class="subject-bars">
            {#each store.stats.subject_breakdown as sb}
              {@const pct = Math.round((sb.seconds / totalBreakdownSec) * 100)}
              <div class="sb-row">
                <div class="sb-head">
                  <span class="sb-name">
                    <span class="dot" style="background: {sb.color};"></span>
                    {sb.subject_name}
                  </span>
                  <span class="sb-val">{formatDurationHuman(sb.seconds)} ({pct}%)</span>
                </div>
                <div class="sb-track">
                  <div class="sb-fill" style="width: {pct}%; background: {sb.color};"></div>
                </div>
              </div>
            {/each}
          </div>
        {/if}
      </div>

      <!-- Full Current-Year Heatmap -->
      <div class="block">
        <div class="block-header">
          <h3>Activity Heatmap ({store.stats.heatmap_year})</h3>
          <div class="heat-legend">
            <span>Less</span>
            <span class="heat-cell lvl-0"></span>
            <span class="heat-cell lvl-1"></span>
            <span class="heat-cell lvl-2"></span>
            <span class="heat-cell lvl-3"></span>
            <span class="heat-cell lvl-4"></span>
            <span>More</span>
          </div>
        </div>
        <div class="heatmap-scroll">
          <div class="month-row">
            {#each monthLabels as m}
              <span>{m}</span>
            {/each}
          </div>
          <div class="heatmap">
            {#each Array(heatmapLeadingEmpty) as _}
              <div class="heat-cell empty"></div>
            {/each}
            {#each store.stats.heatmap as cell}
              <div
                class="heat-cell lvl-{heatLevel(cell.seconds)}"
                title="{cell.date}: {formatDurationHuman(cell.seconds)}"
              ></div>
            {/each}
          </div>
        </div>
      </div>
    {/if}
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
    width: min(820px, 100%);
    max-height: 88vh;
    overflow-y: auto;
    padding: 20px 24px;
    display: flex;
    flex-direction: column;
    gap: 18px;
    background: var(--glass-bg-strong);
  }

  .modal-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }

  .modal-header h2 {
    font-size: 1.15rem;
    font-weight: 600;
  }

  .header-actions {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .small {
    padding: 5px 10px;
    font-size: 0.78rem;
  }

  .close-btn {
    padding: 6px;
    border-radius: 8px;
    color: var(--text-secondary);
  }

  .close-btn:hover {
    background: rgba(255, 255, 255, 0.1);
  }

  .status-banner {
    padding: 8px 12px;
    border-radius: 8px;
    background: rgba(140, 192, 132, 0.18);
    color: var(--success);
    font-size: 0.8rem;
  }

  .kpi-grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(160px, 1fr));
    gap: 10px;
  }

  .kpi-card {
    padding: 12px 14px;
    border-radius: 12px;
    background: rgba(255, 255, 255, 0.04);
    border: 1px solid rgba(248, 212, 168, 0.09);
  }

  .kpi-label {
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 0.75rem;
    color: var(--text-secondary);
  }

  .kpi-value {
    font-family: var(--font-mono);
    font-size: 1.35rem;
    font-weight: 600;
    margin-top: 4px;
  }

  .kpi-sub {
    font-size: 0.72rem;
    color: var(--text-muted);
    margin-top: 4px;
  }

  .goal-bar {
    height: 5px;
    border-radius: 999px;
    background: rgba(248, 212, 168, 0.14);
    margin-top: 6px;
    overflow: hidden;
  }

  .goal-fill {
    height: 100%;
    background: var(--accent);
    border-radius: 999px;
  }

  .block {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .block h3 {
    font-size: 0.85rem;
    font-weight: 600;
    color: var(--text-secondary);
  }

  .block-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }

  .range-pills {
    display: flex;
    gap: 4px;
  }

  .range-pills button {
    padding: 4px 9px;
    border-radius: 999px;
    font-size: 0.73rem;
    color: var(--text-secondary);
    background: rgba(255, 255, 255, 0.05);
  }

  .range-pills button.active {
    background: var(--accent-soft);
    color: var(--accent-strong);
  }

  .bar-chart {
    display: grid;
    grid-template-columns: repeat(14, 1fr);
    gap: 6px;
    height: 108px;
    align-items: end;
  }

  .bar-col {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 4px;
    height: 100%;
  }

  .bar-track {
    flex: 1;
    width: 100%;
    display: flex;
    align-items: flex-end;
    background: rgba(255, 255, 255, 0.03);
    border-radius: 6px;
    overflow: hidden;
  }

  .bar-fill {
    width: 100%;
    background: var(--accent);
    border-radius: 6px 6px 0 0;
  }

  .bar-label {
    font-size: 0.68rem;
    color: var(--text-muted);
    font-family: var(--font-mono);
  }

  .subject-bars {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .sb-head {
    display: flex;
    justify-content: space-between;
    font-size: 0.8rem;
    margin-bottom: 4px;
  }

  .sb-name {
    display: flex;
    align-items: center;
    gap: 7px;
  }

  .dot {
    width: 9px;
    height: 9px;
    border-radius: 50%;
  }

  .sb-val {
    font-family: var(--font-mono);
    font-size: 0.76rem;
    color: var(--text-secondary);
  }

  .sb-track {
    height: 6px;
    border-radius: 999px;
    background: rgba(255, 255, 255, 0.07);
    overflow: hidden;
  }

  .sb-fill {
    height: 100%;
    border-radius: 999px;
  }

  .heat-legend {
    display: flex;
    align-items: center;
    gap: 4px;
    font-size: 0.7rem;
    color: var(--text-muted);
  }

  .heatmap-scroll {
    overflow-x: auto;
    padding-bottom: 4px;
  }

  .month-row {
    display: grid;
    grid-template-columns: repeat(12, 1fr);
    min-width: 720px;
    font-size: 0.68rem;
    color: var(--text-muted);
    margin-bottom: 5px;
  }

  .heatmap {
    display: grid;
    grid-template-rows: repeat(7, 11px);
    grid-auto-flow: column;
    gap: 3px;
    min-width: 720px;
  }

  .heat-cell {
    width: 11px;
    height: 11px;
    border-radius: 2.5px;
    background: rgba(255, 255, 255, 0.06);
  }

  .heat-cell.empty {
    background: transparent;
  }

  .heat-cell.lvl-1 {
    background: rgba(240, 168, 104, 0.28);
  }

  .heat-cell.lvl-2 {
    background: rgba(240, 168, 104, 0.52);
  }

  .heat-cell.lvl-3 {
    background: rgba(240, 168, 104, 0.78);
  }

  .heat-cell.lvl-4 {
    background: #f6bd84;
  }

  .empty-hint {
    font-size: 0.8rem;
    color: var(--text-muted);
  }
</style>
