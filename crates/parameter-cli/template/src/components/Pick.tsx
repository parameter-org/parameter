import { useKeys, useQuestion } from "parameter";

// One button per option. The right one scores 1 and any other 0, and the option picked is
// the response, for the log. A digit picks the option in that place.
export default function Pick({ options, correct }: { options: string[]; correct: string }) {
  const { answer, answered } = useQuestion();
  const pick = (option: string) => answer({ score: option === correct ? 1 : 0, response: option });

  useKeys((event) => {
    const option = options[Number(event.key) - 1];
    if (answered || !option) return;
    pick(option);
    event.preventDefault();
  });

  return (
    <p>
      {options.map((option) => (
        <button key={option} type="button" disabled={answered} onClick={() => pick(option)}>
          {option}
        </button>
      ))}
    </p>
  );
}
