import { useEffect, useState } from "react";
import {
  onPracticeReceived,
  onPracticeRejected,
  type Folder,
} from "../../lib/api";

/** The latest thing the Companion listener reported. `seq` grows with each one. */
export type PracticeIncoming = { seq: number } & (
  { kind: "received"; folder: Folder } | { kind: "rejected"; message: string }
);

/** Subscribes for the app's lifetime, so a message shows on any screen. */
export function usePracticeEvents(): PracticeIncoming | null {
  const [incoming, setIncoming] = useState<PracticeIncoming | null>(null);

  useEffect(() => {
    let cancelled = false;
    const unlisten: (() => void)[] = [];
    function keep(pending: Promise<() => void>) {
      pending.then(
        (stop) => {
          if (cancelled) stop();
          else unlisten.push(stop);
        },
        () => {},
      );
    }
    keep(
      onPracticeReceived((folder) =>
        setIncoming((prev) => ({
          seq: (prev?.seq ?? 0) + 1,
          kind: "received",
          folder,
        })),
      ),
    );
    keep(
      onPracticeRejected((message) =>
        setIncoming((prev) => ({
          seq: (prev?.seq ?? 0) + 1,
          kind: "rejected",
          message,
        })),
      ),
    );
    return () => {
      cancelled = true;
      unlisten.forEach((stop) => stop());
    };
  }, []);

  return incoming;
}
