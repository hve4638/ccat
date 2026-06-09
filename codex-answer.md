# codex 블라인드 추론 결과

> ccat로 압축한 `src/main.rs`의 골격(시그니처·주석만, 본문은 `{}`)만 제공하고,
> 파일 접근을 차단한 채 codex(gpt-5.2 계열)가 역추론한 답변. 영어 원문을 한글로 번역함.

---

## 1. 이 프로그램은 무엇을 하는가

`ccat`는 구문을 이해하는(syntax-aware) `cat` 류의 CLI로, 소스 파일을 출력하되 함수와 메서드 본문의 내용을 빈 본문 토큰으로 치환한다. Go, TypeScript, JavaScript, Rust, Python을 tree-sitter 파싱으로 지원하며, C·C++·C#는 플래그는 인식하되 아직 지원하지 않는다.

## 2. 아키텍처 및 종단 간(end-to-end) 데이터 흐름

- `main`이 `Cli`를 파싱하고, `override_choice`를 통해 언어 오버라이드를 검증한 뒤, 요청된 각 파일을 처리한다.
- `read_source`가 각 경로를 읽으며, 경로가 `-`이면 표준 입력(stdin)에서 읽는다.
- 언어는 명시적 오버라이드를 사용하거나 `lang_from_extension`으로 추론하여 선택한다.
- `spec_for`는 문법(grammar), 함수형 노드 종류, 블록 종류, 치환 토큰을 기술하는 `LangSpec`을 반환한다.
- `blank_bodies`는 선택된 tree-sitter `Language`로 소스를 파싱한다.
- `collect_body_ranges`는 최외곽 함수형 본문들의 바이트 범위를 재귀적으로 찾는다.
- `blank_bodies`는 해당 범위들을 치환하고 `Blanked { output, has_error }`를 반환한다.
- `main`은 변환된 출력을 인쇄하고 `ExitCode`를 반환하며, 지원하지 않는 언어·I/O 실패·파싱 오류를 보고할 것으로 보인다.

## 3. 추론 가능한 설계 결정 / 확장 지점

- 언어별 동작이 `LangSpec`을 통해 데이터 주도(data-driven)로 처리된다. 언어 추가는 주로 문법 의존성과 스펙 항목 하나만 있으면 된다.
- JavaScript와 TypeScript는 `ECMASCRIPT_FUNCTION_LIKE`를 공유한다.
- 명시적 언어 오버라이드는 모든 입력 파일에 전역적으로 적용된다.
- tree-sitter를 사용해 정규식 기반 매칭 대신 구조적(structural) 변환을 수행한다.
- 파싱 오류가 있어도 best-effort 출력을 허용한다.
- 최외곽 본문만 수집함으로써 중복되거나 겹치는 치환을 피한다.
- 언어별 `empty_body`로 중괄호 기반 언어와 들여쓰기 기반 언어를 모두 지원한다.

## 4. 온보딩 공백 (이 골격만으로는 알 수 없는 것)

골격은 다음을 드러내지 않는다:

- 각 언어의 정확한 노드 종류, 문법 바인딩, 치환 텍스트.
- Python의 suite, 표현식 본문 함수, 선언(declaration), 깨진 구문을 어떻게 처리하는지.
- 범위 경계, 그리고 중괄호·들여쓰기·주석이 보존되는지 여부.
- 여러 파일 간 치환 순서와 포맷 처리.
- 여러 플래그가 동시에 주어졌을 때의 오버라이드 충돌 동작.
- 정확한 진단 메시지, exit 코드 정책, 파싱 오류 처리, 미지원 확장자 동작.
- 인코딩 가정, stdin 재사용 동작, 오류 복구 세부사항.
