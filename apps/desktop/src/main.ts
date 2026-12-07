import '@bytewinter/ui/theme.css';
import { mount } from '@grainular/nord';
import { getCurrentWindow } from '@tauri-apps/api/window';

// Both windows load this page. Each one imports only its own side, because the
// state modules start listening and loading as soon as they are imported.
const windows = {
  main: () => import('./app.component.js').then((module) => module.App),
  tray: () => import('./tray.component.js').then((module) => module.TrayApp),
};

const { label } = getCurrentWindow();
const component = await windows[label as keyof typeof windows]();

mount(component, { to: document.querySelector('#app') });
