import { Component, type ReactNode } from 'react';
import { createRoot } from 'react-dom/client';
import { App } from './app/App';
import '../design/tokens/design-tokens.css';
import './styles/app.css';

class Boundary extends Component<{ children: ReactNode },{ failed: boolean }> {
  state = { failed: false };
  static getDerivedStateFromError() { return { failed: true }; }
  render() {
    return this.state.failed ? <main className="boot"><h1>Brahm couldn’t open this view</h1>
      <button onClick={() => location.reload()}>Reload window</button></main> : this.props.children;
  }
}

createRoot(document.getElementById('root')!).render(<Boundary><App/></Boundary>);
