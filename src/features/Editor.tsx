import { useState } from 'react';
import { api, type Reminder, type Run, type Settings } from '../app/api';
import { Dialog } from '../components/Dialog';
export const weekdays = ['Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat', 'Sun'];
export function dateFields(at: number) {
  const date = new Date(at * 1000);
  const local = new Date(date.getTime() - date.getTimezoneOffset() * 60000).toISOString();
  return [local.slice(0,10),local.slice(11,16)];
}
export function Weekdays({ days, change }: { days: number; change: (value: number) => void }) {
  return <div className="days">{weekdays.map((day, i) => <button type="button" key={day} aria-pressed={!!(days & (1 << i))}
    onClick={() => change(days ^ (1 << i))}>{day}</button>)}</div>;
}
export function Editor({ item, settings, initial, error, close, run }: { error: string; item?: Reminder; settings: Settings; initial?: string; close: () => void; run: Run }) {
  const initialDue = item?.due ?? Math.floor(Date.now()/1000) + 1800;
  const fields = dateFields(initialDue);
  const [title,setTitle] = useState(item?.title ?? initial ?? '');
  const [notes,setNotes] = useState(item?.notes ?? '');
  const [date,setDate] = useState(fields[0]);
  const [time,setTime] = useState(fields[1]);
  const [repeat,setRepeat] = useState(item?.repeat ?? 0);
  const [series,setSeries] = useState(false);
  const [spoken,setSpoken] = useState(item?.spoken ?? true);
  const [followUp,setFollowUp] = useState(item?.follow_up ?? settings.follow_up);
  const [busy,setBusy] = useState(false);
  const [touched,setTouched] = useState(false);
  const [deleting,setDeleting] = useState(false);
  const unchangedTime = !!item && date === fields[0] && time === fields[1];
  const due = unchangedTime ? item.due : new Date(`${date}T${time}`).getTime()/1000;
  const valid = title.trim().length > 0 && (unchangedTime || due > Date.now()/1000);
  const move = (at: number) => { const [d,t] = dateFields(at); setDate(d); setTime(t); };
  async function submit() {
    if (busy || !valid) return;
    setBusy(true);
    if (await run(api.save({ title,notes,due,repeat,spoken,follow_up:followUp },item ?? null,series), item ? 'Changes saved' : 'Reminder created')) close();
    else setBusy(false);
  }
  return <Dialog title={deleting ? 'Delete reminder?' : item ? 'Edit reminder' : 'New reminder'} close={close}>
    {deleting && item ? <>
      <div className="dialog-body"><p>Delete “{item.title}” and cancel {item.repeat ? 'future reminders in this series' : 'its scheduled delivery'}?</p>{error&&<p className="warning" role="alert">{error}</p>}</div>
      <footer><button onClick={() => setDeleting(false)} data-autofocus>Cancel</button>
        <button className="danger-button" onClick={async () => { if (await run(api.act(item,{kind:'delete',series:!!item.repeat}),'Reminder deleted')) close(); }}>Delete {item.repeat ? 'series' : 'reminder'}</button></footer>
    </> : <form onSubmit={(e) => { e.preventDefault(); void submit(); }} onKeyDown={e => {
      if (e.key === 'Enter' && (e.metaKey || e.ctrlKey)) { e.preventDefault(); void submit(); }
    }}>
      <div className="dialog-body editor-fields">
        {error&&<p className="warning" role="alert">{error}</p>}
        <label>Title<input data-autofocus value={title} onChange={e => setTitle(e.target.value)} maxLength={120} required placeholder="What should Brahm remind you about?" /></label>
        <div className="split"><label>Date<input type="date" value={date} onChange={e => setDate(e.target.value)} required onBlur={() => setTouched(true)} /></label>
          <label>Time<input type="time" value={time} onChange={e => setTime(e.target.value)} required onBlur={() => setTouched(true)} aria-describedby={touched && !unchangedTime && due <= Date.now()/1000 ? 'date-error' : undefined} /></label></div>
        {touched && !unchangedTime && due <= Date.now()/1000 && <p className="warning" id="date-error">Choose a time in the future.</p>}
        <div className="chip-group">
          <button type="button" onClick={() => move(Date.now()/1000 + 1800)}>In 30 min</button>
          <button type="button" onClick={() => { const tomorrow=new Date(); tomorrow.setDate(tomorrow.getDate()+1); tomorrow.setHours(9,0,0,0); move(tomorrow.getTime()/1000); }}>Tomorrow 9 AM</button>
        </div>
        <details open={item ? true : undefined}><summary>{item ? 'Repeat, voice and follow-ups' : 'More options'}</summary>
          {item && <label className="check"><input type="checkbox" checked={series} onChange={e => setSeries(e.target.checked)} />Apply to this and future occurrences</label>}
          <fieldset disabled={!!item && !series}><legend>Repeat on</legend><Weekdays days={repeat} change={setRepeat} /></fieldset>
          <label className="check"><input type="checkbox" checked={spoken} onChange={e => setSpoken(e.target.checked)} /> Speak this reminder</label>
          <label className="check"><input type="checkbox" checked={followUp} onChange={e => setFollowUp(e.target.checked)} /> Send bounded follow-ups</label>
          <label>Notes<textarea rows={3} value={notes} onChange={e => setNotes(e.target.value)} maxLength={2000} /></label>
        </details>
      </div>
      <footer>{item && <button className="ghost danger push" type="button" onClick={() => setDeleting(true)}>Delete…</button>}
        <button type="button" onClick={close}>Cancel</button><button className="primary" disabled={!valid || busy}>{item ? 'Save' : 'Create'}</button></footer>
    </form>}
  </Dialog>;
}
