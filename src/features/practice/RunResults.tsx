import type { RunReport, TestResult } from "../../lib/api";
import { Badge } from "../../ui/Badge/Badge";
import { TEST_STATUS_LABEL } from "./practiceMachine";
import "./RunResults.css";

function StatusBadge({ result }: { result: TestResult }) {
  const label = TEST_STATUS_LABEL[result.status];
  switch (result.status) {
    case "pass":
      return (
        <Badge tone="accent" icon="check">
          {label}
        </Badge>
      );
    case "slow":
      return <Badge icon="check">{label}</Badge>;
    default:
      return <Badge icon="cross">{label}</Badge>;
  }
}

function Block({ label, text }: { label: string; text: string }) {
  return (
    <div className="run-results__block">
      <h4>{label}</h4>
      <pre>{text === "" ? "(empty)" : text}</pre>
    </div>
  );
}

function TestRow({ result }: { result: TestResult }) {
  const showDetail = result.status !== "pass" && result.status !== "slow";
  return (
    <li className="run-results__test">
      <div className="run-results__head">
        <span className="run-results__name">Test {result.number}</span>
        <StatusBadge result={result} />
        <span className="run-results__time">{result.elapsedMs} ms</span>
      </div>
      {showDetail && (
        <div className="run-results__detail">
          <Block label="Input" text={result.input} />
          {result.expected !== null && (
            <Block label="Expected" text={result.expected} />
          )}
          {result.status !== "timeout" && (
            <Block label="Actual" text={result.actual} />
          )}
          {result.stderr !== "" && (
            <Block label="stderr" text={result.stderr} />
          )}
        </div>
      )}
    </li>
  );
}

/** One report: the compiler output, the reason runs are off, or each test. */
export function RunResults({ report }: { report: RunReport }) {
  switch (report.kind) {
    case "compileError":
      return (
        <section className="run-results" aria-label="Compile error">
          <h3>Compile error</h3>
          <pre className="run-results__compiler">{report.output}</pre>
        </section>
      );
    case "runsDisabled":
      return (
        <p className="run-results__off">Local runs are off: {report.reason}.</p>
      );
    case "results":
      return (
        <section className="run-results" aria-label="Test results">
          {report.results.length === 0 ? (
            <p className="run-results__off">
              No <code>N.in</code> files in the folder.
            </p>
          ) : (
            <ul className="run-results__list">
              {report.results.map((result) => (
                <TestRow key={result.number} result={result} />
              ))}
            </ul>
          )}
        </section>
      );
  }
}
