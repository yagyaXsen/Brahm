/*
 * Brahm design prototype — local preview runtime ("dc-lite").
 *
 * DESIGN PROTOTYPE ONLY. Not production application code.
 *
 * The boards in this folder were authored in the Claude "Design" canvas, whose
 * real runtime is not distributable. This file is a small, dependency-free
 * re-implementation of the subset of that format the Brahm boards use, so the
 * boards can be opened locally (served over http) and inspected by Codex:
 *
 *   <x-dc> ... </x-dc>                 board markup (template)
 *   <helmet>                           moved into <head> once
 *   {{ path }}                         dotted lookup into renderVals()
 *   attr="{{ path }}"                  raw value (number, function, object)
 *   attr="a {{ p }} b"                 interpolated string
 *   onClick / onChange / onKeyDown     event handlers (functions from renderVals)
 *   <sc-for list as>                   repeat, exposes item and $index
 *   <sc-if value>                      conditional
 *   <dc-import name="X" prop="...">    mounts sibling X.dc.html with props
 *   <script data-dc-script>            class Component extends DCLogic { renderVals() }
 *
 * Differences from the canvas runtime: every setState re-renders the whole
 * board (fine for previews), and focus is restored by aria-label/id.
 */
(function () {
  'use strict';

  class DCLogic {
    constructor(props) { this.props = props || {}; this.state = {}; this.__rerender = null; }
    setState(patch) {
      const next = typeof patch === 'function' ? patch(this.state, this.props) : patch;
      this.state = Object.assign({}, this.state, next);
      if (this.__rerender) this.__rerender();
    }
    forceUpdate() { if (this.__rerender) this.__rerender(); }
    renderVals() { return {}; }
  }
  window.DCLogic = DCLogic;

  const HOLE = /\{\{\s*([^}]+?)\s*\}\}/g;
  const WHOLE = /^\s*\{\{\s*([^}]+?)\s*\}\}\s*$/;
  const EVENTS = { onclick: 'click', onchange: 'input', oninput: 'input', onkeydown: 'keydown', onkeyup: 'keyup', onfocus: 'focus', onblur: 'blur', onmouseenter: 'mouseenter', onmouseleave: 'mouseleave' };
  const registry = {}; // name -> { template, logicClass, helmet }
  const helmetsApplied = new Set();

  function lookup(path, scope) {
    path = path.trim();
    if (path === 'true') return true;
    if (path === 'false') return false;
    if (path === 'null') return null;
    if (/^-?\d+(\.\d+)?$/.test(path)) return Number(path);
    if (/^'.*'$|^".*"$/.test(path)) return path.slice(1, -1);
    let cur = scope;
    for (const key of path.split('.')) {
      if (cur == null) return undefined;
      cur = cur[key];
    }
    return cur;
  }
  function interp(str, scope) {
    return str.replace(HOLE, (_, p) => { const v = lookup(p, scope); return v == null ? '' : String(v); });
  }
  function camel(name) { return name.replace(/-([a-z])/g, (_, c) => c.toUpperCase()); }

  function parseDoc(html) {
    const doc = new DOMParser().parseFromString(html, 'text/html');
    const xdc = doc.querySelector('x-dc');
    const script = doc.querySelector('script[data-dc-script]');
    let logicClass = class extends DCLogic {};
    let defaults = {};
    if (script) {
      try { logicClass = new Function('DCLogic', script.textContent + '\n;return Component;')(DCLogic); }
      catch (e) { console.error('[dc-lite] logic failed to compile', e); }
      try {
        const raw = JSON.parse(script.getAttribute('data-props') || '{}');
        for (const k of Object.keys(raw)) if (k[0] !== '$' && raw[k] && 'default' in raw[k]) defaults[k] = raw[k].default;
      } catch (e) { /* tweak defaults are optional */ }
    }
    const helmet = xdc ? xdc.querySelector('helmet') : null;
    return { template: xdc, logicClass, helmet, defaults };
  }

  function applyHelmet(name, helmet) {
    if (!helmet || helmetsApplied.has(name)) return;
    helmetsApplied.add(name);
    for (const child of Array.from(helmet.children)) document.head.appendChild(document.importNode(child, true));
  }

  async function loadComponent(name, base) {
    if (registry[name]) return registry[name];
    const res = await fetch(new URL(name + '.dc.html', base));
    const entry = parseDoc(await res.text());
    registry[name] = entry;
    await preloadImports(entry.template, base);
    return entry;
  }
  async function preloadImports(root, base) {
    if (!root) return;
    const names = new Set(Array.from(root.querySelectorAll('dc-import')).map((n) => n.getAttribute('name')));
    for (const n of names) await loadComponent(n, base);
  }

  function renderChildren(parent, out, scope) {
    for (const child of Array.from(parent.childNodes)) renderNode(child, out, scope);
  }

  function renderNode(node, out, scope) {
    if (node.nodeType === 3) { out.appendChild(document.createTextNode(interp(node.nodeValue, scope))); return; }
    if (node.nodeType !== 1) return;
    const tag = node.localName;
    if (tag === 'helmet' || tag === 'script') return;
    if (tag === 'sc-for') {
      const list = lookup((node.getAttribute('list') || '').replace(HOLE, '$1'), scope) || [];
      const as = node.getAttribute('as') || 'item';
      Array.from(list).forEach((item, i) => renderChildren(node, out, Object.assign(Object.create(scope), { [as]: item, $index: i })));
      return;
    }
    if (tag === 'sc-if') {
      const raw = node.getAttribute('value') || '';
      const m = raw.match(WHOLE);
      if (m ? lookup(m[1], scope) : raw) renderChildren(node, out, scope);
      return;
    }
    if (tag === 'dc-import') { renderImport(node, out, scope); return; }

    const el = node.namespaceURI === 'http://www.w3.org/2000/svg'
      ? document.createElementNS(node.namespaceURI, node.localName)
      : document.createElement(node.localName);
    for (const attr of Array.from(node.attributes)) {
      const name = attr.name;
      const val = attr.value;
      const whole = val.match(WHOLE);
      if (EVENTS[name.toLowerCase()]) {
        const fn = whole ? lookup(whole[1], scope) : null;
        if (typeof fn === 'function') el.addEventListener(EVENTS[name.toLowerCase()], fn);
        continue;
      }
      if (whole) {
        const v = lookup(whole[1], scope);
        if (v === false || v == null) continue;
        if (name === 'value' && 'value' in el) { el.value = String(v); el.setAttribute('value', String(v)); continue; }
        el.setAttribute(name, v === true ? '' : String(v));
      } else {
        el.setAttribute(name, val.indexOf('{{') >= 0 ? interp(val, scope) : val);
      }
    }
    renderChildren(node.localName === 'template' ? node.content : node, el, scope);
    out.appendChild(el);
  }

  function renderImport(node, out, scope) {
    const name = node.getAttribute('name');
    const entry = registry[name];
    if (!entry || !entry.template) return;
    applyHelmet(name, entry.helmet);
    const props = Object.assign({}, entry.defaults);
    for (const attr of Array.from(node.attributes)) {
      if (attr.name === 'name' || attr.name.startsWith('hint-')) continue;
      const whole = attr.value.match(WHOLE);
      props[camel(attr.name)] = whole ? lookup(whole[1], scope) : (attr.value.indexOf('{{') >= 0 ? interp(attr.value, scope) : attr.value);
    }
    const inst = new entry.logicClass(props);
    const host = document.createElement('div');
    host.style.display = 'contents';
    host.setAttribute('data-dc-component', name);
    const draw = () => {
      host.textContent = '';
      renderChildren(entry.template, host, inst.renderVals() || {});
    };
    inst.__rerender = draw;
    draw();
    out.appendChild(host);
  }

  async function boot() {
    const xdc = document.querySelector('x-dc');
    const script = document.querySelector('script[data-dc-script]');
    if (!xdc) return;
    const base = document.baseURI;
    const entry = parseDoc('<x-dc>' + xdc.innerHTML + '</x-dc>' + (script ? script.outerHTML : ''));
    // Parse the board from its own source so attribute names keep their case.
    try {
      const src = await (await fetch(location.href)).text();
      Object.assign(entry, parseDoc(src));
    } catch (e) { /* fall back to the live DOM copy */ }
    applyHelmet('__board__', entry.helmet);
    await preloadImports(entry.template, base);
    const mount = document.createElement('div');
    mount.setAttribute('data-dc-root', '');
    mount.style.display = 'contents';
    xdc.replaceWith(mount);
    const inst = new entry.logicClass(Object.assign({}, entry.defaults));
    const draw = () => {
      const active = document.activeElement;
      const key = active && (active.id || active.getAttribute('aria-label'));
      const sel = active && 'selectionStart' in active ? [active.selectionStart, active.selectionEnd] : null;
      mount.textContent = '';
      renderChildren(entry.template, mount, inst.renderVals() || {});
      if (key) {
        const again = mount.querySelector('#' + CSS.escape(key)) || mount.querySelector('[aria-label="' + key.replace(/"/g, '\\"') + '"]');
        if (again) { again.focus(); if (sel && 'setSelectionRange' in again) try { again.setSelectionRange(sel[0], sel[1]); } catch (e) { /* not a text field */ } }
      }
    };
    inst.__rerender = draw;
    draw();
    document.documentElement.setAttribute('data-dc-ready', '');
  }

  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', boot);
  else boot();
})();
