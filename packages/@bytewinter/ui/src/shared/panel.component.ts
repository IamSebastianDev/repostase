import { html, type PropsWithChildren } from '@grainular/nord';

/** A dialog in the middle of the window, for the steps that show one thing. */
export const Panel = ({ children }: PropsWithChildren) => html`
  <section class="grid min-h-full place-items-center p-6">
    <div class="bg-chrome border-line-strong grid w-full max-w-md grid-cols-1 gap-3 rounded-xl border p-5">
      ${children}
    </div>
  </section>
`;
