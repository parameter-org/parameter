import { useState } from "react"

/** A weight the learner can lift, inside an option, without picking it. */
export default function Weight({ grams }: { grams: number }) {
  const [lifted, setLifted] = useState(false)
  return (
    <button type="button" onClick={() => setLifted(!lifted)}>
      {lifted ? `${grams} g` : "Lift it"}
    </button>
  )
}
