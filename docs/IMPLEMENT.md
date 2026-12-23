# portwatch 구현 계획

문서 기준: 2026-11-18.
[요구사항](./REQUIREMENTS.md) · [설계](./DESIGN.md) · [수동 검증](./MANUAL_TEST_CHECKLIST.md)

## 현재 상태와 작업 순서

- 완료(2026-11-18): 사용자 Mac에서 sudo 없이 root 서비스를 탐지할 수 있는지 시험했다(요구사항의 확인된 사실).
- 완료(2026-11-18): 기존 도구 검토. 사용자가 LeftOpen을 직접 시험했고 root로 띄운 서비스를 잡지 못했다.
- 완료(2026-11-18): 계획 문서 4종 초안. 사용자 결정 DC-01(Tauri)·DC-02(서명 없이 시작)·DC-04~06을 반영했다.
- 완료(2026-11-18): Phase 0 부트스트랩. 사용자 Mac에서 메뉴바 아이콘·Dock 숨김·창 열고 닫기·종료를 확인했다.
- 완료(2026-11-19): Phase 1 탐지 코어. 사용자 Mac에서 root·사용자 brew 서비스, 터미널 서버, 잡음 분류를 probe로 확인했다.
- 완료(2026-11-19): Phase 2 메뉴바 목록 화면. 사용자 Mac에서 목록·접기·숨기기·고정·자동 갱신·아이콘 숫자·열기·복사·설정을 확인했다.
- 완료(2026-11-20): Phase 3 멈추기. 사용자 Mac에서 M-06~M-08·M-10·M-11 통과, M-09 해당 없음(사용자 결정), DC-17 닫음.
- 완료(2026-11-20): Phase 4 도메인·프록시·인증서. M-12는 경로별 주소 통과, hosts·mkcert 항목은 사용자 결정으로 건너뜀.
- 완료(2026-11-20): Phase 5 배포. v0.1.0·v0.1.1을 tap으로 배포했고 사용자 Mac에서 M-13·M-14 통과.
- 완료(2026-11-20): Phase 6 Test Hardening. macOS CI 실제 서비스 시나리오도 통과했다(run 44654747364).
- 완료(2026-11-20): Phase 7 Integration Test. M-01~M-14 통과, M-09 해당 없음, M-12 hosts·mkcert 항목 건너뜀(사용자 결정).
- 완료(2026-12-20): Phase 8 macOS 26 netstat 형식(DC-23). v0.1.2 배포, 개인 PC에서 M-15 통과, CI 시나리오를 macOS 15·26으로 늘림(DC-10).

- 완료(2026-12-23): Phase 9~11 macOS 27 nettop 대체 수집(DC-24), M-16 통과 및 v0.1.3 배포.

상세 계약을 바꾸면 요구사항·설계·단계·수동 기준을 같은 작업에서 갱신한다.
미구현 명령이나 테스트를 이미 쓸 수 있는 것으로 안내하지 않는다.

## 공통 검증 명령

| 명령 | 내용 | 실행 위치 |
| --- | --- | --- |
| `npm run check` | `cargo fmt --check`, 코어·수집기 `cargo clippy -D warnings`, 문서 링크·앵커·ID 검사 | 이 개발 환경, CI(Linux) |
| `npm run check:app` | 셸 크레이트 `cargo clippy -D warnings` | macOS CI. Linux는 WebKitGTK 개발 패키지가 있어야 한다 |
| `npm test` | `cargo test -p portwatch-core -p portwatch-collect` (합성 자료 테스트)와 배포 스크립트 테스트(`node --test`, Phase 5) | 이 개발 환경, CI(Linux) |
| `npm run test:ui` | 가짜 스냅샷으로 화면 테스트 (Playwright) | 이 개발 환경, CI(Linux) |
| `npm run build:mac` | `tauri build --bundles app`으로 .app 생성 | macOS CI(main 푸시·PR, 수동 실행), 사용자 Mac |

## Phase 0 — 프로젝트 부트스트랩: 완료

Refs: RQ-07, RQ-10, RQ-11, DC-01, DC-03, DC-05, DC-06, DC-10, DC-19

진입 기준: 계획 문서 4종이 `main`에 있다. DC-03·DC-19를 사용자 Mac에서 확인했다
(2026-11-18: macOS 15.6.1, `arm64`).

- [x] Cargo workspace와 `crates/portwatch-core`(스냅샷 계약 타입과 직렬화 테스트), `crates/portwatch-collect`(빈 스냅샷과 `portwatch-probe`).
- [x] `src-tauri`: 트레이 아이콘(template), 아이콘 아래 팝오버 창, 포커스를 잃으면 닫기, 오른쪽 클릭 종료 메뉴,
  `LSUIElement`와 Accessory 정책(Dock 아이콘 없음), ad-hoc 서명, 최소 macOS 15.0.
- [x] `ui/`: 빈 목록 화면, 경고 줄, 새로 고침·종료 버튼, 밝은·어두운 모드.
- [x] 루트 `package.json`: Tauri CLI 2.12.4, `check`·`check:app`·`test`·`build:mac`·`icons` 스크립트.
- [x] 문서 검사 스크립트(`scripts/check-docs.mjs`): 상대 링크·앵커·ID 참조.
- [x] 아이콘 생성 스크립트(`scripts/make-icons.mjs`)와 생성한 아이콘.
- [x] GitHub Actions(`ci.yml`): Linux에서 check·test(main 푸시·PR), macOS 빌드는 수동 실행만(DC-10). 빌드 결과를 artifact로 올린다.
- [x] 사용한 Tauri·플러그인 버전, 최소 macOS(DC-03), 대상 CPU(DC-19)를 DESIGN.md에 기록했다.
- [x] README에 개발 환경 준비와 서명 없는 빌드를 실행하는 방법을 썼다.
- [x] AGENTS.md의 소스 규칙을 실제 구조에 맞췄다.
- [x] macOS CI 빌드 성공 기록.
- [x] 사용자 Mac 실행 확인(종료 기준). 2026-11-18 사용자 확인 "모두 잘됨".

기준 검증: 이 개발 환경과 CI에서 `npm run check`·`npm test` 통과, macOS CI 빌드 성공.
종료 기준: 사용자 Mac에서 CI artifact의 앱을 실행하면 메뉴바에 아이콘이 생기고 Dock 아이콘은 없다(M-05 일부).

검증 기록(2026-11-18, 이 개발 환경 Linux, Rust 1.97.0, Node 22.23.5):

- `npm run check` 통과: fmt, 코어·수집기 clippy 경고 0, 문서 6개·ID 61개.
- `npm test` 통과: 코어 2개, 수집기 2개.
- `npm run check:app` 통과: WebKitGTK 개발 패키지를 설치해 셸 크레이트를 Linux로 컴파일했다.
  macOS 전용 코드(`cfg(target_os = "macos")`)는 여기서 컴파일되지 않으므로 macOS CI가 확인한다.
- 화면: Chromium에서 가짜 스냅샷으로 밝은·어두운 모드를 띄워 빈 목록 문구·경고 줄·버튼이 오류 없이 그려지는 것을 봤다.
  이 확인은 자동 테스트로 남기지 않았다(화면 테스트는 Phase 2).

CI 기록(2026-11-18, 커밋 `2e8975c`):

- push run 44276583474: Linux 작업 성공(check·test, 약 35초). macOS 작업은 설계대로 건너뜀.
- 수동 run 44276588647: Linux 성공, macOS(`macos-15`) 성공. macOS 작업 전체 약 1분 45초
  (`check:app` 35초, `build:mac` 61초, 캐시 없음).
- 빌드 결과 확인: `Signature=adhoc`, `Format=app bundle with Mach-O thin (arm64)`, `LSUIElement`=true,
  `LSMinimumSystemVersion`=15.0. 앱 10.35 MiB, zip artifact 3.08 MB(14일 보관).
- 사용자 Mac(macOS 15.6.1, arm64) 확인(2026-11-18): artifact 앱을 실행해 메뉴바 아이콘 표시, Dock 아이콘 없음,
  왼쪽 클릭으로 아이콘 아래 창 열기와 바깥 클릭으로 닫기, 오른쪽 클릭 메뉴와 창 버튼으로 종료가 모두 됐다("모두 잘됨").
  회사 보안 프로그램이 실행을 막지 않았다. M-05의 메뉴바·Dock 항목에 해당하며, 자동 갱신·한국어 항목은 Phase 2에서 본다.

Files:
- `.github/workflows/ci.yml` (added)
- `.gitignore` (added)
- `AGENTS.md` (modified)
- `Cargo.lock` (added)
- `Cargo.toml` (added)
- `README.md` (modified)
- `crates/portwatch-collect/Cargo.toml` (added)
- `crates/portwatch-collect/src/bin/portwatch-probe.rs` (added)
- `crates/portwatch-collect/src/lib.rs` (added)
- `crates/portwatch-core/Cargo.toml` (added)
- `crates/portwatch-core/src/lib.rs` (added)
- `crates/portwatch-core/src/snapshot.rs` (added)
- `docs/DESIGN.md` (modified)
- `docs/IMPLEMENT.md` (modified)
- `docs/REQUIREMENTS.md` (modified)
- `package-lock.json` (added)
- `package.json` (added)
- `scripts/check-docs.mjs` (added)
- `scripts/make-icons.mjs` (added)
- `src-tauri/Cargo.toml` (added)
- `src-tauri/Info.plist` (added)
- `src-tauri/build.rs` (added)
- `src-tauri/capabilities/default.json` (added)
- `src-tauri/icons/128x128.png` (added)
- `src-tauri/icons/128x128@2x.png` (added)
- `src-tauri/icons/32x32.png` (added)
- `src-tauri/icons/app-icon.png` (added)
- `src-tauri/icons/icon.icns` (added)
- `src-tauri/icons/icon.png` (added)
- `src-tauri/icons/tray-template.png` (added)
- `src-tauri/src/main.rs` (added)
- `src-tauri/tauri.conf.json` (added)
- `ui/index.html` (added)
- `ui/main.js` (added)
- `ui/style.css` (added)

## Phase 1 — 탐지 코어 (읽기 전용): 완료

Refs: RQ-02, RQ-03, RQ-04, PR-03, PR-04, DC-07, DC-08, DC-09, DC-11, DC-12, M-01, M-02, M-03, M-04

진입 기준: Phase 0 완료(2026-11-18).

2026-11-18 계획 변경: 별도 셸 스크립트(`scripts/collect-mac-sample.sh`) 대신 `portwatch-probe --raw`가 사용자 이름·홈 경로를
가린 원문을 출력한다. CI가 빌드한 실행 파일 하나로 탐지 결과와 원문 형식을 함께 확인하고, 가리기 로직도 테스트할 수 있기 때문이다.

- [x] 파서(`parse.rs`): netstat(헤더 기준 열 찾기), ps(`-ww`, 고정 열 순서, `nobody`의 uid `-2` 처리), `launchctl print` 목록·상세, lsof 작업 폴더.
- [x] 판별기(`resolve.rs`): 설계의 판별 순서, listener 묶기, 분류(DC-12 제안), 보호 이유, 제목, 정렬.
  수집 두 단계를 위한 추가 조회 계획(`plan_lookups`)을 둔다.
- [x] 프로젝트 규칙(`project.rs`)과 가리기(`privacy.rs`): 홈 경로·단어 단위 사용자 이름.
- [x] 스냅샷 계약 보강: 프로세스의 pgid·uid·tty.
- [x] 수집기: 명령을 절대 경로·`LC_ALL=C`·빈 환경으로 실행하고 5초 시간 제한을 둔다. 출력을 따로 읽어 파이프가 막히지 않게 한다.
  실패한 명령은 warnings로 남긴다. 명령 실행(`Runner`)과 파일 확인(`Files`)을 바꿔 끼워 합성 자료로 수집 흐름 전체를 테스트한다.
- [x] `portwatch-probe`: 기본은 분류별 표(`report.rs`), `--json`은 스냅샷, `--raw`는 가린 원문(`raw.rs`).
- [x] 합성 자료 F-01~F-04·F-06과 판별·수집 테스트(F-02는 DC-11 확인 전까지 가정한 형식).
- [x] 메뉴바 앱의 `get_snapshot`이 실제 수집을 별도 스레드에서 실행한다. 목록 화면은 Phase 2에서 만든다.
- [x] macOS CI: artifact에 `portwatch-probe`를 함께 넣고(`archive: false`로 이중 압축 없앰), 실행기에서 probe를 한 번 돌린다.
- [x] 사용자 Mac에서 `portwatch-probe`와 `--raw` 결과로 DC-11(사용자 서비스 형식)·ps 형식을 확인하고 합성 자료를 맞춘다.

기준 검증: `npm test`의 파서·판별·수집 흐름 테스트. F-01(root brew nginx: master·worker)이 `launchd-brew`·system·`nginx`·root로 판별된다.
종료 기준: 사용자 Mac에서 `portwatch-probe` 결과가 M-01~M-04의 탐지 기준을 만족한다. DC-11·DC-12를 결과와 함께 닫는다.

검증 기록(2026-11-18, 커밋 `d947666`):

- 이 개발 환경(Linux): `npm run check` 통과, `npm test` 34개 통과(코어 단위 18, 합성 시나리오 7, 수집기 9).
  `npm run check:app` 통과. probe는 Linux에서 "macOS가 아니어서 수집하지 않았습니다." 경고만 낸다.
- CI run 44282667243(수동): Linux 성공, macOS 성공(작업 약 1분 37초). artifact는 앱과 probe를 담은 zip 하나(3.58 MB, 이중 압축 없음).
- macOS 실행기(15.8.2)에서 probe 실행: 항목 1개(launchd가 연 22번, 시스템·보안, 보호)로 맞게 판별했다. `--raw`로 본 형식:
  netstat 헤더는 사용자 Mac과 같다. ps 열은 사용자 이름 칸이 넓게 채워져도 읽힌다.
  `launchctl print system`·`gui/501`의 서비스 줄은 `PID 상태<탭>라벨`이며 공백 구분으로 읽힌다.
  `gui/501`은 `type = login`이지만 `services = { … }` 형식은 system과 같다.
- 실행기에는 개발 서버·brew 서비스가 없어서 분류 규칙(DC-12)과 사용자 brew 서비스(DC-11)의 실제 사례는 사용자 Mac에서 확인한다.

사용자 Mac 1차(2026-11-19, macOS 15.6.1, run 44282667243의 probe, 회사·제조사 이름은 기록하지 않는다):

- 맞음: `sudo brew services`로 띄운 nginx가 "brew 서비스(system) root" 한 항목(master·worker)으로 나왔다(M-01 탐지).
  tmux 안 셸에서 띄운 pnpm 모노레포 개발 서버가 하위 프로세스 9개와 함께 한 항목, 하위 패키지 이름으로 나왔다(M-03 일부).
  launchd가 연 22·4389번, system 도메인 보안 서비스 4개가 시스템·보안으로 접혔다. 사용자 도메인 LaunchAgent 3개를 판별했다(DC-11).
  서비스 목록 상태 칸의 `(pe)` 값도 읽었다.
- 고침(DC-12): 실행 경로에 공백이 있는 보안 에이전트가 서비스로 보였다 → 명령줄 전체·라벨·서비스 실행 경로로 비교.
  기본 목록에 없던 보안 제조사의 에이전트가 개발 도구로 보였다 → 기본 목록에 국내 보안 제조사 이름 추가.
  `/`에서 도는 분리 실행 데몬이 개발 서버로 보였다 → 프로젝트 없는 `detached`는 개발 도구.
  프로젝트 폴더에서 실행한 코딩 도구가 그 프로젝트 이름으로 보였다 → 개발 도구는 실행 파일 이름을 제목으로.
- 위 네 경우를 합성 자료에 넣었다(공백 경로 LaunchAgent, `/`에서 도는 brew 데몬, 프로젝트 안 도구). `npm test` 36개 통과.

사용자 Mac 2차(2026-11-19, 커밋 `1cf0d4e`, run 44441488154의 probe): 항목 14개. 개발 서버는 모노레포 서버 1개, 서비스는 root nginx 1개만
남았다. 분리 실행 데몬과 코딩 도구 3개(제목은 실행 파일 이름, 프로젝트는 따로 표시)는 개발 도구, 보안 프로그램 6개·Apple 서비스·
launchd 소켓은 시스템·보안으로 접혔다. DC-12를 닫았다. CI run 44441488154는 Linux·macOS 모두 성공(macOS 작업 약 1분 44초).

사용자 Mac 3차(2026-11-19): root nginx를 멈추고 소유자를 되돌린 뒤 `brew services start nginx`(sudo 없음)로 띄웠다. probe에서
nginx가 "brew 서비스(user)", 라벨 `sh.brew.nginx`, `root` 표시 없이 한 항목(master·worker)으로 나왔다(M-02 탐지).
사용자 도메인에서도 brew 라벨이 `sh.brew.*`였다. 그 밖의 분류는 2차와 같았다.

종료 판단(2026-11-19): M-01·M-02·M-04의 탐지 기준을 사용자 Mac probe로 확인했다. M-03은 터미널 서버 1개만 실제로 봤고,
여러 서버·감시 도구 경우는 합성 자료(F-03) 테스트로 확인했으며 실제 확인은 Phase 2 화면 확인과 Phase 7로 넘긴다.
화면 표시(접기·숨기기·자동 갱신)는 Phase 2 범위다.

Files:
- `.github/workflows/ci.yml` (modified)
- `README.md` (modified)
- `crates/portwatch-collect/src/bin/portwatch-probe.rs` (modified)
- `crates/portwatch-collect/src/lib.rs` (modified)
- `crates/portwatch-collect/src/raw.rs` (added)
- `crates/portwatch-collect/src/report.rs` (added)
- `crates/portwatch-collect/src/system.rs` (added)
- `crates/portwatch-core/Cargo.toml` (modified)
- `crates/portwatch-core/src/lib.rs` (modified)
- `crates/portwatch-core/src/parse.rs` (added)
- `crates/portwatch-core/src/privacy.rs` (added)
- `crates/portwatch-core/src/project.rs` (added)
- `crates/portwatch-core/src/resolve.rs` (added)
- `crates/portwatch-core/src/snapshot.rs` (modified)
- `crates/portwatch-core/tests/fixtures/mac-15/launchctl-gui.txt` (added)
- `crates/portwatch-core/tests/fixtures/mac-15/launchctl-system.txt` (added)
- `crates/portwatch-core/tests/fixtures/mac-15/lsof-cwd.txt` (added)
- `crates/portwatch-core/tests/fixtures/mac-15/netstat.txt` (added)
- `crates/portwatch-core/tests/fixtures/mac-15/ps.txt` (added)
- `crates/portwatch-core/tests/fixtures/mac-15/service-gui-homebrew.mxcl.redis.txt` (added)
- `crates/portwatch-core/tests/fixtures/mac-15/service-gui-kr.example.crossex-service.txt` (added)
- `crates/portwatch-core/tests/fixtures/mac-15/service-system-com.apple.Kerberos.kdc.txt` (added)
- `crates/portwatch-core/tests/fixtures/mac-15/service-system-com.vendor.agentd.txt` (added)
- `crates/portwatch-core/tests/fixtures/mac-15/service-system-sh.brew.nginx.txt` (added)
- `crates/portwatch-core/tests/mac_fixtures.rs` (added)
- `docs/DESIGN.md` (modified)
- `docs/IMPLEMENT.md` (modified)
- `docs/MANUAL_TEST_CHECKLIST.md` (modified)
- `src-tauri/src/main.rs` (modified)

## Phase 2 — 메뉴바 목록 화면: 완료

Refs: RQ-02, RQ-07, PR-03, PR-04, PR-06, PR-07, PR-08, DC-16, DC-20, M-03, M-04, M-05

진입 기준: Phase 1 완료(2026-11-19). 사용자가 리뷰 없이 바로 진행하기로 했다(2026-11-19).

- [x] 코어: 항목 key(개발 도구는 실행 파일 이름), 숨기기·고정 적용과 아이콘 숫자(`prefs.rs`), 설정 모양·범위 정리(`settings.rs`),
  URL 열기·복사 입력 검증(`actions.rs`), 스냅샷 `collectMs`.
- [x] 수집기: 설정의 보안 프로그램 목록을 받아 쓰고(`collect_snapshot_using`) 수집 시간을 잰다. probe 표 첫 줄에 수집 시간을 쓴다.
- [x] 셸: 갱신 루프(`refresh.rs`, 열린/닫힌 주기, 바로 깨우기), 아이콘 옆 숫자, `snapshot` 이벤트, 설정 파일 읽기·쓰기(`state.rs`,
  임시 파일 후 이름 바꾸기), 설계의 고정 명령 목록(`commands.rs`), 자동 실행 플러그인(셸 안에서만 호출), Esc로 닫기.
- [x] 화면(`ui/main.js`·`ui/view.js`): 분류별 목록과 접기, 행 상세, 열기·URL 복사, 숨기기·고정, 설정 화면, 경고 줄,
  갱신 때 상태 유지(내용이 같으면 다시 그리지 않음). 바깥 문자열은 모두 `textContent`로 넣는다.
- [x] 화면 테스트 `npm run test:ui`(가짜 `window.__TAURI__`, Playwright 1.63.0) 8개와 Linux CI 추가.
- [x] 사용자 Mac: M-03~M-05 확인, DC-16 확정(측정값 대신 사용 확인과 CI 측정으로, 아래 기록 참고).

기준 검증: `npm run check`·`npm test`·`npm run test:ui` 통과, `npm run check:app`(Linux) 통과, macOS CI 빌드 성공.
종료 기준: 사용자 Mac에서 M-03~M-05 통과(목록·접기·숨기기·고정·자동 갱신·아이콘 숫자). DC-16을 측정값과 함께 닫는다.

검증 기록(2026-11-19, 이 개발 환경 Linux):

- `npm run check` 통과, `npm test` 43개 통과(설정 4·선호 1·입력 검증 2개 추가), `npm run check:app` 통과.
- `npm run test:ui` 8개 통과: 기본 펼침·접기, 상세와 글자 처리, 열기·복사·숨기기·고정이 부르는 명령, 갱신 때 상태·스크롤 유지와
  같은 내용 다시 그리지 않음, 경고, 설정 화면, Esc, 셸 밖 안내.
- 380×520 밝은·어두운 모드 스크린샷으로 목록·상세·설정 배치를 봤다(자동 테스트로는 남기지 않음).
- 아직 확인하지 않은 것: 실제 Tauri 셸의 갱신 루프·아이콘 숫자·자동 실행·설정 파일·열기·복사(macOS에서만 확인 가능).
- CI run 44479705892(커밋 `45b5508`, 수동): Linux 성공(check·test·test:ui, Playwright 브라우저 설치 약 2분 포함),
  macOS 성공(작업 약 2분). macOS 15.8.2 실행기에서 probe 수집 시간은 110 ms였다(항목 1개). artifact 3.65 MB.

사용자 Mac 확인(2026-11-19, run 44479705892의 앱): 안내한 M-03~M-05 항목이 "모두 잘 됨". 서로 다른 프로젝트의 개발 서버가 프로젝트
이름으로 구분되고, 개발 서버·서비스만 펼쳐 시작하며, 상세·숨기기·다시 보이기·개발 서버로 고정, 아이콘 옆 숫자와 창을 닫은 동안의 갱신,
열기·URL 복사, 설정 유지(갱신 주기·자동 실행), Esc 닫기가 동작했다. 수집 시간·CPU 수치는 따로 받지 않았다.
DC-16은 기본값(3초·15초)으로 사용 중 문제가 없었다는 확인과 CI 측정(110 ms)으로 닫았다.

Files:
- `.github/workflows/ci.yml` (modified)
- `.gitignore` (modified)
- `AGENTS.md` (modified)
- `Cargo.lock` (modified)
- `README.md` (modified)
- `crates/portwatch-collect/src/lib.rs` (modified)
- `crates/portwatch-collect/src/report.rs` (modified)
- `crates/portwatch-core/src/actions.rs` (added)
- `crates/portwatch-core/src/lib.rs` (modified)
- `crates/portwatch-core/src/prefs.rs` (added)
- `crates/portwatch-core/src/resolve.rs` (modified)
- `crates/portwatch-core/src/settings.rs` (added)
- `crates/portwatch-core/src/snapshot.rs` (modified)
- `crates/portwatch-core/tests/mac_fixtures.rs` (modified)
- `docs/DESIGN.md` (modified)
- `docs/IMPLEMENT.md` (modified)
- `docs/MANUAL_TEST_CHECKLIST.md` (modified)
- `package-lock.json` (modified)
- `package.json` (modified)
- `playwright.config.mjs` (added)
- `scripts/serve-ui.mjs` (added)
- `src-tauri/Cargo.toml` (modified)
- `src-tauri/src/commands.rs` (added)
- `src-tauri/src/main.rs` (modified)
- `src-tauri/src/refresh.rs` (added)
- `src-tauri/src/state.rs` (added)
- `src-tauri/tauri.conf.json` (modified)
- `tests/ui/fake-tauri.mjs` (added)
- `tests/ui/popover.spec.mjs` (added)
- `ui/index.html` (modified)
- `ui/main.js` (modified)
- `ui/style.css` (modified)
- `ui/view.js` (added)

## Phase 3 — 멈추기: 완료

Refs: RQ-04, RQ-06, PR-01, PR-02, PR-03, DC-13, DC-14, DC-17, DC-22, M-06, M-07, M-08, M-09, M-10, M-11

진입 기준: Phase 2 완료. 사용자가 Phase 2 리뷰 없이 진행하기로 했다(2026-11-19, "계속 진행").
작업 위치: 사용자 Mac 로컬 세션(macOS 15.6.1, Rust 1.100.0을 mise로 설치). 시작 때 기준선 `npm run check`·`npm test`(43개)·
`npm run check:app`·`npm run test:ui`(8개)가 이 Mac에서 통과했다.

결정(2026-11-19): DC-13 닫음(멈추지 않음, 사용자 결정), DC-14 닫음(Docker Desktop 형식 확인). DC-17은 Homebrew 소스로 제안을 정했고
M-08로 닫는다. DC-22(pm2)는 사용자 결정으로 닫았다: pm2를 쓰지 않으므로 멈추지 않는다(목록에는 보이고 안내만 한다).

- [x] 코어 파서: `docker ps --format '{{json .}}'` 줄 → 컨테이너(ID·이름·tcp 호스트 포트, 범위 펼침).
- [x] 코어 판별: Docker Desktop 포트 전달 프로세스 규칙(판별 순서 3), 컨테이너별 Entry(`docker:<이름>` key, id에 컨테이너 ID),
  추가 조회 목록에 docker CLI 경로. 보호 이유 문구(DC-13·DC-22).
- [x] 코어 판별: 최상위를 listener와 같은 프로세스 그룹으로 좁히는 규칙(코딩 도구 셸 아래 서버, 아래 검증 기록).
- [x] 코어 멈추기(`stop.rs`): 관리 주체별 계획(`stopPlan`), 값 검증(포뮬러·컨테이너 ID·PID·경로), 관리자 명령 문자열 틀,
  결과 판정 함수(멈춤·다시 실행됨·아직 실행 중).
- [x] 수집기: `docker ps` 두 번째 단계 실행, 합성 자료 F-05.
- [x] 실행기(`portwatch-collect/src/stop.rs`): 실행 직전 `ps -p` 재확인, 신호(그룹·PID, SIGTERM·SIGKILL), `brew services stop`, `docker stop`,
  osascript 관리자 실행과 취소 판별, 0.5초 간격 최대 5초 재수집.
- [x] 셸: `stop_entry(id)`·`force_stop_entry(id)` 명령(마지막 수집 결과의 계획만 사용, 한 번에 하나), 멈춘 뒤 갱신 루프 깨우기.
- [x] 화면: 멈추기 버튼, 확인 칸, 진행·결과 표시, 실패 시 명령 복사, 강제 종료. 화면 테스트 6개 추가.
- [x] 사용자 Mac: M-06~M-11. DC-17을 M-08 결과로 닫는다. 사용자 결정(2026-11-19)으로 Phase 7에서 한꺼번에 확인한다.
  2026-11-20 M-06·M-07·M-08·M-10·M-11 통과, DC-17 닫음, M-09 해당 없음(사용자 결정). Phase 3 수동 기준을 모두 마쳤다.

기준 검증: 계획·보호 판정·값 검증(따옴표·세미콜론 등 주입 시도 거부)·결과 판정·docker 파서 단위 테스트.
실제 자식 프로세스 그룹을 만들어 SIGTERM·SIGKILL과 재확인 거부(시작 시각이 다른 경우)를 확인하는 테스트.
`npm run check`·`npm test`·`npm run check:app`·`npm run test:ui` 통과.
종료 기준: 사용자 Mac에서 M-06~M-08, M-10, M-11 통과. M-09는 KeepAlive 부분만(pm2는 DC-22로 멈추지 않는다).
사용자 결정(2026-11-19, "사용자 테스트는 가장 마지막에 몰아서"): 자동 검증 통과로 구현을 마치고 다음 단계로 넘어간다.
위 수동 기준은 Phase 7에서 확인하고, 실패하면 이 단계로 되돌린다.

검증 기록(2026-11-19, 사용자 Mac의 로컬 세션):

- `npm run check` 통과, `npm test` 64개 통과(코어 35·합성 자료 시나리오 12·수집기 17), `npm run check:app` 통과,
  `npm run test:ui` 14개 통과, `npm run build:mac` 성공(`target/release/bundle/macos/portwatch.app`).
- 실제 프로세스 그룹 테스트(`real_process_group_is_rechecked_and_terminated`): `ps -p` 재확인이 맞고, 시작 시각이 다르면 거부하며,
  그룹 SIGTERM으로 자식까지 끝난다.
- 에이전트가 직접 띄운 시험 대상만 실제 실행기로 멈췄다(시험용 프로그램, 저장소 밖):
  Docker Desktop 시험 컨테이너(`docker stop <ID>`, 멈춤), PID 1 아래 감시 도구 흉내 node와 그 자식 서버(`kill -TERM -<pgid>`, 둘 다 끝남),
  코딩 도구(Claude Code) 셸 아래 서버(도구의 `zsh -c` 그룹만 끝남). 사용자 서비스·brew·보안 프로그램은 건드리지 않았다.
- 발견과 수정: 코딩 도구가 자기 셸에서 띄운 서버는 기존 규칙 5에서 도구 자체가 최상위가 되어, 멈추기 계획이 도구의 프로세스 그룹을 겨눴다.
  수정 전 빌드로 시험하다 이 계획이 실제로 실행되어 Claude Code 세션이 한 번 종료됐다(에이전트 실수: 시험 프로그램을 다시 빌드하지 않았다).
  최상위를 listener와 같은 그룹으로 좁히는 규칙을 넣고(DESIGN "판별 순서"), 합성 자료(3100번)와 사용자 Mac에서 다시 확인했다.
  이후 시험 프로그램은 대상이 자기 조상이면 거부하고, 확인 뒤에만 실행한다.
- 아직 확인하지 않은 것: 앱 화면에서의 멈추기, osascript 관리자 권한과 취소(M-08), 사용자 brew 서비스(M-07).

Files:
- `crates/portwatch-collect/src/lib.rs` (modified)
- `crates/portwatch-collect/src/report.rs` (modified)
- `crates/portwatch-collect/src/stop.rs` (added)
- `crates/portwatch-core/src/lib.rs` (modified)
- `crates/portwatch-core/src/parse.rs` (modified)
- `crates/portwatch-core/src/prefs.rs` (modified)
- `crates/portwatch-core/src/resolve.rs` (modified)
- `crates/portwatch-core/src/snapshot.rs` (modified)
- `crates/portwatch-core/src/stop.rs` (added)
- `crates/portwatch-core/tests/fixtures/mac-15/docker-ps.txt` (added)
- `crates/portwatch-core/tests/fixtures/mac-15/launchctl-gui.txt` (modified)
- `crates/portwatch-core/tests/fixtures/mac-15/netstat.txt` (modified)
- `crates/portwatch-core/tests/fixtures/mac-15/ps.txt` (modified)
- `crates/portwatch-core/tests/mac_fixtures.rs` (modified)
- `docs/DESIGN.md` (modified)
- `docs/IMPLEMENT.md` (modified)
- `docs/MANUAL_TEST_CHECKLIST.md` (modified)
- `docs/REQUIREMENTS.md` (modified)
- `src-tauri/src/commands.rs` (modified)
- `src-tauri/src/main.rs` (modified)
- `src-tauri/src/state.rs` (modified)
- `tests/ui/fake-tauri.mjs` (modified)
- `tests/ui/popover.spec.mjs` (modified)
- `ui/index.html` (modified)
- `ui/main.js` (modified)
- `ui/style.css` (modified)
- `ui/view.js` (modified)

## Phase 4 — 도메인·프록시·인증서: 완료

Refs: RQ-05, PR-05, DC-15, M-12

진입 기준: Phase 3 구현 완료(수동 확인은 사용자 결정으로 Phase 7에서 한다).

결정(2026-11-19): DC-15 닫음(nginx 설정 파일을 직접 읽는다). 근거는 사용자 Mac의 brew nginx 설정·로그 권한 확인(설계 DC-15).

- [x] hosts 파서(`hosts.rs`): 루프백(`127.0.0.0/8`·`::1`) 이름만, `localhost`·`broadcasthost`·주석 제외.
- [x] nginx 설정 읽기(DC-15)와 파서(`nginx.rs`): 실행 중인 master의 `-c` 또는 brew 기본 경로, `include`(마지막 조각 `*` 패턴),
  `http`·`server`·`listen`(포트·`ssl`)·`server_name`·`location`(정규식 제외, 안쪽 location 포함)·`proxy_pass`·`upstream`.
  수집기 `read_nginx`가 파일 64개까지 읽는다.
- [x] 주소 연결(`domains.rs`): nginx 항목(`via: nginx`), upstream 포트 항목(`via: proxied`), 80/443을 직접 연 항목(`via: direct`).
  설정에만 있고 nginx가 열지 않은 포트는 붙이지 않는다. 스냅샷 `domains` 모양을 설계대로 바꿨다(`Cert` 추가).
- [x] TLS 확인: 수집기 `tls.rs`(rustls, 루프백만, SNI, 검증 없이 읽기만, 연결·핸드셰이크 1초, 60초 캐시),
  코어 `cert.rs`(x509-parser로 주체·SAN·발급자·mkcert·만료, 만료·14일·이름 불일치 경고).
- [x] 화면: 행에 대표 이름과 "인증서" 경고 표시, 상세에 주소·경유·hosts 여부·인증서·경고와 주소별 열기·복사.
  `open_url`은 마지막 스냅샷의 `inHosts` 주소 URL도 연다. probe 표에 "주소:" 줄.
- [x] 직접 띄운 nginx(분리 실행)의 제목이 `nginx:`로 보이던 것을 실행 파일 이름 `nginx`로 고쳤다.
- [x] 사용자 Mac: M-12. 2026-11-20 경로별 주소 통과, hosts·mkcert 항목은 사용자 결정으로 건너뜀.

기준 검증: hosts·nginx 합성 자료 F-07 파서 테스트. 이 개발 환경에서 자체 서명 인증서로 띄운 TLS 서버를 읽는 테스트.
종료 기준: 사용자 Mac에서 M-12 통과. 사용자 결정으로 자동 검증 통과로 구현을 마치고, M-12는 Phase 7에서 확인한다.

검증 기록(2026-11-19, 사용자 Mac의 로컬 세션):

- `npm run check` 통과, `npm test` 85개 통과(코어 50·합성 자료 시나리오 14·수집기 21, 이전 64개에서 21개 추가),
  `npm run check:app` 통과, `npm run test:ui` 16개 통과(주소·인증서 2개 추가). 380×520 밝은·어두운 스크린샷으로 상세 배치를 봤다.
- 실제 TLS 서버 테스트(`reads_the_certificate_of_a_loopback_tls_server`): rcgen 인증서로 127.0.0.1에 띄운 rustls 서버에서
  같은 인증서를 받고 서버가 SNI 이름을 받는다. 루프백이 아닌 주소는 연결하지 않는다.
- 사용자 Mac에서 에이전트가 직접 띄운 시험 nginx(scratchpad 설정, `-c`, 18080·18443, `include servers/*.conf`, 10일짜리 자체 서명 인증서)와
  시험 upstream(18081)으로 probe를 실행했다: nginx 항목에 `http://localhost:18080/api → :18081`, `https://localhost:18443/ → :18081`과
  인증서 발급자·"14일 안에 만료" 경고, upstream 항목에 같은 두 주소가 "nginx 경유"로 붙었다. 시험 뒤 두 프로세스를 끝냈다.
  사용자의 brew nginx는 켜지 않았다(꺼져 있었다).
- 발견(Phase 6으로): Xcode의 `/usr/bin/python3`로 띄운 서버는 실행 파일이 `Xcode.app/…/Python.app/Contents/MacOS/Python`이라
  "Xcode" 앱 항목으로 분류된다.
- 아직 확인하지 않은 것: 사용자 설정 그대로의 nginx와 hosts 이름·mkcert 인증서(M-12), 앱 화면에서의 주소 열기.

Files:
- `Cargo.lock` (modified)
- `crates/portwatch-collect/Cargo.toml` (modified)
- `crates/portwatch-collect/src/lib.rs` (modified)
- `crates/portwatch-collect/src/report.rs` (modified)
- `crates/portwatch-collect/src/system.rs` (modified)
- `crates/portwatch-collect/src/tls.rs` (added)
- `crates/portwatch-core/Cargo.toml` (modified)
- `crates/portwatch-core/src/actions.rs` (modified)
- `crates/portwatch-core/src/cert.rs` (added)
- `crates/portwatch-core/src/domains.rs` (added)
- `crates/portwatch-core/src/hosts.rs` (added)
- `crates/portwatch-core/src/lib.rs` (modified)
- `crates/portwatch-core/src/nginx.rs` (added)
- `crates/portwatch-core/src/resolve.rs` (modified)
- `crates/portwatch-core/src/snapshot.rs` (modified)
- `crates/portwatch-core/tests/fixtures/mac-15/hosts.txt` (added)
- `crates/portwatch-core/tests/fixtures/mac-15/netstat.txt` (modified)
- `crates/portwatch-core/tests/fixtures/mac-15/nginx/mime.types` (added)
- `crates/portwatch-core/tests/fixtures/mac-15/nginx/nginx.conf` (added)
- `crates/portwatch-core/tests/fixtures/mac-15/nginx/servers/shop.conf` (added)
- `crates/portwatch-core/tests/mac_fixtures.rs` (modified)
- `docs/DESIGN.md` (modified)
- `docs/IMPLEMENT.md` (modified)
- `docs/MANUAL_TEST_CHECKLIST.md` (modified)
- `docs/REQUIREMENTS.md` (modified)
- `src-tauri/src/commands.rs` (modified)
- `tests/ui/fake-tauri.mjs` (modified)
- `tests/ui/popover.spec.mjs` (modified)
- `ui/main.js` (modified)
- `ui/style.css` (modified)
- `ui/view.js` (modified)

## Phase 5 — 배포: 완료

Refs: RQ-08, RQ-09, DC-02, DC-18, DC-19, DC-21, M-13, M-14

진입 기준: Phase 4 구현 완료. DC-18(배포 위치)을 사용자가 정했다.

결정(2026-11-19, 사용자): DC-18 닫음(코드는 비공개, 빌드한 zip만 공개 `superlucky84/homebrew-tap`의 Releases),
DC-21 닫음(README와 cask 안내로 허용 절차, 격리 표시는 지우지 않음).

- [x] 버전 태그를 푸시하면 macOS CI가 ad-hoc 서명한 앱을 빌드해 zip으로 올리는 workflow(`.github/workflows/release.yml`).
  수동 실행은 리허설(빌드·artifact), `publish`를 켜면 올린다. 버전 확인·cask 만들기는 `scripts/release.mjs`(테스트 3개).
- [x] cask 틀(`packaging/homebrew/portwatch.rb.in`): arm64·macOS 15 이상, `uninstall quit`, `zap`, Gatekeeper `caveats`.
- [x] `superlucky84/homebrew-tap` 저장소(2026-11-20, 사용자 동의로 에이전트가 `gh`로 만듦, README 첫 커밋)와 `TAP_TOKEN` secret(사용자 등록).
- [x] Gatekeeper 처리(DC-21)와 README 설치 안내.
- [x] 업데이트 방법(`brew upgrade --cask portwatch`) README 안내.
- [x] 첫 배포: 태그 푸시로 workflow를 실행하고 산출물의 서명 상태를 기록한다.
- [x] 사용자 Mac: M-13, M-14. 사용자 결정(2026-11-19)으로 Phase 7에서 확인했다(2026-11-20 통과).

기준 검증: workflow를 수동 실행으로 리허설하고 산출물의 서명 상태(`codesign -dv`)를 기록한다.
종료 기준: 사용자 Mac에서 `brew install --cask`로 설치·실행·업데이트가 된다(M-13, M-14).

검증 기록(2026-11-19, 사용자 Mac의 로컬 세션):

- `npm run check`·`npm test`(cargo 85개와 배포 스크립트 3개) 통과.
- workflow의 단계를 이 Mac에서 같은 명령으로 리허설했다(GitHub 실행은 아직 안 함):
  `scripts/release.mjs check v0.1.0` 통과, `codesign --verify --deep --strict` 통과,
  `codesign -dv`는 `Identifier=io.github.superlucky84.portwatch`, `Format=app bundle with Mach-O thin (arm64)`, `Signature=adhoc`,
  `TeamIdentifier=not set`. `ditto`로 만든 zip은 3.9 MB이고, 풀어도 서명 확인이 통과한다.
  `spctl --assess`는 `rejected`(공증 없음, 예상대로 DC-21 허용 절차가 필요하다).
- 만든 cask를 tap 모양 폴더(`Casks/`)에 두고 `brew style`(Homebrew 7.0.14)을 돌렸다. `depends_on macos: ">= :sequoia"`를
  Homebrew가 권하는 `:sequoia`로 고친 뒤 위반 없음.
- 아직 확인하지 않은 것: GitHub에서의 workflow 실행(tap 저장소와 `TAP_TOKEN`이 있어야 올리기까지 된다), brew 설치·업데이트(M-13),
  Gatekeeper 허용과 회사 보안 프로그램(M-14).

검증 기록(2026-11-20, macOS CI, 첫 배포):

- 사용자가 `homebrew-tap` 저장소 생성을 승인했고(에이전트가 `gh repo create`), fine-grained 토큰을 `TAP_TOKEN`으로 등록했다.
- `v0.1.0` 태그 푸시로 Release workflow run 44676203096이 성공했다(약 2분 30초). check·test(cargo 104개, node 5개)·check:app·build:mac 통과.
  `codesign --verify`는 `valid on disk`, `Format=app bundle with Mach-O thin (arm64)`, `Signature=adhoc`, `TeamIdentifier=not set`.
- tap 저장소에 릴리스 `portwatch-v0.1.0`(zip 4,131,748 바이트)과 `Casks/portwatch.rb` 커밋("portwatch 0.1.0")이 생겼다.
  로그인 없이 zip을 내려받을 수 있었고 SHA-256(`c0579d1f…03c0`)이 cask 값과 같았다(사용자 Mac).

Files:
- `.github/workflows/release.yml` (added)
- `README.md` (modified)
- `docs/DESIGN.md` (modified)
- `docs/IMPLEMENT.md` (modified)
- `docs/MANUAL_TEST_CHECKLIST.md` (modified)
- `docs/REQUIREMENTS.md` (modified)
- `package.json` (modified)
- `packaging/homebrew/portwatch.rb.in` (added)
- `scripts/release.mjs` (added)
- `scripts/release.test.mjs` (added)

## Phase 6 — Test Hardening: 완료

Refs: RQ-02, RQ-03, RQ-04, RQ-05, RQ-06, DC-12, DC-16

진입 기준: Phase 5 구현 완료(tap 준비와 첫 배포는 사용자 준비를 기다린다).

- [x] macOS CI에서 실제 서비스를 띄워 probe로 판별하는 시나리오. `ci.yml`의 `mac-scenario` job(수동 실행, `scenario` 입력)과
  확인 스크립트 `scripts/ci-scenario.mjs`(테스트 2개)를 만들었다: 분리 실행 node(18081), brew nginx를 사용자 서비스로 띄워 확인한 뒤
  root 서비스(`sudo`, 실행기는 비밀번호 없음)로 다시 띄워 확인. nginx `servers/`에 18443 TLS → 18081 설정을 넣어 주소·인증서·nginx 경유도 본다.
  2026-11-20 사용자가 수동 실행했고 통과했다(아래 CI 기록).
- [x] IPv6 전용·특정 주소·링크 로컬 주소에만 연 포트, `tcp46`, 같은 포트를 여러 프로세스가 연 경우(같은 부모의 일꾼은 한 항목, 다른 터미널은 따로)
  (`tests/hardening.rs`).
- [x] 수집 중 프로세스가 끝나는 경합(포트는 남기고 멈추기 계획은 없음), 멈추기 직전 PID 재사용(기존 테스트)과 이미 끝난 프로세스(`Changed`로 신호 없음).
- [x] 긴 명령줄(4,000자)·공백·한글 경로·이상한 프로세스 이름. 명령줄이 `-` 하나인 프로세스의 제목이 빈 글자가 되던 것을 고쳤다.
- [x] 명령 없음(netstat·ps·docker CLI 실행 불가, brew 없음), 읽을 수 없는 hosts·nginx 설정, 인증서를 읽지 못함, 출력 형식이 다른 경우
  (netstat 헤더 열 없음·열 순서 바뀜, ps 줄 깨짐)의 warnings와 결과.
- [x] Intel 경로(`/usr/local`)의 brew 서비스 판별과 멈추기 계획(`/usr/local/bin/brew`).
- [x] 프레임워크 안 `Python.app`(Xcode의 `/usr/bin/python3`, python.org 설치본)을 앱으로 보지 않는다(Phase 4 발견). 브라우저 도우미처럼
  프레임워크 안의 다른 앱 번들은 그대로 앱이다.
- [x] 포트 수백 개 규모의 판별 시간 측정과 회귀 기준, 사용자 Mac 수집 시간 측정과 개선(아래).

기준 검증: 위 항목의 자동 테스트 추가와 `npm run check`·`npm test`·`npm run test:ui` 통과.
종료 기준: 측정값과 남은 한계를 이 문서에 기록한다.

검증 기록(2026-11-19, 사용자 Mac의 로컬 세션):

- `npm run check` 통과, `npm test` 통과(cargo 104개: 코어 51·경계 사례 12·합성 자료 시나리오 14·수집기 27, 배포·시나리오 스크립트 5개),
  `npm run check:app` 통과, `npm run test:ui` 16개 통과.
- 판별 규모(합성): 터미널 서버 300개(listener 900줄)와 다른 프로세스 1,000개를 디버그 빌드에서 45 ms에 판별했다.
  회귀 기준은 디버그 빌드 1초 미만(`hundreds_of_ports_resolve_quickly`).
- 사용자 Mac 수집 시간(release probe, 항목 12개, 프로세스 약 1,100개): 처음 약 450 ms였다. 명령별로 재 보니 netstat 9 ms,
  launchctl 목록 각 14 ms, lsof 30 ms, ps 약 330 ms였고, ps에서 `tty` 열 하나가 약 300 ms를 썼다(터미널 이름 찾기).
  `tdev`(주/부 번호)로 바꾸고 `16/<n>`을 `ttys<nnn>`으로 바꾸자 ps는 약 45 ms, 수집 전체는 174~191 ms가 됐다(DESIGN "수집").
- 남은 한계:
  - nginx는 `listen`이 없으면 80으로 본다(일반 권한 nginx의 실제 기본값은 8000). `include`는 마지막 경로 조각의 `*`·`?`만 펼친다.
  - hosts의 루프백 이름은 80·443을 직접 연 모든 항목에 붙는다(어느 서버가 어떤 이름을 받는지 알 수 없다).
  - TLS 확인은 nginx의 https 주소와 443을 직접 연 서버만 한다. 다른 포트의 TLS 개발 서버는 확인하지 않는다.
  - Docker는 Docker Desktop만, 프로세스 관리자는 pm2를 멈추지 않는다(DC-14·DC-22).

CI 기록(2026-11-20, run 44654747364, 커밋 `7c92874`, 사용자가 `build_mac`·`scenario`를 켜고 수동 실행): 세 job 모두 성공.

- macOS / 실제 서비스 시나리오(macOS 15.8.2 arm64 실행기, 약 41초, brew nginx 1.31.8): `user-brew`·`root-brew` 확인 모두 통과, 경고 0개.
  사용자 서비스는 `brew 서비스(user)`, root 서비스는 `brew 서비스(system) root`로 판별됐고, 두 경우 모두 nginx 항목에
  `https://localhost:18443/ → :18081`과 인증서(발급자 `portwatch CI`, "14일 안에 만료" 경고), 분리 실행 node 항목에 같은 주소가
  "nginx 경유"로 붙었다. 수집 시간은 129~216 ms(항목 3개).
- macOS / 앱 빌드(약 2분 20초): `codesign -dv`는 `Identifier=io.github.superlucky84.portwatch`, `Format=app bundle with Mach-O thin (arm64)`,
  `Signature=adhoc`, `TeamIdentifier=not set`. artifact `portwatch-macos-arm64`.
- Linux / 코어 검사와 테스트(약 3분 40초) 통과.

Files:
- `.github/workflows/ci.yml` (modified)
- `crates/portwatch-collect/src/lib.rs` (modified)
- `crates/portwatch-collect/src/stop.rs` (modified)
- `crates/portwatch-core/src/parse.rs` (modified)
- `crates/portwatch-core/src/resolve.rs` (modified)
- `crates/portwatch-core/tests/hardening.rs` (added)
- `docs/DESIGN.md` (modified)
- `docs/IMPLEMENT.md` (modified)
- `scripts/ci-scenario.mjs` (added)
- `scripts/ci-scenario.test.mjs` (added)

## Phase 7 — Integration Test: 완료

Refs: RQ-01, RQ-02, RQ-03, RQ-04, RQ-05, RQ-06, RQ-07, RQ-08, RQ-09, M-01, M-02, M-03, M-04, M-05, M-06, M-07, M-08, M-09, M-10, M-11, M-12, M-13, M-14

진입 기준: Phase 6 완료.

- [x] brew로 설치한 앱으로 사용자 Mac에서 M-01~M-14 전체를 실행한다. Phase 3 이후 미룬 수동 확인(M-06~M-12)과 DC-17 닫기를 포함한다.

진행 기록(2026-11-20, 사용자 Mac, 로컬 빌드 앱 `target/release/bundle/macos/portwatch.app`을 `/Applications`에 복사):

- 통과: M-03(감시 도구·`python3 -m http.server` 포함)·M-06, M-02·M-07, M-01·M-08, M-10, M-11, M-12의 경로별 주소.
- 해당 없음(사용자 결정): M-09. 사용자 Mac에 KeepAlive brew 서비스가 없다(nginx plist는 `RunAtLoad`만). 판정은 자동 테스트로 확인.
- 발견과 수정: M-08 1차에서 관리자 권한 brew가 "Need to download … but cannot as root!"로 실패했다. root brew는 패키지 목록을 내려받지
  않고 캐시에 있는 것만 읽는데, `HOME=/var/root`라 캐시가 비어 있었다. `HOMEBREW_CACHE`를 사용자 캐시로 주도록 고쳤고(DESIGN DC-17)
  다시 시험해 취소·멈춤 모두 통과했다. 멈춘 뒤 `/opt/homebrew`에 root 소유 파일은 없었고, 사용자 캐시의 root 소유 `tool-selection` 파일 2개는
  터미널의 `sudo brew services start`(11:14)가 만든 것이었다(앱 수정 빌드는 11:17). 정리 절차에 캐시 확인을 더했다.
- 건너뜀(사용자 결정): M-12의 hosts·mkcert 항목. 도메인·인증서는 자동 테스트, 시험 nginx, CI 시나리오로 확인했다.
- M-13 진행: v0.1.0을 `brew install --cask superlucky84/tap/portwatch`로 설치해 실행까지 확인했다(로컬 복사본은 지운 뒤).
  업데이트 확인을 위해 버전만 올린 v0.1.1을 배포했다(사용자 요청, Release run 44679088657 성공, `Signature=adhoc`,
  zip SHA-256이 cask 값 `8b8efa33…1e3b`와 같음).
- 통과: M-13(Spotlight 실행, 로그인 자동 실행, `brew upgrade`로 v0.1.1 업데이트), M-14(첫 실행 "그래도 열기" 필요·그 절차로 실행,
  회사 보안 프로그램이 막지 않음, 업데이트 뒤 재허용 불필요, caveats는 `brew info --cask`로 확인).
- 차이: M-01~M-12는 brew 앱이 아니라 로컬 빌드 앱으로 확인했다. 그 빌드 뒤 코드 변경은 버전 번호뿐이다
  (`git diff e742e26 v0.1.1`에서 docs·README 밖은 버전 파일 5개).
- [x] 결과를 수동 검증 문서에 기록하고 실패 항목은 해당 단계로 되돌린다(M-08 실패는 Phase 3 코드로 고쳐 다시 통과).

기준 검증: 자동 검증 전체 통과.
종료 기준: M-01~M-14가 통과하거나, 남은 항목의 사유와 사용자 승인이 기록된다.

## Phase 8 — macOS 26 netstat 형식: 완료

Refs: RQ-02, DC-03, DC-07, DC-10, DC-23, F-08, M-15

진입 기준: 개인 PC(macOS 26.5.2)에서 v0.1.1 목록이 비는 원인을 netstat 헤더로 확인했다(요구사항 "사용자 개인 PC 관찰").
사용자가 수정을 승인했다(2026-12-20).

- [x] 기준선: 이 PC에서 `npm run check`·`npm test` 통과, 수정 전 probe로 증상(항목 0개, `pid` 열 경고) 재현.
- [x] 파서(`parse.rs`): `pid` 열이 없으면 `process:pid` 열을 찾고, 헤더에서 그 뒤 열 수를 세어 행의 오른쪽에서 PID 칸을 찾는다.
  마지막 `:` 뒤 숫자가 PID다. 두 열이 모두 없을 때의 경고에 두 열 이름을 적는다. 두 열이 다 있으면 `pid`를 쓴다.
- [x] 합성 자료 F-08(`fixtures/mac-26/netstat.txt`)과 테스트: macOS 15 자료와 같은 listener가 나온다(코어), 수집 흐름 전체가 macOS 15
  자료와 같은 스냅샷을 만든다(수집기). 경계: 공백·콜론이 든 이름의 LISTEN 행, 빈 이름, 잘린 이름, 콜론이 없는 칸, 칸이 모자란 행, PID 99998.
- [x] 이 PC에서 수정한 probe로 확인(M-15 앞 두 항목).
- [x] CI(사용자 결정 2026-12-20, DC-10): 실제 서비스 시나리오를 `macos-15`·`macos-26` matrix로 돌리고(`fail-fast: false`, `sw_vers` 기록),
  `scripts/ci-scenario.mjs`가 스냅샷 경고가 있으면 실패하게 한다(테스트 추가). 앱 빌드·Release는 macOS 15에 둔다. 푸시 뒤 두 실행기 통과 확인.

진행 기록(2026-12-20, 사용자 개인 PC 로컬 세션, macOS 26.5.2 arm64, Rust 1.100.0을 mise로 설치):

- 기준선: `npm run check` 통과, `npm test` 통과(Rust 104개, node 5개). 수정 전 probe: 항목 0개, 경고 "netstat 헤더에 `pid` 열이 없습니다.".
- F-08 자료는 macOS 15 자료(F-01~F-07)의 행을 실측한 macOS 26 칸 폭(행 215자, 헤더 260자)으로 옮겨 적었다. 프로세스 이름은 합성 ps 자료의
  실행 파일 이름이다. 실제 출력 원문은 넣지 않았다.
- 수정 뒤: `npm run check` 통과, `npm test` 통과(Rust 112개, node 5개). macOS 15 자료 테스트는 바꾸지 않았다. 바뀐 기존 단언은 두 열이 모두
  없을 때의 경고 문구 하나다.
- 수정 뒤 probe(이 PC): 항목 4개, 경고 0개, 수집 124 ms. netstat LISTEN 8행이 모두 항목에 들어갔다. 에이전트가 띄운 시험 서버
  `python3 -m http.server`는 셸 아래에서 띄우면 "개발 서버(터미널)", 셸 없이 띄우면 "개발 도구(분리 실행)"로 보였다(DC-12 규칙대로).
  두 시험 서버는 확인 뒤 PID로 멈췄다.
- `npm run check:app`·`npm run test:ui`는 src-tauri·ui를 바꾸지 않아 돌리지 않았다.
- macOS 15 확인(macOS CI, 커밋 `2c1cae9`, run 50610141462 성공): Linux 검사·테스트, macOS 앱 빌드, 실제 서비스 시나리오
  (macOS 15.8.3 `macos-15-arm64` 실행기, brew nginx `user-brew`·`root-brew` 모두 항목 3개, 경고 0개).
- v0.1.2 배포(사용자 요청 "커밋하고 푸시한 다음 v0.1.2 배포까지"): 세 버전 파일을 0.1.2로 올리고(`Cargo.lock`·`package-lock.json` 포함)
  `node scripts/release.mjs check v0.1.2` 통과. 버전 커밋 `b4d4dec`, 태그 `v0.1.2`. Release run 50610635127 성공(`Signature=adhoc`),
  tap에 `portwatch-v0.1.2` 릴리스와 cask 커밋 `78c2a33`이 생겼다. 내려받은 zip의 SHA-256이 cask 값 `403a1a3b…b8bf`와 같다.
  같은 커밋의 CI run 50610631781도 성공했다.
- macOS 26 CI(커밋 `44b35ea`, run 50611779709 성공): 시나리오 matrix 두 작업이 각각 약 1분 20초에 통과했다.
  macOS 26.7.3(`macos-26-arm64`)과 macOS 15.8.3(`macos-15-arm64`) 모두 `user-brew`·`root-brew` 항목 3개, 경고 0개.
  Linux 검사·테스트와 macOS 앱 빌드도 성공. 경고가 있으면 실패하는 규칙은 합성 스냅샷 테스트로 확인했다(실행기 실패 사례는 없음).
- M-15 앱 항목(2026-12-20, 개인 PC): 사용자가 `brew upgrade`로 받은 v0.1.2에서 목록 표시와 멈추기를 확인하고 "잘 되네"라고 알렸다.
  설치 버전(`brew list`·Info.plist 0.1.2)과 앱 실행은 에이전트가 확인했다. Gatekeeper 재허용 여부는 보고받지 않았다.

기준 검증: `npm run check`·`npm test` 통과. macOS 15 자료(F-01~F-07) 테스트는 바꾸지 않고 통과한다.
종료 기준: 이 PC의 probe가 경고 없이 포트를 보여준다(충족). 새 버전 앱의 M-15는 배포(사용자 승인) 뒤 확인한다(충족, 2026-12-20).
macOS 15 실기기 확인은 푸시 뒤 macOS 15 CI(앱 빌드·실제 서비스 시나리오)로 대신한다(충족, run 50610141462).

Files:
- `crates/portwatch-collect/src/lib.rs` (modified)
- `crates/portwatch-core/src/parse.rs` (modified)
- `crates/portwatch-core/tests/fixtures/mac-26/netstat.txt` (added)
- `crates/portwatch-core/tests/hardening.rs` (modified)
- `crates/portwatch-core/tests/mac_fixtures.rs` (modified)
- `docs/DESIGN.md` (modified)
- `docs/IMPLEMENT.md` (modified)
- `docs/MANUAL_TEST_CHECKLIST.md` (modified)
- `docs/REQUIREMENTS.md` (modified)
- `.github/workflows/ci.yml` (modified)
- `AGENTS.md` (modified)
- `scripts/ci-scenario.mjs` (modified)
- `scripts/ci-scenario.test.mjs` (modified)

## Phase 9 — 빈 netstat 대체 수집: 완료

Refs: RQ-12, DC-24, F-09, M-16

진입 기준은 Mac에서 증상 재현이다. 변경 전 npm run check와 npm test가 통과했다.
- [x] 코어 파서와 조건부 실행을 연결한다. 합성 자료로 분류와 종료 계획을 비교한다.

종료 기준은 기존 검사 통과와 F-09 스냅샷 일치다.

2026-12-23 npm run check와 npm test 통과(Rust 113개, Node 6개). 합성 항목 19개의 전체 entries가 같다.
샌드박스 안에서는 기존 루프백·ps 테스트 3개가 권한 오류로 실패해 일반 권한으로 다시 실행했다.

Files:
- `crates/portwatch-collect/src/lib.rs` (modified)
- `crates/portwatch-core/src/parse.rs` (modified)
- `crates/portwatch-core/tests/fixtures/mac-27/nettop.txt` (added)
- `docs/REQUIREMENTS.md` (modified)
- `docs/DESIGN.md` (modified)
- `docs/IMPLEMENT.md` (modified)
- `docs/MANUAL_TEST_CHECKLIST.md` (modified)

## Phase 10 — Test Hardening: 완료

Refs: RQ-12, DC-24, F-09

진입 시 Phase 9 테스트를 다시 실행한다.
- [x] 리뷰 후 빈 상태의 연결 행 거부, 듀얼 스택 실측 형식과 진단 요약을 검증한다.
- [x] PID 경계, 손상된 행, 중복, 명령 실패와 정상 빈 목록을 검사한다.

종료 기준은 잘못 귀속된 리스너 0개와 npm run check·npm test 통과다.

2026-12-23 원격 포트가 PID로 해석되는 실패를 재현하고 수정했다. 실제 듀얼 스택 표시에 맞춰
F-09의 5173 한 건만 tcp46 대신 tcp6를 기대한다. 나머지 항목 필드와 종료 계획이 일치한다.
npm run check와 npm test 통과(Rust 118개, Node 6개).

Files:
- `README.md` (modified)
- `crates/portwatch-collect/src/lib.rs` (modified)
- `crates/portwatch-collect/src/raw.rs` (modified)
- `crates/portwatch-core/src/parse.rs` (modified)
- `crates/portwatch-core/tests/hardening.rs` (modified)
- `crates/portwatch-core/tests/fixtures/mac-27/nettop.txt` (modified)
- `docs/DESIGN.md` (modified)
- `docs/IMPLEMENT.md` (modified)
- `docs/MANUAL_TEST_CHECKLIST.md` (modified)

## Phase 11 — Integration Test: 완료

Refs: RQ-12, DC-24, M-16

진입 시 Phase 10 검사와 probe 빌드를 확인한다.
- [x] 사용자 Mac에서 M-16의 로컬 항목을 수행하고 CI 결과와 구분해 기록한다.
- [x] macOS 26 CI 실제 서비스 시나리오 통과.
- [x] macOS 15 CI 실제 서비스 시나리오와 Release 앱 빌드 통과.

2026-12-23 사용자 Mac 27.3.1에서 probe 빌드 및 M-16 앞 두 항목 통과.
임시 nginx의 worker와 독립 백엔드 경로를 확인했다. Docker는 사용자 결정에 따라 실행하지 않고 F-05·F-09로 검증했다. npm run check:app 및 UI 테스트 16개 통과.
종료 기준은 M-16 및 기존 CI 시나리오 통과다.

사용자 Mac에서 npm run build:mac, 번들 서명 검증 통과(arm64, 최소 macOS 15.0). 공증과 설치는 하지 않았다.
[CI 51303367435](https://github.com/superlucky84/portwatch/actions/runs/51303367435)에서 Linux와 macOS 26 통과.
macOS 15 두 작업은 최초 실행과 실패 작업 재시도 모두 GitHub ARM64 실행기 미배정으로 취소됐다.

[v0.1.3 CI](https://github.com/superlucky84/portwatch/actions/runs/51310859307)에서 Linux 및 macOS 15·26 실제 서비스 시나리오가 통과했다.
macOS 15 앱 빌드는 [Release 재시도](https://github.com/superlucky84/portwatch/actions/runs/51310867493)에서 확인했다.
일반 CI의 별도 앱 빌드와 구분한다. 공개 ZIP의 SHA-256과 cask가 일치하고 서명·버전·최소 OS·아키텍처 확인을 통과했다.

Files:
- `docs/IMPLEMENT.md` (modified)
- `docs/MANUAL_TEST_CHECKLIST.md` (modified)
- `docs/REQUIREMENTS.md` (modified)

## 현재 인계

- 2026-12-23 Phase 0~11 완료. 사용자 요청으로 작업 브랜치를 main에 병합하고 ctxbin에서 완료 처리했다.
- 구현 `8077c55`, 병합 시점 `390826f`, 버전 커밋 `4f915c6`(v0.1.3). 최신 검증 기록 커밋은 git log로 확인한다.
- [v0.1.3 배포](https://github.com/superlucky84/homebrew-tap/releases/tag/portwatch-v0.1.3) 완료. cask 커밋 `bd51045`. 사용자 Mac의 설치본은 변경하지 않았다.
- 다음 예정 작업과 차단 사항은 없다. Docker는 사용자 결정에 따라 합성 테스트로 검증했다.
- TBD는 macOS 15 실행기 종료 전 후속 실행기와 최소 지원 버전 결정이다(DC-10).
