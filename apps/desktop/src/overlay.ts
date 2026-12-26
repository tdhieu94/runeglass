import { nextTick } from "vue";
import { invoke } from "@tauri-apps/api/core";
import Overlay from "./Overlay.vue";
import { mountWindow } from "./mount";
import "./style.css";

mountWindow(Overlay, "#overlay", async () => {
  // Bảng không vẽ được thì cửa sổ trong suốt vẫn che và chặn chuột của game: ẩn nó đi.
  await nextTick();
  if (!document.querySelector(".panel")) invoke("hide_overlay").catch(() => {});
});
