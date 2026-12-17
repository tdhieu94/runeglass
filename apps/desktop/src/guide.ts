import { createApp } from "vue";
import { invoke } from "@tauri-apps/api/core";
import Guide from "./Guide.vue";
import { setRoute } from "./actRoute";
import "./style.css";

// Lộ trình act mới (tải theo bản vá game) nếu có; lỗi thì dùng bản nhúng.
invoke<unknown>("datapack_acts")
  .then(setRoute)
  .catch(() => {})
  .finally(() => createApp(Guide).mount("#guide"));
