import { invoke, convertFileSrc } from '@tauri-apps/api/core';
import type {
  AppConfig,
  AppPaths,
  Goal,
  MediaItem,
  MprisState,
  NewSessionInput,
  NoteItem,
  StatsSummary,
  StudySession,
  Subject,
} from './types';

let mediaServer: { port: number; token: string } | null = null;

export async function initMediaServer(): Promise<void> {
  try {
    mediaServer = await invoke<{ port: number; token: string }>('get_media_server_info');
  } catch {
    mediaServer = null;
  }
}

export function toAssetUrl(path: string): string {
  if (mediaServer) {
    return `http://127.0.0.1:${mediaServer.port}/media?token=${encodeURIComponent(mediaServer.token)}&path=${encodeURIComponent(path)}`;
  }
  try {
    return convertFileSrc(path);
  } catch {
    return path;
  }
}

export async function getConfig(): Promise<AppConfig> {
  return invoke<AppConfig>('get_config');
}

export async function updateConfig(cfg: AppConfig): Promise<void> {
  return invoke<void>('update_config', { cfg });
}

export async function getAppPaths(): Promise<AppPaths> {
  return invoke<AppPaths>('get_app_paths');
}

export async function scanAudioFolder(folderPath: string): Promise<MediaItem[]> {
  return invoke<MediaItem[]>('scan_audio_folder', { folderPath });
}

export async function listSubjects(): Promise<Subject[]> {
  return invoke<Subject[]>('cmd_list_subjects');
}

export async function createSubject(name: string, color: string): Promise<Subject> {
  return invoke<Subject>('cmd_create_subject', { name, color });
}

export async function deleteSubject(id: string): Promise<void> {
  return invoke<void>('cmd_delete_subject', { id });
}

export async function listGoals(includeHistory = false): Promise<Goal[]> {
  return invoke<Goal[]>('cmd_list_goals', { includeHistory });
}

export async function createGoal(title: string, subjectId: string | null): Promise<Goal> {
  return invoke<Goal>('cmd_create_goal', { title, subjectId });
}

export async function toggleGoal(id: string): Promise<Goal> {
  return invoke<Goal>('cmd_toggle_goal', { id });
}

export async function deleteGoal(id: string): Promise<void> {
  return invoke<void>('cmd_delete_goal', { id });
}

export async function listNotes(): Promise<NoteItem[]> {
  return invoke<NoteItem[]>('cmd_list_notes');
}

export async function createNote(content: string, subjectId: string | null): Promise<NoteItem> {
  return invoke<NoteItem>('cmd_create_note', { content, subjectId });
}

export async function deleteNote(id: string): Promise<void> {
  return invoke<void>('cmd_delete_note', { id });
}

export async function exportNotesMd(targetPath: string): Promise<void> {
  return invoke<void>('cmd_export_notes_md', { targetPath });
}

export async function setTrayTooltip(text: string): Promise<void> {
  return invoke<void>('cmd_set_tray_tooltip', { text });
}

export async function logSession(input: NewSessionInput): Promise<StudySession> {
  return invoke<StudySession>('cmd_log_session', { input });
}

export async function listRecentSessions(limit = 30): Promise<StudySession[]> {
  return invoke<StudySession[]>('cmd_list_recent_sessions', { limit });
}

export async function getStats(range: 'day' | 'week' | 'month' | 'all'): Promise<StatsSummary> {
  return invoke<StatsSummary>('cmd_get_stats', { range });
}

export async function exportData(format: 'json' | 'csv', targetPath: string): Promise<void> {
  return invoke<void>('cmd_export_data', { format, targetPath });
}

export async function getMprisState(preferredPlayer: string | null): Promise<MprisState> {
  return invoke<MprisState>('cmd_mpris_get_state', { preferredPlayer });
}

export async function sendMprisAction(
  busName: string,
  action: 'play_pause' | 'next' | 'previous',
): Promise<void> {
  return invoke<void>('cmd_mpris_action', { busName, action });
}
