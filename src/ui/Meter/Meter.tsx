import "./Meter.css";

export type MeterProps = {
  value: number;
  /** Scale start; defaults to 0. */
  min?: number;
  max: number;
  /** A tick on the same scale, for a value to compare against. */
  reference?: number;
  /** Text equivalent for screen readers. */
  label: string;
  /** Dim the bar, for values with little data behind them. */
  muted?: boolean;
};

function fraction(value: number, min: number, max: number): number {
  if (max <= min) return 0;
  return Math.min(1, Math.max(0, (value - min) / (max - min)));
}

export function Meter({
  value,
  min = 0,
  max,
  reference,
  label,
  muted = false,
}: MeterProps) {
  return (
    <div
      className={muted ? "ui-meter ui-meter--muted" : "ui-meter"}
      role="meter"
      aria-valuemin={min}
      aria-valuemax={max}
      aria-valuenow={Math.min(max, Math.max(min, value))}
      aria-valuetext={label}
      aria-label={label}
    >
      <div
        className="ui-meter__fill"
        style={{ width: `${fraction(value, min, max) * 100}%` }}
      />
      {reference !== undefined && (
        <div
          className="ui-meter__tick"
          style={{ left: `${fraction(reference, min, max) * 100}%` }}
        />
      )}
    </div>
  );
}
