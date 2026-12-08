---
slug: ""
title: "빠른 시작"
description: "F-Office를 설치하고 1분 안에 첫 Microsoft Word(.docx) 문서를 변환, 검사, 편집해 보세요."
section: "시작하기"
order: 1
---

F-Office는 Microsoft Word(`.docx`) 문서를 열고 편집하며, Microsoft Word와 동일한 페이지 나누기와 줄바꿈을 유지한 채 PDF, 페이지 이미지, 브라우저 캔버스로 렌더링합니다. MIT 라이선스로 제공되는 무료 오픈소스 소프트웨어이며 Microsoft 라이선스나 Windows 설치가 필요하지 않습니다.

## CLI 설치

사용 중인 플랫폼이나 패키지 관리자에 맞는 방법을 선택합니다.

### macOS & Linux

```sh
curl -LsSf https://f-office.org/install.sh | sh
```

### Windows (PowerShell)

```powershell
iex (irm https://f-office.org/install.ps1)
```

### Rust (`cargo-binstall` 또는 `cargo`)

```sh
cargo binstall f-office-cli
# 또는 소스에서 직접 빌드:
cargo install f-office-cli
```

## 첫 60초 따라하기

빈 문서를 만들고, 블록 주소를 읽고, PDF와 PNG로 변환한 뒤 문서 구조를 검증합니다.

```sh
# 1. 빈 .docx 파일 생성
foffice new report.docx --page letter

# 2. 문단과 표를 주소와 함께 조회 (p1, t1/r1/c1/p1, ...)
foffice read report.docx

# 3. PDF 또는 페이지 PNG로 렌더링
foffice convert report.docx --to pdf --outdir out
foffice convert report.docx --to png --pages 1 --dpi 144 --outdir out

# 4. OOXML 구조 및 참조 무결성 검증
foffice check report.docx
```

## 연동 방식 선택

| 연동 방식               | 패키지 / 명령어                          | 적합한 용도                                                                    |
| ----------------------- | ---------------------------------------- | ------------------------------------------------------------------------------ |
| **CLI**                 | `foffice`                                | `.docx`를 PDF/PNG로 변환, 스크립트 기반 편집, 시각적 비교(diff), CI 검증       |
| **코딩 에이전트 (MCP)** | `foffice mcp --allow .`                  | Claude Code, Cursor, Codex에 구조화된 Word 읽기·편집·렌더링 도구 제공          |
| **Rust 라이브러리**     | `cargo add f-office`                     | 레이아웃, PDF 내보내기, DOCX 편집 기능을 Rust 서비스에 직접 임베드             |
| **브라우저 & React**    | `@f-office/docs-react`, `@f-office/core` | WebAssembly로 브라우저에서 `.docx` 파일을 로컬 렌더링                          |
| **기능 매트릭스**       | [기능 지원 현황](https://f-office.org/dev/features) | Word 기능, 차트, 수식, 문자 체계별 정확한 지원 여부 확인                       |

## Microsoft Word와 비교 검증

특정 `.docx` 파일이 Windows용 Microsoft Word와 비교해 F-Office에서 어떻게 렌더링되는지 확인하려면 [Fidelity Check](https://f-office.org/check)에 파일을 올려 페이지별 픽셀 단위 비교를 실행하거나, [F-Office Docs](https://f-office.org/docs)에서 브라우저 로컬 렌더링을 직접 체험해 보세요.
