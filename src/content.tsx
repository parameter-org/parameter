// Shows one MDX body: a lesson or a question's prompt. The course was built when it was
// opened, and every file in it is a module with an address. Showing a body is importing
// its module and rendering the component it exports.

import * as React from "react";
import { courseUrl, linkUrl } from "./course";

type Body = React.ComponentType<{ components?: Record<string, unknown> }>;

// One lazy component for each body, so a body that is opened again does not wait.
const bodies = new Map<string, React.LazyExoticComponent<Body>>();

function bodyAt(path: string): React.LazyExoticComponent<Body> {
  let body = bodies.get(path);
  if (!body) {
    body = React.lazy(async () => {
      const module = (await import(/* @vite-ignore */ courseUrl(path))) as { default?: unknown };
      performance.mark("anneal:shown");
      if (typeof module.default !== "function") throw new Error("it is not something that can be shown");
      return { default: module.default as Body };
    });
    bodies.set(path, body);
  }
  return body;
}

const AUDIO = /\.(mp3|wav|ogg|m4a|flac)$/i;
const VIDEO = /\.(mp4|webm|mov)$/i;

/** Shows what went wrong in place of a body that did not load or threw while rendering. */
class Boundary extends React.Component<{ path: string; children: React.ReactNode }, { failed: string | null }> {
  state = { failed: null as string | null };
  static getDerivedStateFromError(reason: unknown) {
    return { failed: reason instanceof Error ? reason.message : String(reason) };
  }
  render() {
    if (this.state.failed == null) return this.props.children;
    return (
      <p className="error" role="alert">
        {this.props.path} could not be shown: {this.state.failed}
      </p>
    );
  }
}

/** One lesson or prompt of the open course. `path` is the course path of its file. */
export const CourseContent = React.memo(function CourseContent({ path }: { path: string }) {
  const Body = bodyAt(path);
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
  return (
    <Boundary key={path} path={path}>
      <React.Suspense fallback={null}>
        <Body components={components} />
      </React.Suspense>
    </Boundary>
  );
});
