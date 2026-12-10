import { createRoot } from "react-dom/client";
import { App } from "./App";
import "./app.css";

const root = document.querySelector<HTMLElement>(".app");
if (!root) throw new Error("index.html has no .app element.");
createRoot(root).render(<App />);
