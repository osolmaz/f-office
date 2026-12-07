/** What the agent pill shows: the strongest state over all connected agents. */
export type AgentActivity = "none" | "idle" | "reading" | "editing";

/** A "reading" state shows only after it lasted this long, so a short read never flashes. */
export const READING_DEBOUNCE_MS = 300;

/** Every shown state stays at least this long before the pill changes again. */
export const MIN_DWELL_MS = 600;

/** The strongest agent state: editing, then reading, then idle; `none` with no agent. */
export function strongestActivity(states: readonly string[]): AgentActivity {
  if (states.length === 0) {
    return "none";
  }
  if (states.includes("editing")) {
    return "editing";
  }
  if (states.includes("reading")) {
    return "reading";
  }
  return "idle";
}

export interface SteadyInput {
  /** The state that the pill shows now, and since when (epoch ms). */
  readonly shown: AgentActivity;
  readonly shownSince: number;
  /** The state that the server reports now, and since when (epoch ms). */
  readonly raw: AgentActivity;
  readonly rawSince: number;
  readonly now: number;
}

export interface SteadyStep {
  readonly shown: AgentActivity;
  /** Milliseconds until the step must run again, or null when the pill is settled. */
  readonly recheckInMs: number | null;
}

/**
 * One step of the pill's timing: the reported state replaces the shown one only after the shown
 * one stayed {@link MIN_DWELL_MS}, and a reported "reading" only after it lasted
 * {@link READING_DEBOUNCE_MS}. Short tool calls therefore never make the pill flicker.
 */
export function steadyStep({ shown, shownSince, raw, rawSince, now }: SteadyInput): SteadyStep {
  if (raw === shown) {
    return { shown, recheckInMs: null };
  }
  let readyAt = shownSince + MIN_DWELL_MS;
  if (raw === "reading") {
    readyAt = Math.max(readyAt, rawSince + READING_DEBOUNCE_MS);
  }
  if (now >= readyAt) {
    return { shown: raw, recheckInMs: null };
  }
  return { shown, recheckInMs: readyAt - now };
}
