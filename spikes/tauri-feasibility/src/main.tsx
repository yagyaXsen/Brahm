import { invoke, isTauri } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { useEffect, useRef, useState } from 'react';
import { createRoot } from 'react-dom/client';
import './style.css';

interface Reminder {
  id: number;
  title: string;
  due: number;
  next_at: number | null;
  revision: number;
  retries: number;
  state: 'scheduled' | 'awaiting' | 'completed' | 'overdue' | 'skipped' | 'acknowledged';
}

type VoiceMode = 'output_only' | 'push_to_talk' | 'conversation';

interface Snapshot {
  reminders: Reminder[];
  active: Reminder | null;
  visual_status: string;
  speech: string;
  paused: boolean;
  voice: {
    mode: VoiceMode;
    supported: boolean;
    hindi: boolean;
    busy: boolean;
    listening: boolean;
    status: string;
    confirm_skip: boolean;
    review: string | null;
  };
}

const overlay = isTauri() && getCurrentWindow().label === 'overlay';
const formatTime = (seconds: number) => new Date(seconds * 1000).toLocaleString();
const errors: Record<string, string> = {
  invalid_input: 'The action is unavailable or its input is invalid.',
  stale_revision: 'The reminder has changed. Review its current state and try again.',
  storage: 'The local feasibility database could not complete the action.',
};

function message(error: unknown) {
  return typeof error === 'string' && Object.hasOwn(errors, error)
    ? errors[error]
    : 'The desktop command failed.';
}

function App() {
  const [snapshot, setSnapshot] = useState<Snapshot>();
  const heldReply = useRef<{ operation: Promise<void>; target: { id: number; revision: number } } | null>(null);
  const [error, setError] = useState('');
  const [delay, setDelay] = useState('30');
  const [title, setTitle] = useState("Hey, it's time to solve your five DSA questions.");

  useEffect(() => {
    if (!isTauri()) return;
    let active = true;
    let revision = 0;
    async function refresh() {
      const current = ++revision;
      try {
        const result = await invoke<Snapshot>('snapshot');
        if (active && revision === current) setSnapshot(result);
      } catch (reason) {
        if (active && revision === current) setError(message(reason));
      }
    }
    const subscription = listen('reminders-changed', refresh);
    void subscription.then(refresh, (reason) => {
      if (active) setError(message(reason));
      return refresh();
    });
    return () => {
      active = false;
      void subscription.then((stop) => stop(), () => {});
    };
  }, []);

  async function command(name: string, args?: Record<string, unknown>) {
    setError('');
    try {
      await invoke(name, args);
    } catch (reason) {
      setError(message(reason));
    }
  }

  function actions(item: Reminder) {
    return <div className="actions">
      <button onClick={() => void command('act', { id: item.id, revision: item.revision, action: 'complete' })}>Done</button>
      <button onClick={() => void command('act', { id: item.id, revision: item.revision, action: 'snooze' })}>Snooze 10 min</button>
    </div>;
  }

  if (!isTauri()) {
    return <main><h1>Brahm Feasibility</h1><p>Open the desktop shell to run the SQLite and native diagnostics.</p></main>;
  }

  if (overlay) {
    const item = snapshot?.active;
    const voice = snapshot?.voice;
    const target = item && { id: item.id, revision: item.revision };
    const startHold = () => {
      if (target && !heldReply.current && !voice?.busy && !snapshot?.paused) {
        heldReply.current = { operation: command('voice_start', target), target };
      }
    };
    const endHold = (submit: boolean) => {
      const pending = heldReply.current;
      heldReply.current = null;
      if (pending) void pending.operation.then(() => command(submit ? 'voice_submit' : 'voice_cancel', pending.target));
    };
    const visual = (kind: string) => void command('voice_action', {
      ...target, action: { kind, minutes: Number(delay) },
    });
    return <main onKeyDown={(event) => {
      if (target && event.key === 'Escape' && (voice?.busy || voice?.confirm_skip || voice?.review)) {
        event.preventDefault();
        void command('voice_cancel', target);
      }
    }}>
      <h1>{item?.title ?? 'Reminder'}</h1>
      <p>{item ? formatTime(item.due) : 'No current delivery.'}</p>
      {voice && <p role="status">{voice.status} · Mic {voice.listening ? 'on' : 'off'}</p>}
      {item && actions(item)}
      {target && <>
        <div className="actions">
          <label htmlFor="delay">Delay in minutes</label>
          <input id="delay" type="number" min="1" max="1440" value={delay}
            onChange={(event) => setDelay(event.currentTarget.value)} />
          <button onClick={() => visual('snooze')}>Snooze</button>
          <button onClick={() => visual('reschedule')}>Reschedule</button>
          <button onClick={() => visual('acknowledge')}>Acknowledge</button>
          <button onClick={() => visual('start')}>Start now</button>
          <button onClick={() => visual('skip')}>{voice?.confirm_skip ? 'Confirm skip' : 'Skip this reminder'}</button>
        </div>
        <div className="actions">
          {voice?.mode !== 'output_only' && <button disabled={!voice || voice.busy || !!snapshot?.paused}
            onClick={() => void command('voice_start', target)}>Talk</button>}
          {voice?.mode === 'push_to_talk' && <button
            onPointerDown={(event) => {
              if (event.button !== 0) return;
              event.currentTarget.setPointerCapture(event.pointerId);
              startHold();
            }}
            onPointerUp={() => endHold(true)}
            onPointerCancel={() => endHold(false)}
            onKeyDown={(event) => {
              if (event.key === ' ' && !event.repeat) {
                event.preventDefault();
                startHold();
              }
            }}
            onKeyUp={(event) => {
              if (event.key === ' ') {
                event.preventDefault();
                endHold(true);
              }
            }}
            onBlur={() => endHold(false)}
          >Hold to talk (Space)</button>}
          {voice?.review && <button onClick={() => visual('confirm_voice')}>{voice.review}</button>}
          {voice?.listening && <button onClick={() => void command('voice_submit', target)}>Finish reply</button>}
          {(voice?.busy || voice?.confirm_skip || voice?.review) && <button onClick={() => void command('voice_cancel', target)}>Cancel reply</button>}
          <button onClick={() => void command('stop_speech')}>Stop speech</button>
        </div>
      </>}
      <button onClick={() => void command('dismiss')}>Dismiss</button>
      {error && <p role="alert">{error}</p>}
    </main>;
  }

  return <main>
    <h1>Brahm Feasibility</h1>
    {error && <p role="alert">{error}</p>}
    <p>{snapshot?.visual_status ?? 'Connecting to the desktop shell…'}</p>
    {snapshot && <p role="status">Speech · {snapshot.speech}</p>}
    {snapshot?.voice.supported && <div className="actions">
      <label htmlFor="voice-mode">Voice input</label>
      <select id="voice-mode" value={snapshot.voice.mode} onChange={(event) =>
        void command('voice_configure', { mode: event.currentTarget.value, hindi: snapshot.voice.hindi })}>
        <option value="output_only">Voice output only</option>
        <option value="push_to_talk">Push-to-talk</option>
        <option value="conversation">Allow an automatic 8-second reply after reminders</option>
      </select>
      <label htmlFor="voice-language">Recognition locale</label>
      <select id="voice-language" value={snapshot.voice.hindi ? 'hi' : 'en'} onChange={(event) =>
        void command('voice_configure', { mode: snapshot.voice.mode, hindi: event.currentTarget.value === 'hi' })}>
        <option value="en">English (US)</option>
        <option value="hi">Hindi (India, probe)</option>
      </select>
    </div>}
    <form onSubmit={(event) => {
      event.preventDefault();
      void command('create_sample', { title, delaySeconds: 30 });
    }}>
      <label htmlFor="title">Reminder title</label>
      <input id="title" value={title} maxLength={120} required onChange={(event) => setTitle(event.currentTarget.value)} />
      <button type="submit">Schedule in 30 seconds</button>
    </form>
    <div className="actions">
      <button disabled={!snapshot} onClick={() => void command('set_paused', { paused: !snapshot?.paused })}>{snapshot?.paused ? 'Resume reminders' : 'Pause reminders'}</button>
      <button disabled={!snapshot || snapshot.paused} onClick={() => void command('speech_sample')}>Speak sample</button>
      <button onClick={() => void command('stop_speech')}>Stop speech</button>
      <button onClick={() => void command('reconcile')}>Reconcile now</button>
      <button disabled={!snapshot?.active} onClick={() => void command('open_overlay')}>Focus reminder panel</button>
      <button onClick={() => void command('quit')}>Quit</button>
    </div>
    <h2>Local reminders</h2>
    {snapshot?.reminders.length === 0 && <p>No test reminders yet.</p>}
    <ul>
      {snapshot?.reminders.map((item) => <li key={item.id}>
        <strong>{item.title}</strong>
        <span>{item.state} · {formatTime(item.due)} · {item.retries}/3 retries</span>
        {item.next_at != null && <span>Next delivery · {formatTime(item.next_at)}</span>}
        {item.state !== 'completed' && item.state !== 'skipped' && actions(item)}
      </li>)}
    </ul>
  </main>;
}

createRoot(document.getElementById('root')!).render(<App />);
