// PROTOTYPE host: renders one variant against one dataset in an iframe the
// size of the app window. Every choice is a URL param, so any view is a link:
//   ?variant=B&data=failed&theme=dark&size=min
// This file runs twice: as the host page with the bar, and inside the iframe,
// where it renders the variant.
import { mockIPC, mockWindows } from "@tauri-apps/api/mocks";
import { useEffect, useRef, useState } from "react";
import { createRoot, type Root } from "react-dom/client";
import tauriConf from "../src-tauri/tauri.conf.json";
import "../src/ui/tokens.css";
import "../src/ui/base.css";
import { applyTheme, type Theme } from "../src/ui/theme";
import "./host.css";
import { prototype } from "./prototype";

// The iframe keeps its name when a link inside it navigates.
const FRAME_NAME = "prototype-frame";
const inFrame = window.name === FRAME_NAME;
const hostPage = inFrame ? window.parent : window;

const appWindow = tauriConf.app.windows[0];
const sizes: Record<string, { width: number; height: number } | undefined> = {
  window: { width: appWindow.width, height: appWindow.height },
  min: { width: appWindow.minWidth, height: appWindow.minHeight },
  full: undefined,
};

// Allowed values per URL param. The first is the default.
const options = {
  variant: Object.keys(prototype.variants),
  data: Object.keys(prototype.datasets),
  theme: ["system", "light", "dark"],
  size: Object.keys(sizes),
};
type Param = keyof typeof options;
type View = Record<Param, string>;
const params = Object.keys(options) as Param[];

function readView() {
  const search = new URLSearchParams(hostPage.location.search);
  const view = {} as View;
  const unknown: string[] = [];
  for (const param of params) {
    const value = search.get(param);
    const known = value === null || options[param].includes(value);
    if (!known) unknown.push(`${param}=${value}`);
    view[param] = value !== null && known ? value : options[param][0];
  }
  return { view, unknown };
}

function cycled(step: number): Partial<View> {
  const keys = options.variant;
  const i = keys.indexOf(readView().view.variant) + step + keys.length;
  return { variant: keys[i % keys.length] };
}

function renderVariant(root: Root) {
  const { view } = readView();
  mockWindows("main");
  mockIPC(
    (command, args) => {
      const handler = prototype.datasets[view.data][command];
      if (!handler) {
        const message = `dataset "${view.data}" has no "${command}" command`;
        console.error(message);
        throw { kind: "internal", message };
      }
      return handler((args ?? {}) as Record<string, unknown>);
    },
    { shouldMockEvents: true },
  );
  applyTheme(view.theme as Theme);
  const { Component } = prototype.variants[view.variant];
  root.render(<Component />);
}

function Host() {
  const [{ view, unknown }, setState] = useState(readView);
  const frame = useRef<HTMLIFrameElement>(null);

  function show(change: Partial<View>) {
    const next = { ...readView().view, ...change };
    history.replaceState(null, "", `?${new URLSearchParams(next)}`);
    setState(readView());
  }

  // [ and ]: the app itself binds arrows, digits, J, K and Enter.
  function onKey(e: KeyboardEvent) {
    if ((e.target as Element).closest("input, textarea, select")) return;
    if (e.key === "[") show(cycled(-1));
    if (e.key === "]") show(cycled(1));
  }

  useEffect(() => {
    addEventListener("keydown", onKey);
    return () => removeEventListener("keydown", onKey);
  });

  useEffect(() => {
    for (const param of unknown) console.error(`no such choice: ${param}`);
  }, [unknown]);

  useEffect(() => {
    const root = frame.current?.contentDocument?.documentElement;
    if (root) applyTheme(view.theme as Theme, root);
  }, [view.theme]);

  return (
    <div className="proto">
      <div className="proto__stage">
        {/* A new variant or dataset starts from a fresh page. */}
        <iframe
          key={`${view.variant}/${view.data}`}
          ref={frame}
          className="proto__frame"
          name={FRAME_NAME}
          title={`Variant ${view.variant}`}
          // Browsers refuse an iframe whose URL equals its parent's.
          src="?frame"
          style={sizes[view.size]}
          onLoad={(e) => {
            const inner = e.currentTarget.contentWindow;
            inner?.addEventListener("keydown", onKey);
            // The app's keys work at once, unless the owner is in the bar.
            if (!document.activeElement?.closest(".proto__bar")) inner?.focus();
          }}
        />
      </div>
      <footer className="proto__bar">
        {options.variant.map((key) => (
          <button
            key={key}
            aria-pressed={key === view.variant}
            onClick={() => show({ variant: key })}
          >
            {key}: {prototype.variants[key].name}
          </button>
        ))}
        {(["data", "theme", "size"] as const).map((param) => (
          <label key={param}>
            {param}{" "}
            <select
              value={view[param]}
              onChange={(e) => show({ [param]: e.target.value })}
            >
              {options[param].map((option) => (
                <option key={option}>{option}</option>
              ))}
            </select>
          </label>
        ))}
        {unknown.length > 0 && (
          <strong role="alert" className="proto__unknown">
            No such choice: {unknown.join(", ")}
          </strong>
        )}
        <span className="proto__question">{prototype.question}</span>
      </footer>
    </div>
  );
}

// A hot update runs this file again: reuse the root it made the first time.
const hot = import.meta.hot?.data ?? {};
hot.root ??= createRoot(document.getElementById("root") as HTMLElement);
if (inFrame) renderVariant(hot.root as Root);
else (hot.root as Root).render(<Host />);
