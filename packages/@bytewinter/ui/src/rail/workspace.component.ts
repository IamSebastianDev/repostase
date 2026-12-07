import { html, type PropsWithChildren } from '@grainular/nord';
import { Rail, type RailProps } from './rail.component.js';

/** A screen of the app with the navigation beside it. */
export const Workspace = ({ children, ...rail }: PropsWithChildren<RailProps>) => html`
  <div class="bg-chrome flex h-full min-h-0">
    ${Rail(rail)}
    <div
      class="bg-canvas border-line flex min-h-0 min-w-0 flex-1 flex-col overflow-auto overscroll-none rounded-tl-lg border-t border-l"
    >
      ${children}
    </div>
  </div>
`;
