import { useCallback, useEffect, useRef, useState } from 'react';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { api, errorText, isTauri, type Reminder, type Run, type Snapshot } from './api';
import { Icon, VoiceIndicator } from '../components/Icons';
import { Dialog } from '../components/Dialog';
import { Editor } from '../features/Editor';
import { Panel } from '../features/Panel';
import { Palette, type Entry } from '../features/Palette';
import { clock, names, ReminderPage, type Page } from '../features/Reminders';
import { Onboarding, Settings } from '../features/Settings';
import brand from '../assets/brand.svg';

const native = isTauri();
const overlay = native && getCurrentWindow().label==='overlay';
const groups: {name:string;items:Page[]}[]=[{name:'Personal',items:['today','upcoming','all','completed']},{name:'Workspace',items:['activity','settings']}];

export function App() {
  const [snapshot,setSnapshot]=useState<Snapshot>();
  const [error,setError]=useState('');
  const [notice,setNotice]=useState('');
  const [page,setPage]=useState<Page>('today');
  const [edit,setEdit]=useState<{item?:Reminder;initial?:string}|null>(null);
  const [remove,setRemove]=useState<Reminder|null>(null);
  const [palette,setPalette]=useState(false);
  const generation=useRef(0);
  const toast=useRef<ReturnType<typeof setTimeout>|undefined>(undefined);
  const refresh=useCallback(async()=>{
    const revision=++generation.current;
    try {
      const result=await api.snapshot();
      if(revision===generation.current)setSnapshot(result);
    } catch(e) {
      if(revision===generation.current)setError(errorText(e));
    }
  },[]);

  useEffect(()=>{
    if(!native)return;
    let active=true;
    const bind=api.subscribe(()=>{if(active)void refresh();});
    void bind.then(()=>{if(active)void refresh();},()=>{if(active)void refresh();});
    const navigation=overlay?null:api.navigation(key=>{
      if(!active)return;
      if(key==='settings')setPage('settings');
      if(key==='new')setEdit({});
    });
    void navigation?.catch(()=>{});
    return ()=>{
      active=false;
      generation.current++;
      void bind.then(removeListener=>removeListener(),()=>{});
      void navigation?.then(removeListener=>removeListener(),()=>{});
      clearTimeout(toast.current);
    };
  },[refresh]);

  useEffect(()=>{
    const markVisibility=()=>{document.documentElement.dataset.windowHidden=String(document.hidden);};
    markVisibility();
    document.addEventListener('visibilitychange',markVisibility);
    return ()=>document.removeEventListener('visibilitychange',markVisibility);
  },[]);

  const run:Run=useCallback(async (operation,done)=>{
    setError('');
    try {
      await operation;
      await refresh();
      if(done) {
        clearTimeout(toast.current);
        setNotice(done);
        toast.current=setTimeout(()=>setNotice(''),4000);
      }
      return true;
    } catch(e) {
      setError(errorText(e));
      return false;
    }
  },[refresh]);
  const go=useCallback((next:Page)=>{
    setPage(next);
    document.getElementById('content')?.scrollTo({top:0});
  },[]);

  useEffect(()=>{
    if(!snapshot)return;
    const theme=snapshot.settings.theme;
    if(theme==='system')delete document.documentElement.dataset.theme;
    else document.documentElement.dataset.theme=theme;
    document.documentElement.dataset.platform=snapshot.platform;
    document.documentElement.dataset.reducedMotion=String(snapshot.settings.reduced_motion);
    document.documentElement.dataset.density=snapshot.settings.compact?'compact':'comfortable';
  },[snapshot]);

  useEffect(()=>{
    if(!snapshot||overlay)return;
    function key(e:KeyboardEvent) {
      if(!snapshot||e.repeat)return;
      if(e.ctrlKey&&e.altKey&&e.key.toLowerCase()==='b'&&snapshot.active) {
        e.preventDefault();void run(api.panel());return;
      }
      if(!(e.metaKey||e.ctrlKey))return;
      switch(e.key.toLowerCase()) {
        case 'n': if(!edit&&!palette){e.preventDefault();setEdit({});} break;
        case 'k': if(!edit){e.preventDefault();setPalette(p=>!p);} break;
        case 'f': if(!edit&&!palette){e.preventDefault();go('all');requestAnimationFrame(()=>document.getElementById('reminder-search')?.focus());} break;
        case '1': e.preventDefault();go('today');break;
        case '2': e.preventDefault();go('upcoming');break;
        case ',': e.preventDefault();go('settings');break;
        case '.': e.preventDefault();void run(api.stop());break;
        case '\\': e.preventDefault();void run(api.configure({key:'collapsed',value:!snapshot.settings.collapsed}));break;
      }
    }
    window.addEventListener('keydown',key);
    return ()=>window.removeEventListener('keydown',key);
  },[snapshot,run,go,edit,palette]);

  if(!native)return <main className="boot"><img src={brand} alt="" width="40"/><h1>Brahm</h1><p>Open the desktop application to manage local reminders.</p></main>;
  if(!snapshot)return <main className="boot"><img src={brand} alt="" width="40"/><h1>Brahm</h1>
    {error?<><p role="alert">{error}</p><button onClick={()=>void refresh()}>Retry</button></>:<p role="status">Opening your reminders…</p>}</main>;
  if(overlay)return <Panel snapshot={snapshot} run={run} error={error}/>;
  const paused=!!snapshot.settings.paused_until&&snapshot.settings.paused_until>snapshot.now;
  const modifier=snapshot.platform==='macos'?'⌘':'Ctrl ';
  const pause=()=>void run(api.configure({key:'pause',value:paused?null:Math.floor(Date.now()/1000)+3600}));
  const entries:Entry[]=[
    {name:'Create reminder',icon:'plus',select:()=>setEdit({})},
    {name:paused?'Resume reminders':'Pause reminders for 1 hour',icon:'clock',select:pause},
    ...(snapshot.speech_supported?[{name:'Preview voice',icon:'sound',select:()=>void run(api.preview())}]:[]),
    ...groups.flatMap(g=>g.items.map(key=>({name:`Open ${names[key]}`,icon:key,select:()=>go(key)}))),
    ...snapshot.items.filter(item=>item.state!=='completed'&&item.state!=='skipped').map(item=>({name:item.title,icon:'clock',select:()=>setEdit({item})})),
  ];
  const onboarding=!snapshot.settings.onboarded&&!edit&&page==='today';
  const today=new Intl.DateTimeFormat(undefined,{weekday:'long',month:'long',day:'numeric'}).format(snapshot.now*1000);
  return <>
    {onboarding?<Onboarding snapshot={snapshot} run={run}/>:<div className={`app-shell ${snapshot.settings.collapsed?'collapsed':''}`}>
      <a href="#content" className="skip">Skip to reminders</a>
      <aside className="sidebar">
        <div className="drag-region" data-tauri-drag-region />
        <div className="brand"><img src={brand} alt="" width="23" height="23"/><span>Brahm</span></div>
        <button className="quick-search" onClick={()=>setPalette(true)} aria-label="Open command palette" title="Search commands and reminders">
          <Icon name="search" size={16}/><span>Search anything…</span><kbd>{modifier}K</kbd>
        </button>
        <nav aria-label="Primary">{groups.map(group=><div key={group.name} className="nav-group"><small>{group.name}</small>
          {group.items.map(key=><button key={key} onClick={()=>go(key)} className={key===page?'selected':''} aria-current={key===page?'page':undefined} aria-label={names[key]} title={names[key]}>
            <Icon name={key} size={17}/><span>{names[key]}</span>
          </button>)}</div>)}</nav>
        <div className="sidebar-bottom">
          <div className="status-card">
            <VoiceIndicator compact size={36} state={paused?'muted':snapshot.voice_state}/>
            <div><strong>{paused?'Paused':'Brahm is active'}</strong><small>{paused?`Until ${clock(snapshot.settings.paused_until!)}`:snapshot.settings.speech&&snapshot.speech_supported?'Voice on':'Visual reminders'}</small></div>
            <button className="ghost" onClick={pause}>{paused?'Resume':'Pause'}</button>
          </div>
          <div className="sidebar-footer">
            <button className="icon-button" aria-label={snapshot.settings.collapsed?'Expand sidebar':'Collapse sidebar'} title="Toggle sidebar" onClick={()=>void run(api.configure({key:'collapsed',value:!snapshot.settings.collapsed}))}><Icon name="collapse" size={17}/></button>
            {snapshot.active&&<button className="ghost" onClick={()=>void run(api.panel())}>Show reminder</button>}
          </div>
        </div>
      </aside>
      <main id="content" tabIndex={-1} className="content">
        <div className="drag-region" data-tauri-drag-region />
        <article className={`content-inner ${page==='settings'?'settings-inner':''}`}>
          <header className="page-heading"><div>
            {page==='today'&&<div className="eyebrow">{today}</div>}
            <h1>{names[page]}</h1>
          </div>
          {page!=='settings'&&page!=='activity'&&page!=='completed'&&<button className="primary" onClick={()=>setEdit({})}><Icon name="plus" size={16}/> New reminder <kbd>{modifier}N</kbd></button>}
          </header>
          {error&&!edit&&!remove&&<p className="inline-error" role="alert">{error} <button onClick={()=>{setError('');void refresh();}}>Retry</button></p>}
          {page==='settings'?<Settings snapshot={snapshot} run={run}/>:
            <ReminderPage key={page} page={page} snapshot={snapshot} run={run} edit={item=>setEdit({item})} remove={setRemove} snooze={snapshot.settings.snooze} create={()=>setEdit({})}/>}
        </article>
      </main>
    </div>}
    {edit&&<Editor item={edit.item} initial={edit.initial} settings={snapshot.settings} error={error} close={()=>{setEdit(null);setError('');}} run={run}/>}
    {remove&&<Dialog title="Delete reminder?" close={()=>{setRemove(null);setError('');}}>
      <div className="dialog-body"><p>Delete “{remove.title}”{remove.repeat?' and its future occurrences':''}?</p>{error&&<p role="alert" className="warning">{error}</p>}</div>
      <footer><button data-autofocus onClick={()=>setRemove(null)}>Cancel</button><button className="danger-button" onClick={async()=>{if(await run(api.act(remove,{kind:'delete',series:!!remove.repeat}),'Reminder deleted'))setRemove(null);}}>Delete {remove.repeat?'series':'reminder'}</button></footer>
    </Dialog>}
    {palette&&<Palette entries={entries} close={()=>setPalette(false)} create={initial=>setEdit({initial})}/>}
    {(notice||error&&onboarding)&&<div className="toast" role={error?'alert':'status'}>{error||notice}<button className="icon-button" aria-label="Dismiss message" onClick={()=>{setNotice('');setError('');}}><Icon name="close" size={14}/></button></div>}
  </>;
}
