import { defineConfig } from "vite";
import { localOnly } from "./scripts/vite-local-only";

// Cross-origin isolation enables the shared cancel flag between page and worker.
const isolation = {
  "Cross-Origin-Opener-Policy": "same-origin",
  "Cross-Origin-Embedder-Policy": "require-corp",
};

export default defineConfig({
  server: { host: "127.0.0.1", port: 1420, strictPort: true, headers: isolation },
  preview: { host: "127.0.0.1", port: 4173, strictPort: true, headers: isolation },
  clearScreen: false,
  worker: { format: "es", rollupOptions: { output: { assetFileNames: "assets/[name]-[hash:12][extname]" } } },
  build: {
    target: "es2022",
    // Never inline assets as data: URLs; every file is served from this origin.
    assetsInlineLimit: 0,
    sourcemap: false,
    reportCompressedSize: false,
    chunkSizeWarningLimit: 4096,
    // Twelve-character hashes: an edge location cached the fallback page for asset URLs
    // that were requested before their build was live (8 and 10 characters). Never fetch
    // a new build's asset URLs on the custom domain before /version.txt reports that build.
    rollupOptions: { output: { assetFileNames: "assets/[name]-[hash:12][extname]" } },
  },
  plugins: [localOnly()],
});
