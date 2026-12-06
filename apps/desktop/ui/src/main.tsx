import React from 'react';
import ReactDOM from 'react-dom/client';
import App from './App';
import './styles/tokens.css';

class WorkspaceBoundary extends React.Component<React.PropsWithChildren, { failed: boolean }> {
  state = { failed: false };

  static getDerivedStateFromError() {
    return { failed: true };
  }

  render() {
    if (this.state.failed) {
      return (
        <main className="mp-main">
          <div className="mp-error-banner" role="alert">
            <p>The workspace could not open this view.</p>
            <button className="mp-btn mp-btn-primary" onClick={() => window.location.reload()}>
              Reload workspace
            </button>
          </div>
        </main>
      );
    }
    return this.props.children;
  }
}

ReactDOM.createRoot(document.getElementById('root')!).render(
  <React.StrictMode>
    <WorkspaceBoundary><App /></WorkspaceBoundary>
  </React.StrictMode>
);
