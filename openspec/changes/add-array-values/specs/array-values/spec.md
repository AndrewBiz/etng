# array-values Specification

## Purpose

Сохранение многозначных метаданных без склейки в строку.

## ADDED Requirements

### Requirement: Array model

Система SHALL представлять повторяемые значения как `Value::Array`.

#### Scenario: Repeated IPTC
- **WHEN** два IPTC dataset `Keywords` имеют значения `night` и `street`
- **THEN** значение тега — массив из двух элементов

### Requirement: XMP collections

XMP `rdf:Bag`/`rdf:Seq` MUST сохраняться как массив; `rdf:Alt` MUST оставаться
скалярным.

#### Scenario: Subject Bag
- **WHEN** `dc:subject` содержит Bag из `night`, `city`
- **THEN** JSON содержит `"Subject": ["night","city"]`

### Requirement: Rendering

JSON SHALL выводить массив как JSON-массив; CSV/text — через `, `.

#### Scenario: CSV
- **WHEN** массив `["a","b"]` попадает в CSV
- **THEN** ячейка содержит `a, b` (с quoting при необходимости)

### Requirement: Single value

Одиночное значение Bag/Seq или IPTC dataset SHALL оставаться scalar, как у
exiftool.

#### Scenario: One keyword
- **WHEN** IPTC содержит один `Keywords = night`
- **THEN** JSON содержит `"Keywords": "night"`, не массив
