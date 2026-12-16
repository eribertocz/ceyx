// The unit tests of the browser application (CIN-1.4), on the build of `vite.config.ts`. With
// `--coverage` (`npm run coverage`, the check `coverage`, TST-1.9), V8 measures the lines and
// branches of every file of `src/`, tests excluded, and writes their summary to
// `target/coverage/browser/coverage-summary.json`, which `scripts/ci/check_coverage.py` compares
// with the floor of each browser module in `coverage-floors.toml`.
import { fileURLToPath } from "node:url";
import { defineConfig, mergeConfig } from "vitest/config";
import application from "./vite.config";

const coverageFolder = fileURLToPath(new URL("../target/coverage/browser", import.meta.url));

export default defineConfig((environment) =>
  mergeConfig(application(environment), {
    test: {
      coverage: {
        provider: "v8",
        include: ["src/**"],
        exclude: ["src/**/*.test.ts"],
        reporter: ["json-summary"],
        reportsDirectory: coverageFolder,
      },
    },
  }),
);
