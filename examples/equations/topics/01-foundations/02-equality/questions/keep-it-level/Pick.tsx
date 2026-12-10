import { useAttempt } from "anneal";

// One button per option. The answer is a pass, and anything else is a miss.
export default function Pick({ options, answer }: { options: string[]; answer: string }) {
  const { submit, done } = useAttempt();
  return (
    <div className="choices" role="group" aria-label="Choices">
      {options.map((option) => (
        <button key={option} type="button" disabled={done} onClick={() => submit(option === answer ? 1 : -1)}>
          {option}
        </button>
      ))}
    </div>
  );
}
