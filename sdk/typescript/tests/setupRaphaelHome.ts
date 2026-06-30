import fs from "node:fs/promises";
import os from "node:os";
import path from "node:path";

import { afterEach, beforeEach } from "@jest/globals";

const originalRaphaelHome = process.env.CODEX_HOME;
let currentRaphaelHome: string | undefined;

beforeEach(async () => {
  currentRaphaelHome = await fs.mkdtemp(path.join(os.tmpdir(), "raphael-sdk-test-"));
  process.env.CODEX_HOME = currentRaphaelHome;
});

afterEach(async () => {
  const raphaelHomeToDelete = currentRaphaelHome;
  currentRaphaelHome = undefined;

  if (originalRaphaelHome === undefined) {
    delete process.env.CODEX_HOME;
  } else {
    process.env.CODEX_HOME = originalRaphaelHome;
  }

  if (raphaelHomeToDelete) {
    await fs.rm(raphaelHomeToDelete, { recursive: true, force: true });
  }
});
