import { useAttempt } from "anneal";
import Listen from "./Listen";

// A listening question: play the notes, then pick what was heard. Picking the
// answer reports a pass, and picking anything else reports a miss.
export default function NameIt({ notes, options, answer }: { notes: number[]; options: string[]; answer: string }) {
  const { submit, done } = useAttempt();
  return (
    <div>
      <Listen notes={notes} />
      <div className="choices" role="group" aria-label="Choices">
        {options.map((option) => (
          <button key={option} type="button" disabled={done} onClick={() => submit(option === answer ? 1 : -1)}>
            {option}
          </button>
        ))}
      </div>
    </div>
  );
}
