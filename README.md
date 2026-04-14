# Apple Screensaver

macOS 부팅 화면 스타일의 Windows 화면보호기 프로그램.
Tauri v2 (Rust + WebView2) 기반으로 시스템 트레이에 상주하며 idle 감지 후 자동 실행됩니다.

---

## 프로젝트 구조

```
apple-screensaver/
├── src/
│   ├── index.html          # 화면보호기 메인 화면
│   ├── settings.html       # 설정 팝업 UI
│   ├── black.html          # 확장 모니터용 검은 화면
│   ├── main.js             # 프로그레스 바 애니메이션 + 입력 감지
│   └── styles.css
├── src-tauri/
│   ├── src/
│   │   ├── main.rs         # 진입점 (/s /c /p 인자 처리)
│   │   └── lib.rs          # 핵심 로직 (트레이, idle 감지, 멀티모니터)
│   ├── windows/
│   │   └── hooks.nsh       # NSIS 인스톨러 훅 (설치 전 프로세스 종료)
│   ├── capabilities/
│   │   └── default.json    # Tauri 권한 설정
│   ├── Cargo.toml
│   └── tauri.conf.json
├── scripts/
│   ├── make-scr.js         # exe → .scr 복사 스크립트
│   └── install-and-verify.bat  # .scr 설치 및 레지스트리 검증
└── package.json
```

---

## 동작 방식

### 실행 모드

| 인자 | 동작 |
|------|------|
| 없음 | 트레이 상주 모드 (기본) |
| `/s` | 화면보호기 직접 실행 |
| `/c` | 설정 다이얼로그 표시 |
| `/p` | 미리보기 (미지원, 즉시 종료) |

### 트레이 상주 모드 흐름

1. 앱 실행 → 설정 팝업 표시 (대기 시간 1~180분 선택)
2. [사용 시작] 클릭 → 팝업 닫힘, 트레이 아이콘 등록
3. idle 감지 스레드가 백그라운드에서 `GetLastInputInfo` 폴링
4. 설정 시간 초과 → 화면보호기 자동 실행
5. 키보드/마우스 입력 감지 → 화면보호기 자동 해제

### 트레이 메뉴

- 화면보호기 실행 — 즉시 실행
- 종료 — 앱 완전 종료

---

## 멀티모니터 지원

| 모드 | 동작 |
|------|------|
| 단일 모니터 | 전체화면 애니메이션 |
| 확장 모드 | 주 모니터: 애니메이션 / 나머지: 검은 화면 |
| 클론 모드 | 모든 모니터에 동일한 애니메이션 |

클론 판단 기준: 모든 모니터의 위치가 `(0, 0)`으로 동일한 경우.

---

## 리소스 최적화

- idle 감지 스레드 1개, lock-free atomic 변수 사용
- 상태별 sleep 간격 차등
  - 미설정: 10초
  - 대기 중: 5초
  - 화면보호기 활성: 2초 (입력 복귀 빠르게 감지)
- 화면보호기 숨겨지면 `cancelAnimationFrame`으로 JS 애니메이션 완전 중지 (CPU/GPU 0%)
- `visibilitychange` + `focus/blur` 이벤트로 이중 제어

---

## 빌드

### 요구사항

- Node.js
- Rust (stable)
- Visual Studio Build Tools (MSVC)

### 빌드 명령

```bash
cd apple-screensaver
npm run make-scr
```

빌드 전 자동으로 실행 중인 프로세스를 종료합니다 (`taskkill`).

### 빌드 결과물

| 파일 | 설명 |
|------|------|
| `target/release/apple-screensaver.exe` | 실행 파일 |
| `target/release/AppleScreensaver.scr` | 화면보호기 파일 |
| `target/release/bundle/nsis/AppleScreensaver_1.0.0_x64-setup.exe` | Windows 인스톨러 |
| `target/release/bundle/msi/AppleScreensaver_1.0.0_x64_en-US.msi` | MSI 패키지 |

---

## 설치

### 방법 1 — 인스톨러 (권장)

`AppleScreensaver_1.0.0_x64-setup.exe` 실행.
이미 설치된 경우 자동으로 기존 프로세스 종료 후 재설치합니다.

### 방법 2 — .scr 직접 설치

`AppleScreensaver.scr` 우클릭 → 설치.
또는 `C:\Windows\System32`에 복사 후 화면 보호기 설정에서 선택.

### 방법 3 — install-and-verify.bat

관리자 권한으로 `scripts/install-and-verify.bat` 실행.
설치 후 5가지 항목 자동 검증 (파일 존재, 크기, 레지스트리 3개).

---

## 주요 파일 설명

### `src-tauri/src/lib.rs`

- `get_idle_millis()` — Windows `GetLastInputInfo` API로 마지막 입력 이후 경과 시간(ms) 반환
- `show_screensaver()` — 모니터 목록 조회 후 각 모니터에 윈도우 동적 생성
- `hide_screensaver()` — `scr_0`~`scr_9` 레이블 윈도우 전체 닫기
- `start_idle_watcher()` — 백그라운드 스레드에서 idle 상태 폴링
- `run_with_tray()` — 트레이 상주 모드 진입점
- `run_screensaver_only()` — `/s` 인자 시 직접 실행 모드

### `src/main.js`

- `startAnimation()` / `stopAnimation()` — `requestAnimationFrame` 루프 제어
- `dismissScreensaver()` — 입력 감지 시 Tauri `hide_and_exit` 커맨드 호출
- `visibilitychange` + `focus/blur` 이벤트로 윈도우 가시성에 따라 애니메이션 자동 제어

### `src-tauri/windows/hooks.nsh`

NSIS 인스톨러 훅. `NSIS_HOOK_PREINSTALL` / `NSIS_HOOK_PREUNINSTALL`에서 `taskkill`로 프로세스 강제 종료.

## 변경 이력

### 2026-04-06

#### 기능 추가
- 시스템 트레이 상주 + idle 감지 모드 구현 (`run_with_tray`)
- 설정 팝업 GUI — 대기 시간 1~180분 슬라이더 + [사용 시작] 버튼
- 멀티모니터 지원 — 확장 모드(주 모니터 애니메이션, 나머지 검은 화면), 클론 모드(전체 애니메이션)
- 화면보호기 해제 시 검은 화면 유지 → `LockWorkStation()` → 1.5초 후 윈도우 닫기 (실제 화면 노출 방지)
- NSIS 인스톨러 훅 — 설치/제거 전 실행 중인 프로세스 자동 종료
- 회사 정보 QA Bulls 적용 (`publisher`, `copyright`, `identifier`)
- Rust 단위 테스트 8개, JS 단위 테스트 35개 추가 (tick 루프 시뮬레이션 포함)

#### 버그 수정
- 설정 팝업 닫힌 후 앱 종료되는 문제 → `RunEvent::ExitRequested`에서 `prevent_exit()` 처리
- 트레이 아이콘 미표시 → `include_bytes!`로 PNG 직접 임베드
- 프로그레스 바 애니메이션 미동작 → `visibilitychange`/`focus`/`blur` 이벤트 제거, `DOMContentLoaded`에서 무조건 `setTimeout` 기반 루프 시작
- 화면 일부 미커버 → `set_fullscreen(true)` 추가
- `LockWorkStation` 호출 순서 오류 → show 시점 → hide 시점으로 이동
- 화면보호기 종료 시 실제 화면 노출 → eval()로 즉시 검은 화면 처리 후 지연 닫기

#### 빌드 개선
- `make-scr` 스크립트에 빌드 전 프로세스 자동 종료 추가
- `test:rust` 스크립트에 프로세스 종료 추가
- `tauri.conf.json` — `bundle.windows.nsis.installerHooks` 설정



| 증상 | 원인 | 해결 |
|------|------|------|
| 빌드 시 `액세스가 거부되었습니다` | 앱이 실행 중이어서 파일 잠금 | `npm run make-scr` 실행 전 앱 종료 (자동 처리됨) |
| 트레이 아이콘 미표시 | `windows: []`로 기본 아이콘 없음 | `include_bytes!`로 PNG 직접 임베드 |
| 프로그레스 바 미동작 | `visibilitychange` 미발생 | `DOMContentLoaded` + `focus` 이벤트 추가 |
| `TaskDialogIndirect` 오류 | 이전 버전 exe가 설치된 상태 | 기존 설치 제거 후 재설치 |
