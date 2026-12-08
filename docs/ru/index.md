---
slug: ""
title: "Быстрый старт"
description: "Установите F-Office и конвертируйте, проверьте или отредактируйте свой первый документ Microsoft Word (.docx) меньше чем за минуту."
section: "Начало работы"
order: 1
---

F-Office открывает, редактирует и рендерит документы Microsoft Word (`.docx`) в PDF, изображения страниц и холсты в браузере, точно повторяя разбиение на страницы и переносы строк Microsoft Word. Инструмент бесплатен и распространяется с открытым исходным кодом под лицензией MIT; лицензия Microsoft и установка Windows не требуются.

## Установка CLI

Выберите платформу или пакетный менеджер:

### macOS и Linux

```sh
curl -LsSf https://f-office.org/install.sh | sh
```

### Windows (PowerShell)

```powershell
iex (irm https://f-office.org/install.ps1)
```

### Rust (`cargo-binstall` или `cargo`)

```sh
cargo binstall f-office-cli
# или сборка из исходников:
cargo install f-office-cli
```

## Ваши первые 60 секунд

Создайте пустой документ, прочитайте адреса его блоков, конвертируйте в PDF и PNG и проверьте структуру:

```sh
# 1. Создать пустой файл .docx
foffice new report.docx --page letter

# 2. Вывести абзацы и таблицы с их адресами (p1, t1/r1/c1/p1, ...)
foffice read report.docx

# 3. Отрендерить в PDF или постраничные PNG
foffice convert report.docx --to pdf --outdir out
foffice convert report.docx --to png --pages 1 --dpi 144 --outdir out

# 4. Проверить структуру и ссылки OOXML
foffice check report.docx
```

## Выберите способ интеграции

| Интерфейс                    | Пакет / Команда                          | Лучше всего подходит для                                                              |
| ---------------------------- | ---------------------------------------- | ------------------------------------------------------------------------------------- |
| **CLI**                      | `foffice`                                | Конвертации `.docx` в PDF/PNG, скриптовых правок, визуального сравнения, проверок в CI |
| **Агенты для кода (MCP)**    | `foffice mcp --allow .`                  | Передачи Claude Code, Cursor или Codex структурированных инструментов чтения, правки и рендера Word |
| **Библиотека Rust**          | `cargo add f-office`                     | Встраивания вёрстки, экспорта в PDF и редактирования DOCX напрямую в сервисы на Rust  |
| **Браузер и React**          | `@f-office/docs-react`, `@f-office/core` | Локального рендера файлов `.docx` в браузере с помощью WebAssembly                    |
| **Матрица возможностей**     | [Покрытие возможностей](https://f-office.org/dev/features) | Проверки точной поддержки функций Word, диаграмм, формул и систем письменности        |

## Сверка с Microsoft Word

Хотите проверить, как F-Office отображает конкретный файл `.docx` по сравнению с Microsoft Word для Windows? Загрузите его в [Fidelity Check](https://f-office.org/check) для попиксельного сравнения страниц рядом друг с другом или попробуйте локальный рендер прямо в браузере через [F-Office Docs](https://f-office.org/docs).
