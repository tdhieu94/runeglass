import { defineConfig } from "vite";
import vue from "@vitejs/plugin-vue";
import { resolve } from "node:path";

// Các trang: cửa sổ desktop (index.html), overlay kiểm giá (overlay.html), khung leveling (guide.html), overlay trung tâm (hub.html), cây passive (tree.html), icon bám cạnh game (dock.html).
export default defineConfig({
  plugins: [vue()],
  clearScreen: false,
  server: { port: 1420, strictPort: true },
  build: {
    target: "es2022",
    rollupOptions: {
      input: {
        main: resolve(__dirname, "index.html"),
        overlay: resolve(__dirname, "overlay.html"),
        guide: resolve(__dirname, "guide.html"),
        hub: resolve(__dirname, "hub.html"),
        tree: resolve(__dirname, "tree.html"),
        dock: resolve(__dirname, "dock.html"),
      },
    },
  },
});
