import React from 'react';
import { createRoot } from 'react-dom/client';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { platform } from '@tauri-apps/plugin-os';
import App from './App';
import StilApp from './stilapp/StilApp';
import ViewerWindow from './window/ViewerWindow';
import { installFrontendLogBridge } from './utils/frontendLogBridge';
import { initDisplayScale } from './utils/displayScale';
import './styles.css';

installFrontendLogBridge();
initDisplayScale();

const isViewerWindow = getCurrentWindow().label === 'viewer';

// On a phone the program is the Stil-App: only the looks, nothing else of the
// editor. VITE_STIL_APP=1 shows the same screen on a computer for testing.
const isStilApp = (() => {
  if (import.meta.env.VITE_STIL_APP === '1') return true;
  try {
    return platform() === 'android';
  } catch {
    return false;
  }
})();

const root = createRoot(document.getElementById('root')!);
root.render(
  <React.StrictMode>{isViewerWindow ? <ViewerWindow /> : isStilApp ? <StilApp /> : <App />}</React.StrictMode>,
);
