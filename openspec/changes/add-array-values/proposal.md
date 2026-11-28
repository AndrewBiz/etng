# Proposal

## Why

etng схлопывает повторяемые IPTC-поля и XMP-массивы (`By-line`, `Creator`,
`Keywords`, `Subject`) в строку через запятую. Это ломает JSON-контракт
exiftool (`[...]`) и не позволяет отличить одно значение с запятой от
нескольких значений.

## What Changes

- В модель добавлен `Value::Array(Vec<Value>)`.
- IPTC parser сохраняет повторяемые dataset как массив, а не склеивает.
- XMP parser сохраняет `rdf:Bag`/`rdf:Seq` как массив; `rdf:Alt` остаётся
  скалярным (языковые альтернативы).
- JSON выводит массивы как JSON-массивы; CSV/text — через `, `.
- Тесты на IPTC, XMP, JSON и CSV.

## Capabilities

### New Capabilities

- `array-values`: многозначные теги сохраняют cardinality.

## Impact

- `crates/etng-core/src/{model,iptc,xmp,json,csv}.rs`
- `CHANGELOG.md`, `README.md`
- ftng при следующем обновлении etng-core должен учесть новый вариант
  `Value::Array`.
