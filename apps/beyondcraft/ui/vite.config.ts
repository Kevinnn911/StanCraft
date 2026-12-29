// File: apps/beyondcraft/ui/vite.config.ts

import { defineConfig } from "vite";
import { svelte } from "@sveltejs/vite-plugin-svelte";

export default defineConfig({
  plugins: [svelte()],
  optimizeDeps: {
    exclude: ["@stancraft/ui"],
  },
  esbuild: {
    legalComments: "none",
  },
  server: {
    port: 1421,
    strictPort: true,
  },
  build: {
    outDir: "dist",
    emptyOutDir: true,
    target: "es2022",
    cssMinify: true,
    sourcemap: false,
  },
});
