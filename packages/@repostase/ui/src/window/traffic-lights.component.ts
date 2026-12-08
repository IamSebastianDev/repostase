import { html, on } from '@grainular/nord';
import type { WindowControls } from './window-controls.js';
import './traffic-lights.component.css';

/** The close, minimize and full screen buttons of a frameless window. */
export const TrafficLights = ({ focused, close, minimize, enterFullscreen }: WindowControls) => html`
  <div class="traffic-lights" data-focused="${focused}">
    <button type="button" data-part="close" ${on('click', close)}></button>
    <button type="button" data-part="minimize" ${on('click', minimize)}></button>
    <button type="button" data-part="fullscreen" ${on('click', enterFullscreen)}></button>
  </div>
`;
