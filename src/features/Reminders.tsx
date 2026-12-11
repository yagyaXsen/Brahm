import { useState } from 'react';
import { api, type Action, type Reminder, type Run, type Snapshot } from '../app/api';
import { Icon, VoiceIndicator } from '../components/Icons';
import { weekdays } from './Editor';

export type Page = 'today'|'upcoming'|'all'|'completed'|'activity'|'settings';
export const names: Record<Page,string> = {today:'Today',upcoming:'Upcoming',all:'All Reminders',completed:'Completed',activity:'Activity',settings:'Settings'};
export const clock = (t:number) => new Intl.DateTimeFormat(undefined,{hour:'numeric',minute:'2-digit'}).format(t*1000);
const date = (t:number) => new Date(t*1000).toLocaleDateString();
const dateLabel = (t:number) => new Intl.DateTimeFormat(undefined,{weekday:'long',month:'long',day:'numeric'}).format(t*1000);
const sameDay = (a:number,b:number) => date(a)===date(b);
const closed = (r:Reminder) => r.state==='completed'||r.state==='skipped';
export const repeats = (mask:number) => mask===127?'Daily':mask===31?'Weekdays':mask?weekdays.filter((_,i)=>mask&(1<<i)).join(', '):'Never';

type Actions = { run:Run; edit:(r:Reminder)=>void; snooze:number; remove:(item:Reminder)=>void };
function ReminderActions({item,run,edit,snooze,remove}: Actions & {item:Reminder}) {
  const action=(a:Action,label:string)=>void run(api.act(item,a),label);
  return <details className="action-menu" onClick={event=>{
    const button = (event.target as HTMLElement).closest('button');
    if (button) event.currentTarget.open = false;
  }}>
    <summary aria-label={`More actions for ${item.title}`}><Icon name="more" size={17}/></summary>
    <div className="menu">
      {!closed(item)&&<>
        <button onClick={()=>edit(item)}>Edit reminder…</button>
        <button onClick={()=>action({kind:'snooze',minutes:snooze},'Reminder snoozed')}>Snooze {snooze} min</button>
        {snooze!==30&&<button onClick={()=>action({kind:'snooze',minutes:30},'Snoozed for 30 minutes')}>Snooze 30 min</button>}
        {!!item.repeat&&<button onClick={()=>action({kind:'skip'},'Occurrence skipped')}>Skip occurrence</button>}
      </>}
      <button className="danger" onClick={()=>remove(item)}>Delete {item.repeat?'series':'reminder'}…</button>
    </div>
  </details>;
}

function Row({item,run,edit,snooze,remove,now}: Actions & {item:Reminder;now:number}) {
  const complete = item.state==='completed';
  const overdue = item.state==='overdue'||(!closed(item)&&item.due<now&&item.state!=='acknowledged');
  return <li className={`reminder-row ${complete?'done':''}`} onKeyDown={e=>{
    const node=e.target as HTMLElement;
    if(!node.classList.contains('row-title'))return;
    const row=e.currentTarget;
    if(e.key===' ') {
      e.preventDefault();
      void run(api.act(item,{kind:'complete'}),'Reminder completed');
    }
    if(e.key.toLowerCase()==='s'&&!e.ctrlKey&&!e.metaKey&&!e.altKey) {
      e.preventDefault();
      const menu=row.querySelector<HTMLDetailsElement>('details');
      if(menu){menu.open=true;menu.querySelector<HTMLButtonElement>('button')?.focus();}
    }
    if(['ArrowUp','ArrowDown','Home','End'].includes(e.key)){
      const buttons=[...document.querySelectorAll<HTMLButtonElement>('.reminder-row .row-title')];
      const index=buttons.indexOf(node as HTMLButtonElement);
      const next=e.key==='Home'?0:e.key==='End'?buttons.length-1:index+(e.key==='ArrowDown'?1:-1);
      if(buttons[next]){e.preventDefault();buttons[next].focus();}
    }
  }}>
    {closed(item)?<span className="check-mark" aria-label={item.state}><Icon name="check" size={15}/></span>:
      <button className="round-check" aria-label={`Complete ${item.title}`} onClick={()=>void run(api.act(item,{kind:'complete'}),'Reminder completed')}/>}
    <div className="row-copy">
      {closed(item)?<strong title={item.title}>{item.title}</strong>:<button className="row-title" title={item.title} onClick={()=>edit(item)}>{item.title}</button>}
      <span className="row-meta">{complete?`Done ${clock(item.closed_at ?? item.due)}`:overdue?`Due at ${clock(item.due)}`:dateLabel(item.due)}
        {item.repeat!==0&&` · ${repeats(item.repeat)}`}{item.retries>0&&` · ${item.retries} follow-up${item.retries===1?'':'s'}`}</span>
    </div>
    {overdue&&<span className="badge warning">Overdue</span>}
    {complete && item.closed_at!==null && now-item.closed_at<=300?
      <button className="ghost" onClick={()=>void run(api.act(item,{kind:'undo'}),'Completion undone')}>Undo</button>:
      <time className="row-time">{clock(item.due)}</time>}
    <ReminderActions item={item} run={run} edit={edit} snooze={snooze} remove={remove}/>
  </li>;
}

function upcomingGroups(items:Reminder[],now:number) {
  const start=new Date(now*1000);start.setHours(0,0,0,0);
  const limit=(days:number)=>{const d=new Date(start);d.setDate(d.getDate()+days);return d.getTime()/1000;};
  const tomorrow=limit(2);
  const daysToWeek=(7-start.getDay())%7+1;
  const week=limit(daysToWeek);
  const later=limit(daysToWeek+7);
  return [
    ['Tomorrow',items.filter(r=>r.due<tomorrow)],
    ['This week',items.filter(r=>r.due>=tomorrow&&r.due<week)],
    ['Next week',items.filter(r=>r.due>=Math.max(week,tomorrow)&&r.due<later)],
    ['Later',items.filter(r=>r.due>=later)],
  ] as const;
}

export function ReminderPage({page,snapshot,run,edit,remove,create}: Actions & {page:Page;snapshot:Snapshot;create:()=>void}) {
  const [query,setQuery] = useState('');
  const [repeatFilter,setRepeatFilter]=useState('all');
  const [statusFilter,setStatusFilter]=useState('all');
  const [activityFilter,setActivityFilter]=useState('All');
  const {items,now,settings}=snapshot;
  const live = items.filter(r=>!closed(r));
  const dueToday=live.filter(r=>sameDay(r.due,now)&&r.due>=now);
  const next=dueToday[0];
  const filter = (item:Reminder) => (item.title+' '+item.notes).toLowerCase().includes(query.toLowerCase())
    && (repeatFilter==='all'||(repeatFilter==='repeat')===!!item.repeat);
  const groups = page==='today' ? [
    ['Overdue',live.filter(r=>r.due<now&&r.state!=='acknowledged')],
    ['Later today',dueToday],
    ['Completed',items.filter(r=>r.state==='completed'&&sameDay(r.closed_at??r.due,now))],
  ] as const : page==='upcoming'?upcomingGroups(live.filter(r=>r.due>=now&&!sameDay(r.due,now)).filter(filter),now):
    [...new Set(items.filter(r=>r.state==='completed').map(r=>r.closed_at??r.due).sort((a,b)=>b-a).map(dateLabel))]
      .map(label=>[label,items.filter(r=>r.state==='completed'&&dateLabel(r.closed_at??r.due)===label)] as const);
  const series=new Map<number,Reminder>();
  for(const item of items) {
    const existing=series.get(item.series);
    if(!existing || closed(existing) || (!closed(item)&&item.state==='scheduled'&&existing.state!=='scheduled')) series.set(item.series,item);
  }
  const matching=[...series.values()].filter(filter).filter(r=>statusFilter==='all'||(statusFilter==='scheduled')===!closed(r));
  const log = snapshot.activity.filter(a=>activityFilter==='All'||a.kind===activityFilter);
  const actionProps={run,edit,snooze:settings.snooze,remove};
  return <>
    {page==='today'&&next&&<div className="next-up">
      <VoiceIndicator size={34} state={snapshot.voice_state==='speaking'?'speaking':'idle'}/>
      <div><small>Next up</small><strong>{next.title}</strong><small>{clock(next.due)} · {settings.paused_until&&settings.paused_until>now?'Paused':settings.speech&&next.spoken?'Spoken reminder':'Visual reminder'}</small></div>
      <button disabled={!snapshot.speech_supported} onClick={()=>void run(api.preview())}><Icon name="sound" size={15}/> Preview voice</button>
    </div>}
    {(page==='upcoming'||page==='all')&&<div className="toolbar">
      <label className="search-field"><Icon name="search" size={16}/><input id="reminder-search" type="search" aria-label="Search reminders" placeholder="Search reminders…" value={query} onChange={e=>setQuery(e.target.value)}/></label>
      {page==='all'&&<select aria-label="Status" value={statusFilter} onChange={e=>setStatusFilter(e.target.value)}><option value="all">All statuses</option><option value="scheduled">Active</option><option value="closed">Resolved</option></select>}
      <select aria-label="Repeat" value={repeatFilter} onChange={e=>setRepeatFilter(e.target.value)}><option value="all">Repeats: Any</option><option value="repeat">Repeating</option><option value="none">One-time</option></select>
    </div>}
    {page==='all' ? matching.length ? <table className="reminder-table">
      <thead><tr><th scope="col">Reminder</th><th scope="col">Next</th><th scope="col">Repeats</th><th scope="col"><span className="sr-only">Actions</span></th></tr></thead>
      <tbody>{matching.map(item=><tr key={item.series}>
        <th scope="row">{closed(item)?item.title:<button className="row-title" onClick={()=>edit(item)} title={item.title}>{item.title}</button>}</th>
        <td>{closed(item)?'—':`${date(item.due)} · ${clock(item.due)}`}</td><td>{repeats(item.repeat)}</td>
        <td><ReminderActions item={item} {...actionProps}/></td>
      </tr>)}</tbody>
    </table>:<Empty title={query?'No matching reminders':'No reminders yet'} create={create}/>:
    page==='activity'?<>
      <div className="chip-group">{['All','Due','Snoozed','Missed','Completed'].map(kind=><button key={kind} aria-pressed={activityFilter===kind} onClick={()=>setActivityFilter(kind)}>{kind==='Due'?'Due attempts':kind}</button>)}</div>
      {log.length?<div className="activity">{[...new Set(log.map(a=>dateLabel(a.at)))].map(day=><section key={day}><h2>{day}</h2><ul>{log.filter(a=>dateLabel(a.at)===day).map(a=><li key={a.id}>
        <time>{clock(a.at)}</time><Icon name={a.kind==='Completed'?'check':'activity'} size={15}/>
        <span><strong className={a.kind==='Missed'?'warning':a.kind==='Completed'?'success':''}>{a.kind}</strong> · {a.title}</span>
      </li>)}</ul></section>)}</div>:<Empty title={activityFilter==='All'?'No activity yet':'No matching activity'}/>}
    </>:groups.some(([,rows])=>rows.length)?groups.map(([label,rows])=>rows.length>0&&<section className="reminder-group" key={label} aria-label={label}>
      <h2 className={label==='Overdue'?'warning':''}>{label} <span>{rows.length}</span></h2>
      <ul>{rows.map(item=><Row key={item.id} item={item} now={now} {...actionProps}/>)}</ul>
    </section>):<Empty title={page==='completed'?'No completed reminders':query?'No matching reminders':page==='upcoming'?'Nothing upcoming':items.length?'Nothing left today':'No reminders yet'} create={page==='completed'?undefined:create}/>}
  </>;
}

function Empty({title,create}: {title:string;create?:()=>void}) {
  return <div className="empty"><h2>{title}</h2>{create&&<button className="primary" onClick={create}><Icon name="plus" size={16}/> New reminder</button>}</div>;
}
