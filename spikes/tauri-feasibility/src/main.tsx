import { invoke, isTauri } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { useEffect, useState } from 'react';
import { createRoot } from 'react-dom/client';
import './style.css';

interface Reminder {
  id: number;
  title: string;
  due: number;
  next_at: number | null;
  revision: number;
  retries: number;
  state: 'scheduled' | 'awaiting' | 'completed' | 'overdue';
}

interface Snapshot {
  reminders: Reminder[];
  active: Reminder | null;
  visual_status: string;
  speech: string;
  paused: boolean;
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
  const [error, setError] = useState('');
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
    return <main>
      <h1>{item?.title ?? 'Reminder'}</h1>
      <p>{item ? formatTime(item.due) : 'No current delivery.'}</p>
      {item && actions(item)}
      <button onClick={() => void command('dismiss')}>Dismiss</button>
      {error && <p role="alert">{error}</p>}
    </main>;
  }

  return <main>
    <h1>Brahm Feasibility</h1>
    {error && <p role="alert">{error}</p>}
    <p>{snapshot?.visual_status ?? 'Connecting to the desktop shell…'}</p>
    {snapshot && <p role="status">Speech · {snapshot.speech}</p>}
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
        {item.state !== 'completed' && actions(item)}
      </li>)}
    </ul>
  </main>;
}

createRoot(document.getElementById('root')!).render(<App />);
