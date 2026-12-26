import { defineConfig } from "vitest/config";

export default defineConfig({
  test: {
    environment: "node",
    include: ["src/**/*.test.{ts,tsx}"],
    setupFiles: ["src/test/setup.ts"],
    fsModuleCache: true,
    // The slowest tests take several seconds on a busy machine.
    testTimeout: 30_000,
  },
});
