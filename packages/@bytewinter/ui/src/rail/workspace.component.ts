import { html, type PropsWithChildren } from '@grainular/nord';
import { Rail, type RailProps } from './rail.component.js';

/** A screen of the app with the rail beside it. */
export const Workspace = ({ children, ...rail }: PropsWithChildren<RailProps>) => html`
  <div class="flex h-full min-h-0">
    ${Rail(rail)}
    <div class="flex min-h-0 min-w-0 flex-1 flex-col overflow-auto overscroll-none">${children}</div>
  </div>
`;
