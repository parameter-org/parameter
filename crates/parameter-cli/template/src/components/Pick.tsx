import { Rating, useAttempt, useKeys } from "parameter";

// One button per option. The right one is a recall, rated Good, and any other is a
// miss, rated Again. A digit picks the option in that place.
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
    <p>
      {options.map((option) => (
        <button key={option} type="button" disabled={done} onClick={() => pick(option)}>
          {option}
        </button>
      ))}
    </p>
  );
}
