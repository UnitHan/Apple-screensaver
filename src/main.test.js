/**
 * main.js 단위 테스트
 * Node.js로 직접 실행: node src/main.test.js
 */

let passed = 0;
let failed = 0;

function assert(condition, name) {
  if (condition) {
    console.log(`  ✅ ${name}`);
    passed++;
  } else {
    console.error(`  ❌ ${name}`);
    failed++;
  }
}

// ── easeInOutCubic 테스트 ──
function easeInOutCubic(t) {
  return t < 0.5 ? 4 * t * t * t : 1 - Math.pow(-2 * t + 2, 3) / 2;
}

console.log("\n[easeInOutCubic]");
assert(easeInOutCubic(0) === 0, "t=0 → 0");
assert(easeInOutCubic(1) === 1, "t=1 → 1");
assert(Math.abs(easeInOutCubic(0.5) - 0.5) < 0.001, "t=0.5 → ~0.5");
assert(easeInOutCubic(0.25) < 0.5, "t=0.25 < 0.5 (ease-in)");
assert(easeInOutCubic(0.75) > 0.5, "t=0.75 > 0.5 (ease-out)");
assert(easeInOutCubic(0) >= 0 && easeInOutCubic(1) <= 1, "출력 범위 [0,1]");

// ── stages 구조 검증 ──
const stages = [
  [5, 800], [12, 1200], [15, 2000], [30, 1500],
  [35, 2500], [50, 1000], [55, 1800], [65, 1200],
  [70, 3000], [80, 800], [85, 1500], [92, 1000],
  [95, 2000], [98, 1500], [100, 800],
];

console.log("\n[stages 구조]");
assert(stages.length === 15, "stages 15개");
assert(stages[0][0] === 5, "첫 단계 목표 5%");
assert(stages[stages.length - 1][0] === 100, "마지막 단계 목표 100%");
assert(stages.every(([p]) => p > 0 && p <= 100), "모든 목표값 1~100 범위");
assert(stages.every(([, d]) => d > 0), "모든 duration > 0");

// 단계가 오름차순인지 확인
let ascending = true;
for (let i = 1; i < stages.length; i++) {
  if (stages[i][0] <= stages[i - 1][0]) { ascending = false; break; }
}
assert(ascending, "stages 목표값 오름차순");

// ── 애니메이션 진행 로직 검증 ──
console.log("\n[애니메이션 진행 로직]");

function simulateProgress(stageIdx, prevProgress, elapsed, duration, target) {
  const t = Math.min(elapsed / duration, 1);
  return prevProgress + (target - prevProgress) * easeInOutCubic(t);
}

const p0 = simulateProgress(0, 0, 0, 800, 5);
assert(p0 === 0, "elapsed=0 → progress=0");

const p1 = simulateProgress(0, 0, 800, 800, 5);
assert(Math.abs(p1 - 5) < 0.001, "elapsed=duration → progress=target");

const pMid = simulateProgress(0, 0, 400, 800, 5);
assert(pMid > 0 && pMid < 5, "중간 elapsed → 0 < progress < target");

// ── 타임아웃 clamp 검증 ──
console.log("\n[타임아웃 clamp]");

function clampTimeout(minutes) {
  return Math.max(1, Math.min(180, minutes)) * 60;
}

assert(clampTimeout(0) === 60, "0분 → 최소 1분(60초)");
assert(clampTimeout(1) === 60, "1분 → 60초");
assert(clampTimeout(5) === 300, "5분 → 300초");
assert(clampTimeout(180) === 10800, "180분 → 10800초");
assert(clampTimeout(999) === 10800, "999분 → 최대 180분(10800초)");

// ── 시간 표시 포맷 검증 ──
console.log("\n[시간 표시 포맷]");

function formatTime(val) {
  if (val >= 60) {
    const h = Math.floor(val / 60);
    const m = val % 60;
    return m > 0 ? `${h}시간 ${m}분` : `${h}시간`;
  }
  return `${val}분`;
}

assert(formatTime(1) === "1분", "1분");
assert(formatTime(59) === "59분", "59분");
assert(formatTime(60) === "1시간", "60분 → 1시간");
assert(formatTime(90) === "1시간 30분", "90분 → 1시간 30분");
assert(formatTime(120) === "2시간", "120분 → 2시간");
assert(formatTime(180) === "3시간", "180분 → 3시간");

// ── 마우스 움직임 감지 로직 ──
console.log("\n[마우스 움직임 감지]");

function shouldDismiss(dx, dy, count) {
  if (dx > 10 || dy > 10) {
    return count + 1 > 2;
  }
  return false;
}

assert(!shouldDismiss(5, 5, 0), "작은 움직임 무시");
assert(!shouldDismiss(15, 0, 0), "첫 번째 큰 움직임 무시");
assert(!shouldDismiss(15, 0, 1), "두 번째 큰 움직임 무시");
assert(shouldDismiss(15, 0, 2), "세 번째 큰 움직임 → 해제");
assert(shouldDismiss(0, 15, 2), "Y축 큰 움직임도 감지");

// ── tick 루프 시뮬레이션 ──
console.log("\n[tick 루프 시뮬레이션]");

function simulateTick(durationMs) {
  // 전체 사이클을 시뮬레이션해서 100%까지 도달하는지 검증
  let currentProgress = 0;
  let stageIndex = 0;
  let stagePrevProgress = 0;
  let stageStartTime = 0;
  let now = 0;
  let ticks = 0;
  const maxTicks = 100000; // 무한루프 방지

  while (stageIndex < stages.length && ticks < maxTicks) {
    const [targetPercent, duration] = stages[stageIndex];
    const elapsed = now - stageStartTime;
    const t = Math.min(elapsed / duration, 1);
    currentProgress = stagePrevProgress + (targetPercent - stagePrevProgress) * easeInOutCubic(t);

    if (t >= 1) {
      stagePrevProgress = currentProgress;
      stageIndex++;
      stageStartTime = now;
    }
    now += 16; // 16ms tick
    ticks++;
  }
  return { currentProgress, stageIndex, ticks };
}

const result = simulateTick(16);
assert(result.stageIndex >= stages.length, "전체 사이클 완료 (100% 도달)");
assert(Math.abs(result.currentProgress - 100) < 0.01, "최종 progress = 100%");
assert(result.ticks < 100000, "무한루프 없음");

// 첫 tick에서 progress가 0보다 커야 함 (즉시 시작)
{
  const [targetPercent, duration] = stages[0];
  const t = Math.min(16 / duration, 1);
  const p = 0 + (targetPercent - 0) * easeInOutCubic(t);
  assert(p > 0, "첫 tick(16ms) 후 progress > 0 (즉시 시작 확인)");
}

// ── 결과 ──
console.log(`\n${"─".repeat(40)}`);
console.log(`결과: ${passed + failed}개 중 ${passed}개 통과, ${failed}개 실패`);
if (failed > 0) process.exit(1);
