/**
 * Windows 화면보호기(.scr) 생성 스크립트
 * 
 * Tauri 빌드 후 생성된 .exe를 .scr로 복사합니다.
 * Windows에서 .scr 파일은 사실상 .exe와 동일한 PE 포맷이므로
 * 확장자만 변경하면 화면보호기로 등록할 수 있습니다.
 * 
 * 사용법: npm run make-scr
 */

import { copyFileSync, existsSync, readdirSync } from "fs";
import { join, dirname } from "path";
import { fileURLToPath } from "url";

const __dirname = dirname(fileURLToPath(import.meta.url));
const projectRoot = join(__dirname, "..");

// Tauri v2 빌드 출력 경로
const releaseDir = join(projectRoot, "src-tauri", "target", "release");
const exePath = join(releaseDir, "apple-screensaver.exe");
const scrPath = join(releaseDir, "AppleScreensaver.scr");

if (!existsSync(exePath)) {
  console.error("❌ 빌드된 exe를 찾을 수 없습니다:", exePath);
  console.error("   먼저 'npm run build'를 실행하세요.");
  process.exit(1);
}

copyFileSync(exePath, scrPath);
console.log("✅ 화면보호기 생성 완료:", scrPath);
console.log("");
console.log("📋 설치 방법:");
console.log("   1. AppleScreensaver.scr 파일을 C:\\Windows\\System32 에 복사");
console.log("   2. 바탕화면 우클릭 → 개인 설정 → 잠금 화면 → 화면 보호기 설정");
console.log("   3. 목록에서 'AppleScreensaver' 선택");
console.log("");
console.log("   또는 .scr 파일을 우클릭 → '설치'를 선택하세요.");
