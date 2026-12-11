import { invoke, isTauri } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';

export type Theme = 'system' | 'dark' | 'light';
export type Mode = 'output_only' | 'push_to_talk' | 'conversation';
export type VoiceState = 'idle' | 'speaking' | 'listening' | 'transcribing' | 'validating' |
  'saving' | 'processing' | 'clarification' | 'confirmed' | 'error' | 'timeout' | 'muted' |
  'permission_denied' | 'recognition_unavailable';

export interface Target { id: number; revision: number }
export interface Draft {
  title: string; notes: string; due: number; repeat: number; spoken: boolean; follow_up: boolean;
}
export interface Reminder extends Target, Draft {
  next_at: number | null; state: 'scheduled' | 'awaiting' | 'completed' | 'skipped' | 'overdue' | 'acknowledged';
  retries: number; series: number; closed_at: number | null;
}
export interface Settings {
  theme: Theme; mode: Mode; rate: number; voice: string | null; speech: boolean; discreet: boolean;
  collapsed: boolean; reduced_motion: boolean; compact: boolean; paused_until: number | null;
  quiet_start: number; quiet_end: number; quiet_days: number; onboarded: boolean;
  snooze: number; follow_up: boolean;
}
export interface Activity { id: number; at: number; kind: string; title: string }
export interface Voice { id: string; language: string }
export interface Snapshot {
  items: Reminder[]; activity: Activity[]; active: Reminder | null; settings: Settings; tray: boolean;
  platform: string; speech_supported: boolean; speech_status: string; voice_state: VoiceState;
  review: string | null; now: number;
}
export type Action = { kind: 'complete' | 'skip' | 'acknowledge' | 'undo' }
  | { kind: 'snooze'; minutes: number } | { kind: 'delete'; series: boolean }
  | { kind: 'reschedule'; due: number };
type Config = { [K in Exclude<keyof Settings, 'paused_until'>]: { key: K; value: Settings[K] } }[Exclude<keyof Settings, 'paused_until'>]
  | { key: 'pause'; value: number | null };

export const target = ({ id, revision }: Target) => ({ id, revision });
export const api = {
  snapshot: () => invoke<Snapshot>('snapshot'),
  subscribe: (callback: () => void) => listen('brahm-changed', callback),
  navigation: (callback: (key: string) => void) => listen<string>('brahm-navigate', ({ payload }) => callback(payload)),
  save: (draft: Draft, item: Target | null, series: boolean) => invoke<void>('save', { draft, target: item && target(item), series }),
  act: (item: Target, action: Action) => invoke<void>('act', { target: target(item), action }),
  configure: (setting: Config) => invoke<void>('configure', { setting }),
  voices: () => invoke<Voice[]>('voices'),
  preview: (voice: string | null = null) => invoke<void>('preview', { voice }),
  stop: () => invoke<void>('stop_audio'),
  panel: () => invoke<void>('open_panel'),
  dismiss: () => invoke<void>('dismiss'),
  quit: () => invoke<void>('quit'),
  erase: (confirmation: string) => invoke<void>('erase', { confirmation }),
  reply: (operation: 'start' | 'finish' | 'cancel' | 'accept', item: Target) =>
    invoke<void>(`reply_${operation}`, { target: target(item) }),
};
export { isTauri };
export const errorText = (error: unknown) => {
  switch (error) {
    case 'invalid_input': return 'Check the reminder details and try again.';
    case 'stale_revision': return 'This reminder changed. Review its latest details.';
    case 'unsupported': return 'This action is unavailable on this device.';
    default: return 'Brahm could not complete the action. Try again.';
  }
};
export type Run = (operation: Promise<void>, done?: string) => Promise<boolean>;
