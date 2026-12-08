import { on } from '@grainular/nord';
import type { WindowControls } from './window-controls.js';

/** Lets the element drag the window, and maximize it on a double click. */
export const movesWindow = ({ startDragging, toggleMaximize }: WindowControls) =>
  on('mousedown', ({ button, detail, target }) => {
    // Only the primary button moves a window, and a press on a button is meant
    // for that button.
    if (button !== 0 || (target as Element).closest('button')) return;

    // A native drag swallows what follows it, so the second press of a double
    // click is told apart here rather than through a `dblclick` event.
    const act = detail === 2 ? toggleMaximize : startDragging;
    act();
  });
