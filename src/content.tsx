// Shows one built MDX body: a lesson or a question's prompt. The course was built when
// it was opened, so showing a body is running its script and rendering the component.

import * as React from "react";
import * as jsxRuntime from "react/jsx-runtime";
import { createRoot } from "react-dom/client";
import { AttemptContext, courseModule, type Attempt } from "./anneal";
import { buildMessage, evaluate, isAudio, type Built } from "./build";

const MODULES = { anneal: courseModule, react: React, "react/jsx-runtime": jsxRuntime };

type Body = React.ComponentType<{ components?: Record<string, unknown> }>;

let built: Record<string, Built> = {};
// A script is run the first time its body is shown. Reopening a lesson reuses the component.
const bodies = new Map<string, Body>();

/** Hand over the built course. Called once, when the course is opened. */
export function setBuilt(next: Record<string, Built>): void {
  built = next;
  bodies.clear();
}

function bodyAt(path: string): { Body: Body; images: Record<string, string> } {
  const entry = built[path];
  if (!entry) throw new Error("it was not built with the course");
  let Body = bodies.get(path);
  if (!Body) {
    const made = evaluate(entry.code, MODULES);
    if (typeof made !== "function") throw new Error("it did not build into something that can be shown");
    Body = made as Body;
    bodies.set(path, Body);
  }
  return { Body, images: entry.images };
}

class Boundary extends React.Component<{ path: string; children: React.ReactNode }, { failed: string | null }> {
  state = { failed: null as string | null };
  static getDerivedStateFromError(reason: unknown) {
    return { failed: buildMessage(reason) };
  }
  render() {
    if (this.state.failed != null) return <Failure path={this.props.path} message={this.state.failed} />;
    return this.props.children;
  }
}

function Failure({ path, message }: { path: string; message: string }) {
  return (
    <p className="error" role="alert">
      {path} could not be shown: {message}
    </p>
  );
}

function Content({ path, attempt }: { path: string; attempt: Attempt }) {
  let body: ReturnType<typeof bodyAt>;
  try {
    body = bodyAt(path);
  } catch (reason) {
    return <Failure path={path} message={buildMessage(reason)} />;
  }
  const { Body, images } = body;
  // A Markdown image names a file in the course. An audio file becomes a player.
  const components = {
    img({ src, alt, ...rest }: React.ImgHTMLAttributes<HTMLImageElement>) {
      const address = typeof src === "string" ? src : "";
      const shown = images[address] ?? address;
      if (isAudio(address)) return <audio controls src={shown} aria-label={alt} />;
      return <img {...rest} src={shown} alt={alt ?? ""} />;
    },
  };
  return (
    <AttemptContext.Provider value={attempt}>
      <Boundary path={path}>
        <Body components={components} />
      </Boundary>
    </AttemptContext.Provider>
  );
}

export interface Mounted {
  /** Mark the question as answered, so its component stops taking input. */
  setDone(done: boolean): void;
  unmount(): void;
}

export interface MountOptions {
  /** The course path of the file the body is in. */
  path: string;
  /** Called when a component in the body reports a score. Absent in a lesson. */
  onSubmit?: (score: number) => void;
}

export function mountContent(el: HTMLElement, options: MountOptions): Mounted {
  const root = createRoot(el);
  let done = !options.onSubmit;
  const render = () => {
    const attempt: Attempt = {
      done,
      submit: (score) => {
        if (!done) options.onSubmit?.(score);
      },
    };
    root.render(<Content path={options.path} attempt={attempt} />);
  };
  render();
  return {
    setDone(next) {
      if (next === done) return;
      done = next;
      render();
    },
    unmount: () => root.unmount(),
  };
}
