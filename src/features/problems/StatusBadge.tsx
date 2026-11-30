import type { ProblemStatus } from "../../lib/api";
import { Badge } from "../../ui/Badge/Badge";
import { VerdictBadge } from "../../ui/VerdictBadge/VerdictBadge";

const labels: Record<ProblemStatus, string> = {
  attempted: "Attempted",
  solved: "Solved",
  broken: "Broken",
  repaired: "Repaired",
  mastered: "Mastered",
  retired: "Retired",
};

/** A problem's status. Gold only for Repaired, as the design system says. */
export function StatusBadge({ status }: { status: ProblemStatus }) {
  switch (status) {
    case "repaired":
      return <VerdictBadge verdict="repaired" />;
    case "broken":
      return <Badge icon="cross">{labels.broken}</Badge>;
    case "solved":
    case "mastered":
      return (
        <Badge tone="accent" icon="check">
          {labels[status]}
        </Badge>
      );
    default:
      return <Badge>{labels[status]}</Badge>;
  }
}
