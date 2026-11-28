# Design

## D1. ISO 6709

Формат Apple: `+55.9657+037.3984+189.216/` (знаки, десятичные градусы).
Парсер делит по знакам `+`/`-`, поддерживает отсутствие высоты и отрицательные
значения; при ошибке `GPSCoordinates` остаётся исходной строкой.

## D2. Tags

- `GPS:GPSLatitude`/`GPSLongitude` — DMS-строка, refs — `North/South`,
  `East/West`.
- `GPS:GPSAltitude` — Float, print `«N m Above/Below Sea Level»`;
  `GPSAltitudeRef` — Int 0/1 с print.
- `Composite:GPSPosition` — `lat, lon` без высоты (как у JPEG).
- `QuickTime:CompatibleBrands` — `Value::Array` при >1.

## Risks

- ExifTool для MOV не синтезирует `GPS:*`; это осознанно более удобное
  представление, значения проверяются против `GPSCoordinates`.
