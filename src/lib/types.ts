export interface MediaItem {
  id: string;
  name: string;
  path: string;
  kind: 'image' | 'video' | 'audio';
}

export interface WidgetPos {
  x: number;
  y: number;
}

export interface WidgetSize {
  width: number;
  height: number;
}

export interface ShortcutsConfig {
  toggle_timer: string;
  reset_timer: string;
  toggle_mini: string;
  toggle_fullscreen: string;
  toggle_stats: string;
  toggle_settings: string;
}

export const DEFAULT_SHORTCUTS: ShortcutsConfig = {
  toggle_timer: 'Space',
  reset_timer: 'KeyR',
  toggle_mini: 'KeyM',
  toggle_fullscreen: 'F11',
  toggle_stats: 'KeyS',
  toggle_settings: 'Comma',
};

export interface AppConfig {
  pomodoro_minutes: number;
  short_break_minutes: number;
  long_break_minutes: number;
  long_break_interval: number;
  countdown_minutes: number;
  auto_start_breaks: boolean;
  auto_start_focus: boolean;
  daily_goal_minutes: number;
  notifications_enabled: boolean;
  chime_enabled: boolean;
  chime_volume: number;
  active_scene: string;
  background_dim: number;
  background_blur: number;
  background_video_speed: number;
  lite_mode: boolean;
  master_volume: number;
  builtin_sound_volumes: Record<string, number>;
  custom_backgrounds: MediaItem[];
  custom_audio_tracks: MediaItem[];
  preferred_mpris_player: string | null;
  widget_visibility: Record<string, boolean>;
  widget_positions: Record<string, WidgetPos>;
  widget_sizes: Record<string, WidgetSize>;
  shortcuts: ShortcutsConfig;
}

export interface AppPaths {
  config_path: string;
  db_path: string;
}

export interface Subject {
  id: string;
  name: string;
  color: string;
}

export interface Goal {
  id: string;
  title: string;
  subject_id: string | null;
  completed: boolean;
  target_date: string;
  created_at: string;
  completed_at: string | null;
}

export interface NoteItem {
  id: string;
  content: string;
  subject_id: string | null;
  created_at: string;
}

export interface NewSessionInput {
  mode: 'pomodoro' | 'countdown' | 'stopwatch';
  subject_id: string | null;
  goal_id: string | null;
  duration_seconds: number;
  completed: boolean;
  started_at: string;
  ended_at: string;
}

export interface StudySession {
  id: string;
  mode: string;
  subject_id: string | null;
  subject_name: string | null;
  goal_id: string | null;
  duration_seconds: number;
  completed: boolean;
  started_at: string;
  ended_at: string;
  local_date: string;
}

export interface SubjectBreakdown {
  subject_id: string | null;
  subject_name: string;
  color: string;
  seconds: number;
}

export interface DayTotal {
  date: string;
  seconds: number;
}

export interface StatsSummary {
  today_seconds: number;
  week_seconds: number;
  month_seconds: number;
  total_seconds: number;
  sessions_count: number;
  current_streak_days: number;
  longest_streak_days: number;
  subject_breakdown: SubjectBreakdown[];
  daily_series: DayTotal[];
  heatmap_year: number;
  heatmap: DayTotal[];
}

export interface MprisPlayerInfo {
  bus_name: string;
  display_name: string;
}

export interface MprisState {
  available: boolean;
  players: MprisPlayerInfo[];
  active_bus_name: string | null;
  player_name: string | null;
  playback_status: string;
  title: string;
  artist: string;
  album: string;
  art_url: string | null;
  length_us: number;
  position_us: number;
  can_go_next: boolean;
  can_go_previous: boolean;
}

export type TimerMode = 'pomodoro' | 'countdown' | 'stopwatch';
export type PomodoroPhase = 'focus' | 'short_break' | 'long_break';

export const BUILTIN_SCENES = [
  { id: 'lofi-night', name: 'Lo-Fi Night', subtitle: 'Warm lanterns & twilight skyline' },
  { id: 'rainy-window', name: 'Rainy Window', subtitle: 'Gentle raindrops at night' },
  { id: 'starfield', name: 'Starfield', subtitle: 'Calm night sky & soft stars' },
  { id: 'warm-library', name: 'Warm Library', subtitle: 'Amber lamp glow & floating dust' },
  { id: 'ocean', name: 'Ocean', subtitle: 'Calm twilight waves & moon reflection' },
  { id: 'sun', name: 'Golden Hour', subtitle: 'Warm sunset glow & drifting clouds' },
  { id: 'forest', name: 'Forest', subtitle: 'Misty evening pines & fireflies' },
  { id: 'storm', name: 'Storm', subtitle: 'Dark clouds, heavy rain & soft lightning' },
] as const;
