import type { ComponentType } from "react";

/** Fake backend: Tauri command name -> handler. Throw an ApiError to fail. */
export type Commands = Record<
  string,
  (args: Record<string, unknown>) => unknown
>;

export type Prototype = {
  /** The design question, one sentence. Shown in the bar. */
  question: string;
  /** Keyed by the `variant` URL param. */
  variants: Record<string, { name: string; Component: ComponentType }>;
  /** Keyed by the `data` URL param. The first is the default. */
  datasets: Record<string, Commands>;
};
