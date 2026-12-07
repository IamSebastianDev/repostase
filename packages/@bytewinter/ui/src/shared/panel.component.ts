import { html, type PropsWithChildren } from '@grainular/nord';

/** A card in the middle of the window, for the steps that show one thing. */
export const Panel = ({ children }: PropsWithChildren) => html`
  <section class="grid min-h-full place-items-center p-7">
    <div class="bg-sunken border-line grid w-full max-w-md grid-cols-1 gap-4 rounded-xl border p-6">${children}</div>
  </section>
`;
