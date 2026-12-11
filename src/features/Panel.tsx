import { useRef, useState } from 'react';
import { api, type Run, type Snapshot, type VoiceState } from '../app/api';
import { Icon, VoiceIndicator } from '../components/Icons';

const labels: Record<VoiceState,string> = {
  idle:'Reminder due', speaking:'Speaking', listening:'Listening', transcribing:'Transcribing on this device',
  validating:'Checking your request', saving:'Saving', processing:'Preparing voice input', clarification:'Review the action',
  confirmed:'Saved', error:'Brahm could not apply the reply', timeout:'No reply heard', muted:'Speech muted',
  permission_denied:'Microphone or Speech Recognition permission is unavailable', recognition_unavailable:'On-device recognition is unavailable',
};

export function Panel({snapshot,run,error}: {snapshot:Snapshot;run:Run;error:string}) {
  const [expanded,setExpanded]=useState(false);
  const [newTime,setNewTime]=useState('');
  const held=useRef<{ item: NonNullable<Snapshot['active']>; started: Promise<boolean> } | null>(null);
  const item = snapshot.active;
  const state = snapshot.voice_state;
  const capture=state==='listening';
  const busy = capture || ['processing','transcribing','validating','saving'].includes(state);
  const talk = snapshot.speech_supported && snapshot.settings.mode!=='output_only';
  function press() {
    if (item && !busy && !held.current) held.current={item,started:run(api.reply('start',item))};
  }
  function release(accept: boolean) {
    const pending=held.current;
    held.current=null;
    if(pending) void pending.started.then(started=>{if(started)void run(api.reply(accept?'finish':'cancel',pending.item));});
  }
  const requestedAt = new Date(newTime).getTime()/1000;
  return <section className="floating" aria-label="Brahm reminder" onKeyDown={e=>{
    if(e.key==='Escape') { e.preventDefault(); void run(item && (busy || snapshot.review)?api.reply('cancel',item):api.dismiss()); }
  }}>
    <header><span className="eyebrow">Brahm</span><span className="mono">Mic {capture?'on':'off'}</span>
      <button className="icon-button" aria-label="Dismiss reminder" onClick={()=>void run(api.dismiss())}><Icon name="close" size={16}/></button>
    </header>
    <div className="floating-message"><VoiceIndicator state={state} size={expanded?72:44}/><div>
      <h1>{item?.title ?? (state==='confirmed'?'Reminder updated':'Brahm')}</h1>
      <p role="status">{labels[state]}{state==='clarification' && !snapshot.review?' · Use a button or try a precise delay.':''}</p>
      {item?.notes && <p className={expanded?'':'truncate'}>{item.notes}</p>}
    </div></div>
    {item && <div className="floating-actions">
      <button className="primary" onClick={()=>void run(api.act(item,{kind:'complete'}))}>Done</button>
      <details className="action-menu"><summary>Snooze <span aria-hidden="true">⌄</span></summary><div className="menu">
        {[...new Set([snapshot.settings.snooze,5,10,15,30,60])].map(minutes=><button key={minutes} onClick={()=>void run(api.act(item,{kind:'snooze',minutes}))}>{minutes} minutes</button>)}
      </div></details>
      {snapshot.settings.mode==='push_to_talk'&&talk&&<button
        onPointerDown={e=>{if(e.button===0){e.currentTarget.setPointerCapture(e.pointerId);press();}}}
        onPointerUp={()=>release(true)} onPointerCancel={()=>release(false)}
        onKeyDown={e=>{if(e.key===' '){e.preventDefault();if(!e.repeat)press();}}}
        onKeyUp={e=>{if(e.key===' '){e.preventDefault();release(true);}}}
        onBlur={()=>release(false)}>Hold to talk</button>}
      {talk&&!busy&&<button onClick={()=>void run(api.reply('start',item))}><Icon name="mic" size={15}/> Talk</button>}
      {capture&&<button onClick={()=>void run(api.reply('finish',item))}>Finish reply</button>}
      {(busy||snapshot.review)&&<button onClick={()=>void run(api.reply('cancel',item))}>Cancel reply</button>}
      {state==='speaking'&&<button onClick={()=>void run(api.stop())}>Stop speech</button>}
      {snapshot.review&&<button className="primary" onClick={()=>void run(api.reply('accept',item))}>Confirm {snapshot.review.toLowerCase()}</button>}
      <button className="ghost" onClick={()=>setExpanded(!expanded)} aria-expanded={expanded}>{expanded?'Less':'More'}</button>
      {expanded&&<><button onClick={()=>void run(api.act(item,{kind:'acknowledge'}))}>Acknowledge</button>
        {!!item.repeat&&<button onClick={()=>void run(api.act(item,{kind:'skip'}))}>Skip occurrence</button>}
        <form className="panel-reschedule" onSubmit={e=>{e.preventDefault();if(requestedAt>Date.now()/1000)void run(api.act(item,{kind:'reschedule',due:requestedAt}));}}>
          <label>Reschedule to <input type="datetime-local" value={newTime} onChange={e=>setNewTime(e.target.value)}/></label>
          <button disabled={!(requestedAt>Date.now()/1000)}>Save time</button>
        </form></>}
    </div>}
    {error&&<p role="alert" className="warning">{error}</p>}
  </section>;
}
