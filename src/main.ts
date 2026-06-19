import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { open, save } from "@tauri-apps/plugin-dialog";
import { readTextFile, writeTextFile } from "@tauri-apps/plugin-fs";
import { appDataDir } from "@tauri-apps/api/path";
import { readText, writeText } from "@tauri-apps/plugin-clipboard-manager";
import {
  isPermissionGranted,
  requestPermission,
  sendNotification,
} from "@tauri-apps/plugin-notification";

interface Note {
  id: number;
  title: string;
  content: string;
}

try {
  const note = await invoke<Note>("create_note", { title: "", content: "내용" });
} catch (error) {
  console.error(error);
}

const unlisten = await listen<number>("progress", (event) => {
  console.log(`진행률: ${event.payload}%`);
  if (event.payload === 100) unlisten();
});

await invoke("long_task");

async function openFile() {
  const path = await open({
    multiple: false,
    filters: [{ name: "텍스트", extensions: ["txt", "md"] }],
  });
  if (path) {
    const content = await readTextFile(path as string);
    console.log(content);
  }
}

async function saveFile(content: string) {
  const path = await save({
    filters: [{ name: "마크다운", extensions: ["md"] }],
    defaultPath: "note.md",
  });
  if (path) {
    await writeTextFile(path, content);
  }
}

const dataDir = await appDataDir();
await writeText("복사할 텍스트");
const clipText = await readText();

// 알림 권한 확인 및 발송
async function notify(title: string, body: string) {
  let granted = await isPermissionGranted();
  if (!granted) {
    const permission = await requestPermission();
    granted = permission === "granted";
  }
  if (granted) {
    sendNotification({ title, body });
  }
}

await notify("저장 완료", "메모가 저장됐습니다.");
