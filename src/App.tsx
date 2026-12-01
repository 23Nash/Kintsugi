import { lazy, Suspense } from "react";
import { AppShell } from "./features/shell/AppShell";

// Dev-only design system review at ?design=1. In a production build
// import.meta.env.DEV is false, so the page and its import are dropped.
const DesignPage = import.meta.env.DEV
  ? lazy(() =>
      import("./features/design/DesignPage").then((m) => ({
        default: m.DesignPage,
      })),
    )
  : null;

function wantsDesign(): boolean {
  return new URLSearchParams(window.location.search).get("design") === "1";
}

export default function App() {
  if (DesignPage && wantsDesign()) {
    return (
      <Suspense fallback={null}>
        <DesignPage />
      </Suspense>
    );
  }
  return <AppShell />;
}
