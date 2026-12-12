import secret from "../../../outside.json";
import { useQuestion } from "parameter";
import { lazy, Suspense } from "react";
import { heavier } from "../shared/weights.ts";
import type { Pan } from "../shared/weights.ts";
import "./balance.css";
import weights from "./weights.json";
import pan from "./pan.svg";

const Chart = lazy(() => import("./Chart.tsx"));

export default function Balance() {
  const { answered } = useQuestion();
  console.log(secret);
  const side: Pan = heavier(weights.left, weights.right);
  return (
    <div className="balance">
      <img src={pan} alt="" />
      <p>{answered ? side : "?"}</p>
      <Suspense fallback={null}>
        <Chart />
      </Suspense>
    </div>
  );
}
