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
  worker: { format: "es", rollupOptions: { output: { assetFileNames: "assets/[name]-[hash:14][extname]" } } },
  build: {
    target: "es2022",
    // Never inline assets as data: URLs; every file is served from this origin.
    assetsInlineLimit: 0,
    sourcemap: false,
    reportCompressedSize: false,
    chunkSizeWarningLimit: 4096,
    // Fourteen-character hashes: edge locations cached the fallback page for asset URLs
    // that were requested while some servers still had the previous build (8, 10 and 12
    // characters). After a deploy, wait until /version.txt has reported the new build for
    // several minutes before fetching any asset URL on the custom domain.
    rollupOptions: { output: { assetFileNames: "assets/[name]-[hash:14][extname]" } },
  },
  plugins: [localOnly()],
});
