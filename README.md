# ccat

`cat`처럼 파일을 출력하되 함수 본문을 비운다. 주석, 시그니처, 타입과 상수 정의만 남는다.

입력:
```ts
// 재시도 상한
const MAX_RETRIES: number = 3;

function fetchUser(id: number): User {
  const res = db.query(id);
  return res.user;
}
```
출력:
```ts
// 재시도 상한
const MAX_RETRIES: number = 3;

function fetchUser(id: number): User {}
```

## 설치

```bash
./install.sh
```

## 사용법

```bash
ccat [옵션] <파일...>

ccat foo.go bar.ts                   # 확장자로 언어 판별
ccat --ts file_without_ext           # 언어 명시
git show HEAD:auth.go | ccat - --go  # stdin (- 사용 시 언어 플래그 필요)
```

여러 파일은 `==> 경로 <==` 헤더로 구분한다.

## 지원 언어

| 언어 | 확장자 | 플래그 |
|---|---|---|
| TypeScript | .ts .mts .cts | --ts |
| JavaScript | .js .mjs .cjs .jsx | --js |
| Go | .go | --go |
| Rust | .rs | --rs |
| Python | .py .pyi | --py |

## 동작

본문은 중괄호 언어에서 `{}`로, Python에서 `...`로 바뀐다. 원본 바이트를 두고 본문 구간만 치환하므로 주석과 포맷이 유지되고 출력은 구문상 유효하다.

## 라이선스

MIT
