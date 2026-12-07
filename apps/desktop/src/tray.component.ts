import { TrayPopover } from '@bytewinter/ui';
import { derived } from '@grainular/grains';
import { $render, html } from '@grainular/nord';
import { trayPopover } from './state/tray.js';

const { view, sweepNow, review, open, quit } = trayPopover;
const actions = { onSweepNow: sweepNow, onReview: review, onOpen: open, onQuit: quit };

/** The window behind the menu bar icon. */
export const TrayApp = () => html`${$render(derived(view, (current) => TrayPopover({ ...current, ...actions })))}`;
