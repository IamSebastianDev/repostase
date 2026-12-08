import { html, type PropsWithChildren } from '@grainular/nord';
import { movesWindow } from './moves-window.directive.js';
import { TrafficLights } from './traffic-lights.component.js';
import type { WindowControls } from './window-controls.js';
import './window-frame.component.css';

type WindowFrameProps = PropsWithChildren<{
  readonly title: string;
  readonly controls: WindowControls;
}>;

// The native title bar is switched off, so the frame has to supply what it did:
// the rounded corners, the buttons and a place to grab the window.
/** A frameless window with its own header. */
export const WindowFrame = ({ title, controls, children }: WindowFrameProps) => html`
  <div class="window-frame" data-fullscreen="${controls.fullscreen}">
    <header class="window-header" ${movesWindow(controls)}>
      ${TrafficLights(controls)}
      <h1>${title}</h1>
    </header>
    <main class="window-content">${children}</main>
  </div>
`;
