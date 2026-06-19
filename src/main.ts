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
import { Command } from "@tauri-apps/plugin-shell";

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

// 사이드카: 단순 실행 (결과 한 번에 받기)
async function countWords(text: string) {
  const command = Command.sidecar("binaries/word-counter", [text]);
  const output = await command.execute();
  return output.stdout.trim();
}

// 사이드카: 실시간 스트리밍 (오래 걸리는 작업)
async function runWithStreaming(args: string[]) {
  const command = Command.sidecar("binaries/word-counter", args);

  command.stdout.on("data", (line: string) => {
    console.log("출력:", line);
  });

  command.stderr.on("data", (line: string) => {
    console.error("오류:", line);
  });

  const child = await command.spawn();
  console.log("PID:", child.pid);
}

const result = await countWords("Hello world from Tauri sidecar");
console.log(result);
