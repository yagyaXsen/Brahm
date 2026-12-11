import { useEffect, useState, type ReactNode } from 'react';
import { api, type Mode, type Run, type Settings as Preferences, type Snapshot, type Theme, type Voice } from '../app/api';
import { Dialog } from '../components/Dialog';
import { Icon, VoiceIndicator } from '../components/Icons';
import { Weekdays } from './Editor';
import license from '../assets/fonts/OFL.txt?raw';

const modes: { id: Mode; name: string; text: string }[] = [
  {id:'conversation',name:'Conversation',text:'Listen for a short reply after a spoken reminder.'},
  {id:'push_to_talk',name:'Push to talk',text:'Open the microphone only when you choose Talk.'},
  {id:'output_only',name:'Voice only',text:'Hear reminders and choose actions on screen.'},
];

export function ModeCards({ current, disabled, choose }: { current: Mode; disabled: boolean; choose: (mode: Mode) => void }) {
  return <fieldset className="mode-cards"><legend className="sr-only">Voice interaction mode</legend>{modes.map(mode =>
    <label key={mode.id} className="mode-card">
      <input type="radio" name="mode" checked={current===mode.id} disabled={mode.id!=='output_only' && disabled} onChange={() => choose(mode.id)} />
      <span><strong>{mode.name}</strong><small>{mode.text}</small></span>
    </label>)}</fieldset>;
}

function Row({ label, note, children }: {label:string; note?:string;children?:ReactNode}) {
  return <div className="settings-row"><div><strong>{label}</strong>{note && <small>{note}</small>}</div>{children}</div>;
}
export function useVoices(supported: boolean) {
  const [voices,setVoices] = useState<Voice[]>([]);
  useEffect(() => {
    if (!supported) return;
    let alive = true;
    void api.voices().then(result => { if (alive) setVoices(result); }).catch(() => {});
    return () => { alive = false; };
  },[supported]);
  return voices;
}

export function VoiceChoices({ settings, supported, run }: {settings:Preferences;supported:boolean;run:Run}) {
  const voices = useVoices(supported);
  return <div className="settings-group">
    <Row label="Voice" note={supported?'Installed system voices':'System speech is unavailable on this platform.'}>
      <select aria-label="Voice" value={settings.voice ?? ''} disabled={!supported} onChange={e=>void run(api.configure({key:'voice',value:e.target.value||null}))}>
        <option value="">System default</option>
        {settings.voice && !voices.some(v=>v.id===settings.voice) && <option value={settings.voice}>{settings.voice} (unavailable)</option>}
        {voices.map(v=><option key={v.id} value={v.id}>{v.id} · {v.language}</option>)}
      </select>
    </Row>
    <Row label="Speaking rate"><select aria-label="Speaking rate" value={settings.rate} disabled={!supported} onChange={e=>void run(api.configure({key:'rate',value:Number(e.target.value)}))}>
      {[50,75,100,125,150,200].map(rate=><option key={rate} value={rate}>{rate/100}×</option>)}</select></Row>
    <Row label="Voice preview"><div className="inline"><button disabled={!supported} onClick={()=>void run(api.preview())}><Icon name="sound" size={14}/> Preview</button><button disabled={!supported} onClick={()=>void run(api.stop())}>Stop</button></div></Row>
  </div>;
}

const sections = ['General','Appearance','Voice','Voice interaction','Reminders','Quiet hours','Privacy','About'] as const;
type Section = typeof sections[number];
const timeValue = (minute:number)=>`${String(Math.floor(minute/60)).padStart(2,'0')}:${String(minute%60).padStart(2,'0')}`;
const minuteValue = (time:string)=>{ const [h,m]=time.split(':').map(Number); return h*60+m; };

export function Settings({ snapshot, run }: {snapshot:Snapshot;run:Run}) {
  const {settings:s} = snapshot;
  const [section,setSection] = useState<Section>('General');
  const [confirm,setConfirm] = useState<'erase'|'licenses'|null>(null);
  const [text,setText]=useState('');
  const check = (key:'speech'|'discreet'|'reduced_motion'|'compact'|'follow_up',label:string) =>
    <input aria-label={label} className="switch" role="switch" type="checkbox" checked={s[key]} onChange={e=>void run(api.configure({key,value:e.target.checked}))} />;
  return <div className="settings-layout">
    <nav aria-label="Settings sections">{sections.map(name=><button key={name} className={name===section?'selected':''} aria-current={name===section?'page':undefined} onClick={()=>setSection(name)}>{name}</button>)}</nav>
    <div className="settings-content">
      <h2>{section}</h2>
      {section==='General' && <div className="settings-group">
        <Row label="Background reminders" note={snapshot.tray?'Closing the window keeps Brahm in the tray or menu bar.':'The tray is unavailable. Closing minimizes the window.'}><button onClick={()=>void run(api.quit())}>Quit Brahm</button></Row>
        <Row label="Open at login" note="Unavailable in this build." />
      </div>}
      {section==='Appearance' && <div className="settings-group">
        <Row label="Appearance"><select aria-label="Appearance" value={s.theme} onChange={e=>void run(api.configure({key:'theme',value:e.target.value as Theme}))}><option value="system">System</option><option value="dark">Dark</option><option value="light">Light</option></select></Row>
        <Row label="Compact density">{check('compact','Compact density')}</Row>
        <Row label="Reduce motion" note="System reduced-motion preferences also apply.">{check('reduced_motion','Reduce motion')}</Row>
      </div>}
      {section==='Voice' && <>
        <div className="settings-group"><Row label="Speak reminders">{check('speech','Speak reminders')}</Row><Row label="Discreet speech" note="Speak a generic prompt instead of the title.">{check('discreet','Discreet speech')}</Row></div>
        <VoiceChoices settings={s} supported={snapshot.speech_supported} run={run}/>
      </>}
      {section==='Voice interaction' && <>
        <ModeCards current={s.mode} disabled={!snapshot.speech_supported} choose={mode=>void run(api.configure({key:'mode',value:mode}))}/>
        <div className="settings-group">
          <Row label="Response window" note="Starts only after successful playback."><span className="muted">Up to 8 seconds</span></Row>
          <Row label="Recognition" note="Choose Talk on a reminder to request access."><span className="muted">{snapshot.speech_supported?'Apple on-device · English (US)':'Unavailable'}</span></Row>
        </div>
      </>}
      {section==='Reminders' && <div className="settings-group">
        <Row label="Default snooze"><select aria-label="Default snooze" value={s.snooze} onChange={e=>void run(api.configure({key:'snooze',value:Number(e.target.value)}))}>{[5,10,15,30,60].map(min=><option key={min} value={min}>{min} minutes</option>)}</select></Row>
        <Row label="Automatic follow-ups" note="New reminders may follow up after 5, 15 and 30 minutes.">{check('follow_up','Automatic follow-ups')}</Row>
      </div>}
      {section==='Quiet hours' && <div className="settings-group">
        <Row label="Quiet hours" note="Pause spoken and visual delivery in this interval."><input aria-label="Quiet hours" className="switch" role="switch" type="checkbox" checked={s.quiet_days!==0} onChange={e=>void run(api.configure({key:'quiet_days',value:e.target.checked?127:0}))} /></Row>
        <Row label="From"><input type="time" aria-label="From" value={timeValue(s.quiet_start)} onChange={e=>{if(e.target.value) void run(api.configure({key:'quiet_start',value:minuteValue(e.target.value)}));}} /></Row>
        <Row label="Until"><input type="time" aria-label="Until" value={timeValue(s.quiet_end)} onChange={e=>{if(e.target.value) void run(api.configure({key:'quiet_end',value:minuteValue(e.target.value)}));}} /></Row>
        <Row label="Days"><Weekdays days={s.quiet_days} change={value=>void run(api.configure({key:'quiet_days',value}))} /></Row>
      </div>}
      {section==='Privacy' && <div className="settings-group">
        <Row label="Audio and transcripts" note="Voice replies are processed on-device where supported and are discarded after the interaction." />
        <Row label="Online services"><span className="muted">None</span></Row>
        <Row label="Delete all local data" note="Reminders, activity and settings are removed."><button className="danger-button" onClick={()=>{setText('');setConfirm('erase');}}>Delete all local data…</button></Row>
      </div>}
      {section==='About' && <div className="settings-group">
        <Row label="Brahm"><span className="mono">0.1.0</span></Row>
        <Row label="Platform"><span>{snapshot.platform==='macos'?'macOS':snapshot.platform}</span></Row>
        <Row label="Licenses"><button onClick={()=>setConfirm('licenses')}>View Geist license</button></Row>
      </div>}
    </div>
    {confirm && <Dialog title={confirm==='erase'?'Delete all local data?':'Licenses'} close={()=>setConfirm(null)}>
      {confirm==='erase'?<><div className="dialog-body"><label>Type DELETE to confirm<input data-autofocus value={text} onChange={e=>setText(e.target.value)} /></label></div>
        <footer><button onClick={()=>setConfirm(null)}>Cancel</button><button className="danger-button" disabled={text!=='DELETE'} onClick={async()=>{if(await run(api.erase(text)))setConfirm(null);}}>Delete data</button></footer></>:
        <pre className="dialog-body license">{license}</pre>}
    </Dialog>}
  </div>;
}

export function Onboarding({snapshot,run}: {snapshot:Snapshot;run:Run}) {
  const [step,setStep]=useState(0);
  const [sample,setSample]=useState(false);
  const done=()=>void run(api.configure({key:'onboarded',value:true}));
  const titles=['Meet Brahm','Choose a voice','How will you answer Brahm?','Make it yours','Try it once'];
  return <main className="onboarding">
    <div className="onboarding-content">
      <div className="progress" aria-label={`Step ${step+1} of 5`}>{titles.map((name,i)=><span key={name} className={i<=step?'filled':''} />)}</div>
      {step===0 && <VoiceIndicator size={112}/>}
      <h1>{titles[step]}</h1>
      {step===0 && <p>Your reminders, finally heard. Create local reminders and respond by voice or with a quick action.</p>}
      {step===1 && <VoiceChoices settings={snapshot.settings} supported={snapshot.speech_supported} run={run}/>}
      {step===2 && <><ModeCards current={snapshot.settings.mode} disabled={!snapshot.speech_supported} choose={mode=>void run(api.configure({key:'mode',value:mode}))}/>
        <p className="muted">Microphone permission is requested when you first choose Talk on a reminder.</p></>}
      {step===3 && <div className="settings-group">
        <Row label="Default follow-ups" note="Up to three after the first delivery."><input type="checkbox" aria-label="Automatic follow-ups" checked={snapshot.settings.follow_up} onChange={e=>void run(api.configure({key:'follow_up',value:e.target.checked}))}/></Row>
        <Row label="Quiet hours" note="10 PM to 7 AM by default."><input type="checkbox" aria-label="Quiet hours" checked={!!snapshot.settings.quiet_days} onChange={e=>void run(api.configure({key:'quiet_days',value:e.target.checked?127:0}))}/></Row>
      </div>}
      {step===4 && <div className="settings-group"><Row label="Drink a glass of water" note={sample?'Sample scheduled. Use Snooze or Done when it arrives.':'A test reminder arrives in 10 seconds.'}>
        <button disabled={sample} onClick={async()=>{setSample(await run(api.save({title:'Drink a glass of water',notes:'',due:Math.floor(Date.now()/1000)+10,repeat:0,spoken:true,follow_up:false},null,false)));}}>Send sample</button>
      </Row></div>}
      <div className="onboarding-actions">{step>0?<button onClick={()=>setStep(step-1)}>Back</button>:<button className="ghost" onClick={done}>Skip setup</button>}
        {step<4?<button className="primary" onClick={()=>setStep(step+1)}>{step===0?'Get started':'Continue'}</button>:<button className="primary" onClick={done}>Finish setup</button>}</div>
    </div>
  </main>;
}
