import { Rating, useAttempt, useKeys } from "parameter";

// One button per option. The answer is a recall, and anything else is a miss. A digit
// picks the option in that place, which is the keyboard handed to this component.
export default function Pick({ options, answer }: { options: string[]; answer: string }) {
  const { submit, done } = useAttempt();
  const pick = (option: string) => submit(option === answer ? Rating.Good : Rating.Again);

  useKeys((event) => {
    const option = options[Number(event.key) - 1];
    if (done || !option) return false;
    pick(option);
    return true;
  });

  return (
    <div className="choices" role="group" aria-label="Choices">
      {options.map((option, n) => (
        <button key={option} type="button" disabled={done} onClick={() => pick(option)}>
          <kbd aria-hidden="true">{n + 1}</kbd>
          <span>{option}</span>
        </button>
      ))}
    </div>
  );
}
