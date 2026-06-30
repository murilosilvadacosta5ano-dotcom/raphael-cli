import path from "node:path";

export function raphaelPathOverride() {
  return (
    process.env.CODEX_EXECUTABLE ??
    path.join(process.cwd(), "..", "..", "raphael-rs", "target", "debug", "raphael")
  );
}
