/** A folder the user added to the allowlist. */
export type CustomRule = {
  readonly directory: string;
  /** The file that has to sit next to it. */
  readonly marker: string;
};

/** The user's changes to what counts as build output. */
export type Rules = {
  /** Built-in toolchains switched on or off, by name. */
  readonly toggled: Readonly<Record<string, boolean>>;
  readonly custom: readonly CustomRule[];
};

/** A built-in toolchain and whether it is on. */
export type RuleChoice = {
  readonly name: string;
  readonly markers: readonly string[];
  readonly directories: readonly string[];
  readonly enabled: boolean;
};

/** What the user chose, as the core stores it. */
export type Settings = {
  readonly staleAfterDays: number;
  readonly scanEveryHours: number;
  readonly mode: 'review' | 'automatic';
  readonly paused: boolean;
  readonly rules: Rules;
  /** Application that opens repositories; empty picks an installed one. */
  readonly editor: string;
  /** Name of the colour theme. */
  readonly theme: string;
};
