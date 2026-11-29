# Proposal

## Why

0.35.0 научился читать ORF EXIF, но XMP/IPTC из TIFF-тегов 700/33723 не
попадали в отчёт: терялись Keywords, By-line, City, CodedCharacterSet и
Collection*.

## What Changes

- Читать TIFF-теги 700 (XMP) и 33723 (IPTC IIM) для всего TIFF-семейства,
  включая ORF.
- Регрессионная проверка на реальном ORF.
