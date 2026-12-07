import type { WindowControls } from '@bytewinter/ui';
import { grain, readonly } from '@grainular/grains';
import { getCurrentWindow } from '@tauri-apps/api/window';

// There is one window for as long as the app runs, so its state lives at module
// level and its listeners are never taken off again.
const appWindow = getCurrentWindow();
const focused = grain(true);
const fullscreen = grain(false);

// Tauri has no event for full screen, but entering or leaving it resizes.
const readFullscreen = async () => fullscreen.set(await appWindow.isFullscreen());
void appWindow.onResized(readFullscreen);
void appWindow.onFocusChanged(({ payload }) => focused.set(payload));
void readFullscreen();

/** The app window, as its frame sees it. */
export const windowControls: WindowControls = {
  focused: readonly(focused),
  fullscreen: readonly(fullscreen),
  close: () => void appWindow.close(),
  minimize: () => void appWindow.minimize(),
  enterFullscreen: () => void appWindow.setFullscreen(true),
  toggleMaximize: () => void appWindow.toggleMaximize(),
  startDragging: () => void appWindow.startDragging(),
};
