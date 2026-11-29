# Design

`Tiff::first_bytes(tag)` извлекает значение первого IFD с учётом inline/offset.
`parse_tiff` передаёт 700 в `xmp::parse`, 33723 в `iptc::parse_iim`.
Для ORF используется уже пропатченный заголовок `II*\0`, поэтому смещения
остаются валидными.
