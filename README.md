# edtext

Prosty graficzny edytor tekstu w Rust.

## Uruchomienie

```sh
cargo run
```

Wpisz ścieżkę istniejącego pliku i kliknij **Otwórz**, albo pozostaw puste pole, wpisz nową ścieżkę i kliknij **Zapisz**.

## Struktura

- `src/buffer.rs` — gap buffer z implementacją `egui::TextBuffer` i testami;
- `src/app.rs` — proste GUI, otwieranie i zapisywanie plików;
- `src/lib.rs` — uruchamianie aplikacji.

Edytor wykorzystuje `egui::TextEdit` do obsługi zdarzeń edycji, a `GapBuffer` jako właściwy bufor dokumentu. Podgląd Markdown i wyświetlanie SVG są planowane jako osobne rozszerzenia.

## Testy

```sh
cargo test
```
