import { getCurrentWindow, LogicalSize } from '@tauri-apps/api/window';
import * as api from './api';
import { notifyDesktop, playChime } from './notifications';
import {
  DEFAULT_SHORTCUTS,
  type AppConfig,
  type Goal,
  type MediaItem,
  type NoteItem,
  type PomodoroPhase,
  type ShortcutsConfig,
  type StatsSummary,
  type Subject,
  type TimerMode,
} from './types';

export function eventToShortcut(e: KeyboardEvent): string | null {
  const ignored = ['ControlLeft', 'ControlRight', 'ShiftLeft', 'ShiftRight', 'AltLeft', 'AltRight', 'MetaLeft', 'MetaRight'];
  if (ignored.includes(e.code)) return null;
  const parts: string[] = [];
  if (e.ctrlKey) parts.push('Ctrl');
  if (e.altKey) parts.push('Alt');
  if (e.shiftKey) parts.push('Shift');
  parts.push(e.code);
  return parts.join('+');
}

export function formatShortcutLabel(shortcut: string): string {
  if (!shortcut) return 'Unbound';
  return shortcut
    .split('+')
    .map((part) => {
      if (part.startsWith('Key')) return part.slice(3);
      if (part.startsWith('Digit')) return part.slice(5);
      if (part === 'Comma') return ',';
      if (part === 'Period') return '.';
      if (part === 'Slash') return '/';
      if (part === 'Backquote') return '`';
      return part;
    })
    .join('+');
}

export function formatTime(totalSeconds: number): string {
  const s = Math.max(0, Math.floor(totalSeconds));
  const hrs = Math.floor(s / 3600);
  const mins = Math.floor((s % 3600) / 60);
  const secs = s % 60;
  const mm = String(mins).padStart(2, '0');
  const ss = String(secs).padStart(2, '0');
  return hrs > 0 ? `${hrs}:${mm}:${ss}` : `${mm}:${ss}`;
}

export function formatDurationHuman(totalSeconds: number): string {
  const mins = Math.floor(totalSeconds / 60);
  if (mins < 60) return `${mins}m`;
  const h = Math.floor(mins / 60);
  const m = mins % 60;
  return m > 0 ? `${h}h ${m}m` : `${h}h`;
}

const DEFAULT_CONFIG: AppConfig = {
  pomodoro_minutes: 25,
  short_break_minutes: 5,
  long_break_minutes: 15,
  long_break_interval: 4,
  countdown_minutes: 45,
  auto_start_breaks: false,
  auto_start_focus: false,
  daily_goal_minutes: 120,
  notifications_enabled: true,
  chime_enabled: true,
  chime_volume: 0.7,
  active_scene: 'lofi-night',
  background_dim: 0.28,
  background_blur: 0,
  background_video_speed: 1.0,
  lite_mode: false,
  master_volume: 0.85,
  builtin_sound_volumes: {},
  custom_backgrounds: [],
  custom_audio_tracks: [],
  preferred_mpris_player: null,
  widget_visibility: {
    timer: true,
    goals: true,
    audio: false,
    spotify: true,
    scenes: false,
    quotes: true,
    breathing: false,
    notes: false,
  },
  widget_positions: {},
  widget_sizes: {},
  shortcuts: { ...DEFAULT_SHORTCUTS },
};

class StudyStore {
  config = $state<AppConfig>(structuredClone(DEFAULT_CONFIG));
  subjects = $state<Subject[]>([]);
  goals = $state<Goal[]>([]);
  notes = $state<NoteItem[]>([]);
  stats = $state<StatsSummary | null>(null);
  statsRange = $state<'day' | 'week' | 'month' | 'all'>('week');

  // Timer state
  mode = $state<TimerMode>('pomodoro');
  phase = $state<PomodoroPhase>('focus');
  pomodoroCycle = $state(1);
  running = $state(false);
  remainingSeconds = $state(25 * 60);
  elapsedSeconds = $state(0);
  totalDurationSeconds = $state(25 * 60);
  selectedSubjectId = $state<string | null>(null);
  activeGoalId = $state<string | null>(null);

  // UI state
  miniMode = $state(false);
  showStatsModal = $state(false);
  showSettingsModal = $state(false);
  ready = $state(false);

  private tickHandle: number | null = null;
  private sessionStartedAt: string | null = null;
  private sessionAccumulatedFocus = 0;
  private saveTimer: number | null = null;

  async init() {
    try {
      await api.initMediaServer();
      const [cfg, subs, gs, ns, st] = await Promise.all([
        api.getConfig(),
        api.listSubjects(),
        api.listGoals(true),
        api.listNotes(),
        api.getStats(this.statsRange),
      ]);
      this.config = {
        ...DEFAULT_CONFIG,
        ...cfg,
        shortcuts: { ...DEFAULT_SHORTCUTS, ...(cfg.shortcuts ?? {}) },
      };
      document.body.classList.toggle('lite-mode', !!this.config.lite_mode);
      this.subjects = subs;
      this.goals = gs;
      this.notes = ns;
      this.stats = st;
      if (subs.length > 0 && !this.selectedSubjectId) {
        this.selectedSubjectId = subs[0].id;
      }
      this.applyTimerDefaults();
    } catch (err) {
      // Browser-only dev preview fallback (outside Tauri runtime)
      if (!('__TAURI_INTERNALS__' in window)) {
        this.subjects = [
          { id: 's1', name: 'Deep Work', color: '#e06c75' },
          { id: 's2', name: 'Coding', color: '#7ec4cf' },
          { id: 's3', name: 'Reading', color: '#c9a0dc' },
          { id: 's4', name: 'General', color: '#f0a868' },
        ];
        this.selectedSubjectId = 's1';
        this.goals = [
          {
            id: 'g1',
            title: 'Finish Chapter 4 notes & summary',
            subject_id: 's3',
            completed: false,
            target_date: '2026-12-30',
            created_at: '2026-12-30T08:00:00Z',
            completed_at: null,
          },
          {
            id: 'g2',
            title: 'Complete two 25-minute deep work blocks',
            subject_id: 's1',
            completed: false,
            target_date: '2026-12-30',
            created_at: '2026-12-30T08:05:00Z',
            completed_at: null,
          },
          {
            id: 'g3',
            title: '5-minute Box Breathing reset',
            subject_id: 's4',
            completed: true,
            target_date: '2026-12-30',
            created_at: '2026-12-30T07:30:00Z',
            completed_at: '2026-12-30T07:45:00Z',
          },
        ];
        this.activeGoalId = 'g2';
        this.stats = {
          today_seconds: 5700,
          week_seconds: 34200,
          month_seconds: 128400,
          total_seconds: 215000,
          sessions_count: 84,
          current_streak_days: 9,
          longest_streak_days: 14,
          subject_breakdown: [],
          daily_series: [],
          heatmap_year: 2026,
          heatmap: [],
        };
        this.remainingSeconds = 18 * 60 + 42;
        this.totalDurationSeconds = 25 * 60;
      } else {
        console.error('Init failed:', err);
      }
    } finally {
      this.ready = true;
    }
  }

  saveConfigDebounced() {
    if (this.saveTimer) window.clearTimeout(this.saveTimer);
    this.saveTimer = window.setTimeout(() => {
      void api.updateConfig($state.snapshot(this.config));
    }, 250);
  }

  updateConfigPatch(patch: Partial<AppConfig>) {
    this.config = { ...this.config, ...patch };
    if ('lite_mode' in patch) {
      document.body.classList.toggle('lite-mode', !!this.config.lite_mode);
    }
    this.saveConfigDebounced();
    if (!this.running) {
      this.applyTimerDefaults();
    }
  }

  updateShortcut(action: keyof ShortcutsConfig, binding: string) {
    this.config.shortcuts = {
      ...DEFAULT_SHORTCUTS,
      ...(this.config.shortcuts ?? {}),
      [action]: binding,
    };
    this.saveConfigDebounced();
  }

  resetShortcuts() {
    this.config.shortcuts = { ...DEFAULT_SHORTCUTS };
    this.saveConfigDebounced();
  }

  toggleWidget(key: string) {
    const current = !!this.config.widget_visibility[key];
    this.config.widget_visibility = {
      ...this.config.widget_visibility,
      [key]: !current,
    };
    this.saveConfigDebounced();
  }

  setWidgetPosition(key: string, x: number, y: number) {
    this.config.widget_positions = {
      ...this.config.widget_positions,
      [key]: { x, y },
    };
    this.saveConfigDebounced();
  }

  setWidgetSize(key: string, width: number, height: number) {
    this.config.widget_sizes = {
      ...(this.config.widget_sizes ?? {}),
      [key]: { width, height },
    };
    this.saveConfigDebounced();
  }

  resetWidgetSize(key: string) {
    if (!this.config.widget_sizes?.[key]) return;
    const next = { ...this.config.widget_sizes };
    delete next[key];
    this.config.widget_sizes = next;
    this.saveConfigDebounced();
  }

  applyTimerDefaults() {
    if (this.mode === 'pomodoro') {
      const mins =
        this.phase === 'focus'
          ? this.config.pomodoro_minutes
          : this.phase === 'short_break'
            ? this.config.short_break_minutes
            : this.config.long_break_minutes;
      this.totalDurationSeconds = Math.max(60, mins * 60);
      this.remainingSeconds = this.totalDurationSeconds;
      this.elapsedSeconds = 0;
    } else if (this.mode === 'countdown') {
      this.totalDurationSeconds = Math.max(60, this.config.countdown_minutes * 60);
      this.remainingSeconds = this.totalDurationSeconds;
      this.elapsedSeconds = 0;
    } else {
      this.totalDurationSeconds = 0;
      this.remainingSeconds = 0;
      this.elapsedSeconds = 0;
    }
  }

  async flushPartialSession() {
    if (this.sessionAccumulatedFocus >= 30 && this.isFocusSession()) {
      await this.commitSession(false);
      this.sessionAccumulatedFocus = 0;
      this.sessionStartedAt = null;
    }
  }

  async setMode(newMode: TimerMode) {
    if (this.running) this.pauseTimer();
    await this.flushPartialSession();
    this.mode = newMode;
    this.phase = 'focus';
    this.sessionAccumulatedFocus = 0;
    this.sessionStartedAt = null;
    this.applyTimerDefaults();
    this.syncTitleAndTray();
  }

  async setPhase(newPhase: PomodoroPhase) {
    if (this.running) this.pauseTimer();
    await this.flushPartialSession();
    this.phase = newPhase;
    this.sessionAccumulatedFocus = 0;
    this.sessionStartedAt = null;
    this.applyTimerDefaults();
    this.syncTitleAndTray();
  }

  setCustomCountdownMinutes(mins: number) {
    const clamped = Math.max(1, Math.min(300, Math.round(mins)));
    this.config.countdown_minutes = clamped;
    this.saveConfigDebounced();
    if (!this.running && this.mode === 'countdown') {
      this.applyTimerDefaults();
    }
  }

  toggleTimer() {
    if (this.running) {
      this.pauseTimer();
    } else {
      this.startTimer();
    }
  }

  private lastTitleText = '';

  syncTitleAndTray() {
    const isActive = this.running || this.elapsedSeconds > 0;
    let title = 'StudySpace';
    let trayText = 'StudySpace';

    if (isActive) {
      const secs = this.mode === 'stopwatch' ? this.elapsedSeconds : this.remainingSeconds;
      const timeStr = formatTime(secs);
      const subName = this.subjects.find((s) => s.id === this.selectedSubjectId)?.name;
      const phaseTag =
        this.mode === 'pomodoro' && this.phase !== 'focus'
          ? 'Break'
          : (subName ?? 'Focus');
      const prefix = this.running ? '' : '⏸ ';
      title = `${prefix}${timeStr} · ${phaseTag} — StudySpace`;
      trayText = `StudySpace · ${prefix}${timeStr} (${phaseTag})`;
    }

    if (title === this.lastTitleText) return;
    this.lastTitleText = title;
    document.title = title;
    try {
      void getCurrentWindow().setTitle(title);
      void api.setTrayTooltip(trayText);
    } catch {
      // Ignore outside Tauri
    }
  }

  startTimer() {
    if (this.running) return;
    this.running = true;
    if (!this.sessionStartedAt) {
      this.sessionStartedAt = new Date().toISOString();
    }
    this.syncTitleAndTray();
    this.tickHandle = window.setInterval(() => {
      this.tick();
    }, 1000);
  }

  pauseTimer() {
    this.running = false;
    if (this.tickHandle !== null) {
      window.clearInterval(this.tickHandle);
      this.tickHandle = null;
    }
    this.syncTitleAndTray();
  }

  async resetTimer(savePartial = false) {
    this.pauseTimer();
    if (savePartial && this.sessionAccumulatedFocus >= 30 && this.isFocusSession()) {
      await this.commitSession(false);
    }
    this.sessionAccumulatedFocus = 0;
    this.sessionStartedAt = null;
    this.applyTimerDefaults();
    this.syncTitleAndTray();
  }

  async finishStopwatch() {
    if (this.mode !== 'stopwatch') return;
    this.pauseTimer();
    if (this.sessionAccumulatedFocus >= 15) {
      await this.commitSession(true);
    }
    this.sessionAccumulatedFocus = 0;
    this.sessionStartedAt = null;
    this.applyTimerDefaults();
    this.syncTitleAndTray();
  }

  private isFocusSession(): boolean {
    return this.mode !== 'pomodoro' || this.phase === 'focus';
  }

  private tick() {
    if (this.mode === 'stopwatch') {
      this.elapsedSeconds += 1;
      this.sessionAccumulatedFocus += 1;
      this.syncTitleAndTray();
      return;
    }

    if (this.remainingSeconds > 0) {
      this.remainingSeconds -= 1;
      this.elapsedSeconds += 1;
      if (this.isFocusSession()) {
        this.sessionAccumulatedFocus += 1;
      }
      this.syncTitleAndTray();
    }

    if (this.remainingSeconds <= 0) {
      void this.handleTimerComplete();
    }
  }

  private async handleTimerComplete() {
    this.pauseTimer();

    if (this.config.chime_enabled) {
      playChime(this.config.chime_volume);
    }

    if (this.mode === 'pomodoro') {
      if (this.phase === 'focus') {
        await this.commitSession(true);
        const isLongBreak = this.pomodoroCycle % this.config.long_break_interval === 0;
        const nextPhase: PomodoroPhase = isLongBreak ? 'long_break' : 'short_break';
        if (this.config.notifications_enabled) {
          void notifyDesktop(
            'Focus block complete!',
            isLongBreak ? 'Time for a long break.' : 'Time for a short break.',
          );
        }
        this.phase = nextPhase;
        this.sessionAccumulatedFocus = 0;
        this.sessionStartedAt = null;
        this.applyTimerDefaults();
        if (this.config.auto_start_breaks) {
          this.startTimer();
        }
      } else {
        if (this.config.notifications_enabled) {
          void notifyDesktop('Break finished', 'Ready for the next focus block?');
        }
        this.pomodoroCycle += 1;
        this.phase = 'focus';
        this.sessionAccumulatedFocus = 0;
        this.sessionStartedAt = null;
        this.applyTimerDefaults();
        if (this.config.auto_start_focus) {
          this.startTimer();
        }
      }
    } else if (this.mode === 'countdown') {
      await this.commitSession(true);
      if (this.config.notifications_enabled) {
        void notifyDesktop('Countdown complete!', 'Your study session has been saved.');
      }
      this.sessionAccumulatedFocus = 0;
      this.sessionStartedAt = null;
      this.applyTimerDefaults();
    }
  }

  private async commitSession(completed: boolean) {
    if (this.sessionAccumulatedFocus < 10) return;
    try {
      await api.logSession({
        mode: this.mode,
        subject_id: this.selectedSubjectId,
        goal_id: this.activeGoalId,
        duration_seconds: this.sessionAccumulatedFocus,
        completed,
        started_at: this.sessionStartedAt ?? new Date().toISOString(),
        ended_at: new Date().toISOString(),
      });
      await this.refreshStats();
    } catch (err) {
      console.error('Failed to log session:', err);
    }
  }

  async refreshStats() {
    try {
      this.stats = await api.getStats(this.statsRange);
    } catch (err) {
      console.error('Failed to refresh stats:', err);
    }
  }

  async setStatsRange(range: 'day' | 'week' | 'month' | 'all') {
    this.statsRange = range;
    await this.refreshStats();
  }

  async addSubject(name: string, color: string) {
    const sub = await api.createSubject(name, color);
    this.subjects = [...this.subjects, sub];
    this.selectedSubjectId = sub.id;
  }

  async removeSubject(id: string) {
    await api.deleteSubject(id);
    this.subjects = this.subjects.filter((s) => s.id !== id);
    if (this.selectedSubjectId === id) {
      this.selectedSubjectId = this.subjects[0]?.id ?? null;
    }
  }

  async addGoal(title: string, subjectId: string | null) {
    const goal = await api.createGoal(title, subjectId);
    this.goals = [...this.goals, goal];
  }

  async toggleGoal(id: string) {
    const updated = await api.toggleGoal(id);
    this.goals = this.goals.map((g) => (g.id === id ? updated : g));
    if (updated.completed && this.activeGoalId === id) {
      this.activeGoalId = null;
    }
  }

  async removeGoal(id: string) {
    await api.deleteGoal(id);
    this.goals = this.goals.filter((g) => g.id !== id);
    if (this.activeGoalId === id) {
      this.activeGoalId = null;
    }
  }

  async addNote(content: string, subjectId: string | null) {
    const note = await api.createNote(content, subjectId);
    this.notes = [note, ...this.notes];
  }

  async removeNote(id: string) {
    await api.deleteNote(id);
    this.notes = this.notes.filter((n) => n.id !== id);
  }

  addCustomBackground(item: MediaItem) {
    const exists = this.config.custom_backgrounds.some((b) => b.path === item.path);
    if (!exists) {
      this.config.custom_backgrounds = [...this.config.custom_backgrounds, item];
    }
    this.config.active_scene = `custom:${item.id}`;
    this.saveConfigDebounced();
  }

  removeCustomBackground(id: string) {
    this.config.custom_backgrounds = this.config.custom_backgrounds.filter((b) => b.id !== id);
    if (this.config.active_scene === `custom:${id}`) {
      this.config.active_scene = 'lofi-night';
    }
    this.saveConfigDebounced();
  }

  addCustomAudioTracks(items: MediaItem[]) {
    const existingPaths = new Set(this.config.custom_audio_tracks.map((t) => t.path));
    const fresh = items.filter((i) => !existingPaths.has(i.path));
    if (fresh.length > 0) {
      this.config.custom_audio_tracks = [...this.config.custom_audio_tracks, ...fresh];
      this.saveConfigDebounced();
    }
  }

  removeCustomAudioTrack(id: string) {
    this.config.custom_audio_tracks = this.config.custom_audio_tracks.filter((t) => t.id !== id);
    this.saveConfigDebounced();
  }

  async toggleMiniMode() {
    this.miniMode = !this.miniMode;
    try {
      const win = getCurrentWindow();
      if (this.miniMode) {
        await win.setAlwaysOnTop(true);
        await win.setSize(new LogicalSize(360, 220));
      } else {
        await win.setAlwaysOnTop(false);
        await win.setSize(new LogicalSize(1280, 800));
      }
    } catch {
      // Ignore outside Tauri
    }
  }

  async toggleFullscreen() {
    try {
      const win = getCurrentWindow();
      const isFs = await win.isFullscreen();
      await win.setFullscreen(!isFs);
    } catch {
      // Ignore outside Tauri
    }
  }
}

export const store = new StudyStore();
