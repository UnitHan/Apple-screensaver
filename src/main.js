// macOS 부팅 스타일 프로그레스 바 애니메이션

const progressBar = document.getElementById("progress-bar");

const stages = [
  [5, 800], [12, 1200], [15, 2000], [30, 1500],
  [35, 2500], [50, 1000], [55, 1800], [65, 1200],
  [70, 3000], [80, 800], [85, 1500], [92, 1000],
  [95, 2000], [98, 1500], [100, 800],
];

let currentProgress = 0;
let stageIndex = 0;
let stageStartTime = null;
let stagePrevProgress = 0;
let timerId = null;

function easeInOutCubic(t) {
  return t < 0.5 ? 4 * t * t * t : 1 - Math.pow(-2 * t + 2, 3) / 2;
}

function tick() {
  const now = performance.now();
  if (stageStartTime === null) stageStartTime = now;

  const [targetPercent, duration] = stages[stageIndex];
  const elapsed = now - stageStartTime;
  const t = Math.min(elapsed / duration, 1);
  currentProgress = stagePrevProgress + (targetPercent - stagePrevProgress) * easeInOutCubic(t);
  progressBar.style.width = currentProgress + "%";

  if (t >= 1) {
    stageIndex++;
    if (stageIndex >= stages.length) {
      progressBar.style.width = "0%";
      timerId = setTimeout(() => {
        currentProgress = 0; stageIndex = 0;
        stagePrevProgress = 0; stageStartTime = null;
        tick();
      }, 2000);
      return;
    }
    stagePrevProgress = currentProgress;
    stageStartTime = now;
  }

  timerId = setTimeout(tick, 16);
}

function startAnimation() {
  if (timerId) clearTimeout(timerId);
  currentProgress = 0; stageIndex = 0;
  stagePrevProgress = 0; stageStartTime = null;
  progressBar.style.width = "0%";
  tick();
}

// --- 화면보호기 해제 ---
let lastMouseX = -1, lastMouseY = -1, mouseMovedCount = 0;
let windowShown = false;

function dismissScreensaver() {
  if (timerId) { clearTimeout(timerId); timerId = null; }
  try {
    if (window.__TAURI__?.core) window.__TAURI__.core.invoke("hide_and_exit");
  } catch (e) { /* ignore */ }
}

document.addEventListener("keydown", (e) => {
  if (e.key === "Escape") { e.preventDefault(); e.stopPropagation(); dismissScreensaver(); }
});
document.addEventListener("keyup", (e) => {
  if (e.key !== "Escape") dismissScreensaver();
});
document.addEventListener("mousedown", () => dismissScreensaver());
document.addEventListener("mousemove", (e) => {
  if (lastMouseX === -1) { lastMouseX = e.clientX; lastMouseY = e.clientY; return; }
  const dx = Math.abs(e.clientX - lastMouseX);
  const dy = Math.abs(e.clientY - lastMouseY);
  lastMouseX = e.clientX; lastMouseY = e.clientY;
  if ((dx > 10 || dy > 10) && ++mouseMovedCount > 2) dismissScreensaver();
});

// 로드되면 바로 시작 — 조건 없음
window.addEventListener("DOMContentLoaded", () => startAnimation());
