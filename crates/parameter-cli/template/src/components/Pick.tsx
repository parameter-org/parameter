import { useAttempt, useKeys } from "parameter";

// One button per option. The right one scores 1 and any other 0, and the option picked is
// the response, for the record. A digit picks the option in that place.
export default function Pick({ options, answer }: { options: string[]; answer: string }) {
  const { submit, done } = useAttempt();
  const pick = (option: string) => submit({ score: option === answer ? 1 : 0, response: option });

  useKeys((event) => {
    const option = options[Number(event.key) - 1];
    if (done || !option) return false;
    pick(option);
    return true;
  });

  return (
    <p>
      {options.map((option) => (
        <button key={option} type="button" disabled={done} onClick={() => pick(option)}>
          {option}
        </button>
      ))}
    </p>
  );
}
