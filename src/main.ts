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

const notes = await invoke<Note[]>("list_notes");
console.log(notes);

try {
  const note = await invoke<Note>("create_note", {
    title: "회의록",
    content: "오늘 회의 내용",
  });
  console.log("생성됨:", note);
} catch (error) {
  console.error(error);
}

try {
  const updated = await invoke<Note>("update_note", {
    id: 1,
    title: "회의록 (수정)",
    content: "수정된 내용",
  });
  console.log("수정됨:", updated);
} catch (error) {
  console.error(error);
}

await invoke("delete_note", { id: 1 });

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

async function countWords(text: string) {
  const command = Command.sidecar("binaries/word-counter", [text]);
  const output = await command.execute();
  return output.stdout.trim();
}

async function runWithStreaming(args: string[]) {
  const command = Command.sidecar("binaries/word-counter", args);
  command.stdout.on("data", (line: string) => console.log("출력:", line));
  command.stderr.on("data", (line: string) => console.error("오류:", line));
  const child = await command.spawn();
  console.log("PID:", child.pid);
}

const wordCountResult = await countWords("Hello world from Tauri sidecar");
console.log(wordCountResult);

// TypeScript fetch: 공개 API 호출
interface Post {
  id: number;
  title: string;
  body: string;
}

async function fetchPost(id: number): Promise<Post> {
  const response = await fetch(`https://jsonplaceholder.typicode.com/posts/${id}`);
  if (!response.ok) {
    throw new Error(`HTTP ${response.status}`);
  }
  return response.json() as Promise<Post>;
}

const post = await fetchPost(1);
console.log(post.title);
