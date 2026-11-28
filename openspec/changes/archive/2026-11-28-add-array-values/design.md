# Design

## D1. Model

```rust
enum Value {
    Str(String),
    Int(i64),
    Float(f64),
    Rational { num: i64, den: i64 },
    Bytes(Vec<u8>),
    Array(Vec<Value>),
}
```

`display()` joins elements with `, `; numeric accessors return `None` for
arrays; `is_numeric()` is false.

## D2. IPTC

При повторном dataset с тем же именем/группой:
- первый scalar + второй → `Array([first, second])`;
- последующие → push;
- `print` сбрасывается, потому что он относится к scalar-представлению.

## D3. XMP

`Elem` запоминает тип контейнера:
- `Bag`/`Seq` → `Array` строк;
- `Alt` → scalar (x-default/первая альтернатива) — не массив языковых версий;
- атрибуты и одиночные элементы — scalar.

## D4. Output

- JSON: `["a","b"]` (без print conversion для массива).
- CSV: `a, b` в одной ячейке; writer сам quoting.
- Text: `a, b`.
- Один элемент в Bag/Seq и одиночный IPTC dataset остаются scalar: так делает
  exiftool (`Keywords: "x"`, не `["x"]`). Массив появляется со второго
  значения.

## Risks

- `Value::Array` — публичный API; ftng и другие потребители должны обновить
  exhaustive matches.
- Порядок Bag сохраняется как в XML; XMP Bag формально неупорядочен, но
  стабильный порядок удобнее и совпадает с exiftool.
