// PROTOTYPE server. The app's own page has no backend in a browser, so `/` and
// `/prototype` go to the host instead.
import react from "@vitejs/plugin-react";
import { defineConfig } from "vite";

export default defineConfig({
  plugins: [
    react(),
    {
      name: "prototype-home",
      configureServer(server) {
        server.middlewares.use((req, res, next) => {
          const [path, query] = (req.url ?? "/").split("?");
          if (path !== "/" && path !== "/prototype") return next();
          res.statusCode = 302;
          res.setHeader("Location", `/prototype/${query ? `?${query}` : ""}`);
          res.end();
        });
      },
    },
  ],
  clearScreen: false,
  server: { watch: { ignored: ["**/src-tauri/**", "**/target/**"] } },
});
