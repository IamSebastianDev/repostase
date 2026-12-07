import { html } from '@grainular/nord';

/** The frame of the dashboard window. */
export const App = () => html`
  <main class="grid min-h-dvh place-content-center gap-1 text-center">
    <h1 class="m-0 text-xl font-semibold">Bytewinter</h1>
    <p class="text-muted m-0 text-sm">Nothing scanned yet.</p>
  </main>
`;
