import type { Subscribable } from '@grainular/nord';

// The components only know this contract, never Tauri. That keeps them usable in
// any browser, which is where they are tested.
/** What a window frame needs to know about its window and may ask of it. */
export type WindowControls = {
  readonly focused: Subscribable<boolean>;
  readonly fullscreen: Subscribable<boolean>;
  readonly close: () => void;
  readonly minimize: () => void;
  readonly enterFullscreen: () => void;
  readonly toggleMaximize: () => void;
  readonly startDragging: () => void;
};
