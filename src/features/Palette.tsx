import { useState } from 'react';
import { Dialog } from '../components/Dialog';
import { Icon } from '../components/Icons';

export interface Entry { name:string; icon:string; select:()=>void }
export function Palette({entries,close,create}: {entries:Entry[];close:()=>void;create:(title:string)=>void}) {
  const [query,setQuery]=useState('');
  const [index,setIndex]=useState(0);
  const items=entries.filter(entry=>entry.name.toLowerCase().includes(query.trim().toLowerCase())).slice(0,30);
  const select=(entry:Entry)=>{close();entry.select();};
  return <Dialog title="Command palette" close={close} palette>
    <div className="palette-search"><Icon name="search"/><input data-autofocus role="combobox" aria-label="Search commands and reminders" aria-expanded="true" aria-controls="palette-options" aria-activedescendant={items.length?`command-${index}`:undefined}
      placeholder="Search commands and reminders…" value={query} onChange={e=>{setQuery(e.target.value);setIndex(0);}}
      onKeyDown={e=>{
        if(e.key==='ArrowDown'||e.key==='ArrowUp'){
          e.preventDefault();
          if(items.length) {
            const next=(index+(e.key==='ArrowDown'?1:-1)+items.length)%items.length;
            setIndex(next);document.getElementById(`command-${next}`)?.scrollIntoView({block:'nearest'});
          }
        }
        if(e.key==='Enter'){e.preventDefault();if(items[index])select(items[index]);else if(query.trim()){close();create(query.trim());}}
      }}/></div>
    <div className="palette-results" id="palette-options" role="listbox">{items.map((entry,i)=>
      <div className="palette-option" id={`command-${i}`} role="option" aria-selected={i===index} key={i} onMouseDown={e=>e.preventDefault()} onClick={()=>select(entry)}><Icon name={entry.icon} size={16}/>{entry.name}</div>)}</div>
    {!items.length&&<p className="palette-empty">No commands match. Press Enter to create a reminder.</p>}
    <footer><span className="mono push">↑↓ to move · ↵ to run</span><span>{items.length} results</span></footer>
  </Dialog>;
}
