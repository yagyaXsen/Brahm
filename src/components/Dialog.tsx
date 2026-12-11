import { useEffect, useRef, type ReactNode } from 'react';
import { Icon } from './Icons';

export function Dialog({ title, children, close, palette = false }: { title: string; children: ReactNode; close: () => void; palette?: boolean }) {
  const dialog = useRef<HTMLDialogElement>(null);
  useEffect(() => {
    const node = dialog.current;
    if (!node) return;
    const opener = document.activeElement;
    node.showModal();
    node.querySelector<HTMLElement>('[data-autofocus]')?.focus();
    return () => {
      node.close();
      if (opener instanceof HTMLElement && opener.isConnected) opener.focus();
    };
  }, []);
  return <dialog ref={dialog} className={palette ? 'dialog palette' : 'dialog'} aria-label={title}
    onCancel={(event) => { event.preventDefault(); close(); }}>
    <header className="dialog-heading"><h2>{title}</h2><button type="button" className="icon-button" aria-label="Close" onClick={close}><Icon name="close" /></button></header>
    {children}
  </dialog>;
}
