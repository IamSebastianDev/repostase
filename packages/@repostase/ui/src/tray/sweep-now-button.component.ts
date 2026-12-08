import { derived, grain } from '@grainular/grains';
import { html, on } from '@grainular/nord';
import '../shared/button.css';

type SweepNowButtonProps = {
  /** What would go, as shown to the user. */
  readonly amount: string;
  readonly disabled: boolean;
  readonly onConfirm: () => void;
};

// Deletion is permanent and the popover has no review, so one stray click must not
// be enough. The first one only asks.
/** A sweep button that has to be clicked twice. */
export const SweepNowButton = ({ amount, disabled, onConfirm }: SweepNowButtonProps) => {
  const asking = grain(false);
  const click = () => {
    if (!asking()) return asking.set(true);

    asking.set(false);
    onConfirm();
  };

  return html`
    <button
      type="button"
      class="button flex-1"
      data-variant="primary"
      data-part="sweep-now"
      disabled="${disabled}"
      ${on('click', click)}
    >
      ${derived(asking, (value) => (value ? `Delete ${amount}?` : 'Sweep now'))}
    </button>
  `;
};
