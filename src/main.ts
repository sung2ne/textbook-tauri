import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

interface Note {
  id: number;
  title: string;
  content: string;
}

try {
  const note = await invoke<Note>("create_note", {
    title: "",
    content: "내용",
  });
} catch (error) {
  console.error(error);
}

const unlisten = await listen<number>("progress", (event) => {
  console.log(`진행률: ${event.payload}%`);
  if (event.payload === 100) {
    unlisten(); // 구독 해제
  }
});

await invoke("long_task");
