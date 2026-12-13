import { Choice, Option } from "parameter"

/** Wraps the player's choice: its answer could not be read from the question's file. */
export default function Quiz({ options }: { options: string[] }) {
  return (
    <Choice>
      {options.map((option, n) => (
        <Option key={option} correct={n === 0}>
          {option}
        </Option>
      ))}
    </Choice>
  )
}
