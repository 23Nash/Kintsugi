// PROTOTYPE, throwaway. Replace this sample: it proves the host runs a real
// screen against fake commands.
import { HealthCard } from "../src/features/health/HealthCard";
import type { Prototype } from "./types";

export const prototype: Prototype = {
  question: "Does the host run a real screen without a backend?",
  variants: {
    A: { name: "The health card", Component: HealthCard },
    B: {
      name: "Twice on one page",
      Component: () => (
        <>
          <HealthCard />
          <HealthCard />
        </>
      ),
    },
  },
  datasets: {
    ready: { health: () => ({ appliedMigrations: 7 }) },
    loading: { health: () => new Promise(() => {}) },
    failed: {
      health: () => {
        throw { kind: "database", message: "database is locked" };
      },
    },
  },
};
