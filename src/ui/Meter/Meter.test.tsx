import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import { Meter } from "./Meter";

afterEach(cleanup);

function part(root: HTMLElement, cls: string): HTMLElement | null {
  return root.querySelector<HTMLElement>(`.ui-meter__${cls}`);
}

describe("Meter", () => {
  it("exposes the value and its text equivalent", () => {
    render(<Meter value={50} max={200} label="Level 50 of 200" />);
    const meter = screen.getByRole("meter", { name: "Level 50 of 200" });
    expect(meter.getAttribute("aria-valuenow")).toBe("50");
    expect(meter.getAttribute("aria-valuemin")).toBe("0");
    expect(meter.getAttribute("aria-valuemax")).toBe("200");
    expect(meter.getAttribute("aria-valuetext")).toBe("Level 50 of 200");
    expect(part(meter, "fill")?.style.width).toBe("25%");
  });

  it("places a reference tick on the same scale", () => {
    render(
      <Meter value={1000} min={800} max={1800} reference={1300} label="x" />,
    );
    const meter = screen.getByRole("meter");
    expect(part(meter, "fill")?.style.width).toBe("20%");
    expect(part(meter, "tick")?.style.left).toBe("50%");
  });

  it("clamps values outside the scale and omits the tick without a reference", () => {
    render(<Meter value={500} min={800} max={1800} label="x" />);
    const meter = screen.getByRole("meter");
    expect(meter.getAttribute("aria-valuenow")).toBe("800");
    expect(part(meter, "fill")?.style.width).toBe("0%");
    expect(part(meter, "tick")).toBeNull();
  });

  it("marks a muted meter", () => {
    render(<Meter value={1} max={2} label="x" muted />);
    expect(screen.getByRole("meter").className).toBe(
      "ui-meter ui-meter--muted",
    );
  });
});
