import { defineConfig } from "vite";

export default defineConfig({
  clearScreen: false,
  server: { host: "localhost", port: 1420, strictPort: true },
  build: { target: ["chrome105", "safari15.4"] },
});
