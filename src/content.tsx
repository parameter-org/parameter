// Shows one MDX body: a lesson or a question's prompt. The course was built when it was
// opened, and every file in it is a module with an address. Showing a body is importing
// its module and rendering the component it exports.

import * as React from "react";
import { courseUrl, linkUrl } from "./course";

type Body = React.ComponentType<{ components?: Record<string, unknown> }>;

// The page's module loader keeps a module once it is imported. This keeps the promise,
// so a body that is opened again does not wait.
const bodies = new Map<string, Promise<Body>>();

function load(path: string): Promise<Body> {
  let pending = bodies.get(path);
  if (!pending) {
    pending = import(/* @vite-ignore */ courseUrl(path)).then((module: { default?: unknown }) => {
      if (typeof module.default !== "function") throw new Error("it is not something that can be shown");
      return module.default as Body;
    });
    bodies.set(path, pending);
    pending.catch(() => bodies.delete(path));
  }
  return pending;
}

function describe(reason: unknown): string {
  return reason instanceof Error ? reason.message : String(reason);
}

const AUDIO = /\.(mp3|wav|ogg|m4a)$/i;
const VIDEO = /\.(mp4|webm|mov)$/i;

class Boundary extends React.Component<{ path: string; children: React.ReactNode }, { failed: string | null }> {
  state = { failed: null as string | null };
  static getDerivedStateFromError(reason: unknown) {
    return { failed: describe(reason) };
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

/** One lesson or prompt of the open course. `path` is the course path of its file. */
export const CourseContent = React.memo(function CourseContent({ path }: { path: string }) {
  const [state, setState] = React.useState<{ Body: Body | null; failed: string | null }>({ Body: null, failed: null });

  React.useEffect(() => {
    let current = true;
    load(path).then(
      (Body) => current && setState({ Body, failed: null }),
      (reason) => current && setState({ Body: null, failed: describe(reason) }),
    );
    return () => {
      current = false;
    };
  }, [path]);

  // A Markdown image names a file in the course, from the file the image is written in.
  // A sound or a video becomes a player.
  const components = React.useMemo(
    () => ({
      img({ src, alt, ...rest }: React.ImgHTMLAttributes<HTMLImageElement>) {
        const address = typeof src === "string" ? src : "";
        const shown = linkUrl(path, address);
        if (AUDIO.test(address)) return <audio controls src={shown} aria-label={alt} />;
        if (VIDEO.test(address)) return <video controls src={shown} aria-label={alt} />;
        return <img {...rest} src={shown} alt={alt ?? ""} />;
      },
    }),
    [path],
  );

  if (state.failed != null) return <Failure path={path} message={state.failed} />;
  if (!state.Body) return null;
  const { Body } = state;
  return (
    <Boundary path={path}>
      <Body components={components} />
    </Boundary>
  );
});
