import { getCurrentWindow } from "@tauri-apps/api/window";

const appWindow = getCurrentWindow();

// 창 제목 변경
await appWindow.setTitle("Memori — 새 메모");

// 창 최소화 / 최대화 / 닫기
await appWindow.minimize();
await appWindow.maximize();
await appWindow.close();

// 창 크기 조회
const size = await appWindow.innerSize();
console.log(`너비: ${size.width}, 높이: ${size.height}`);
