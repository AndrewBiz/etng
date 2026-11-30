# Design

`©xyz` payload = 4-byte language + ISO 6709 string. Значение передаётся в
существующие `push_apple_gps`/`apple_gps`, поэтому формат GPS совпадает с
Apple Keys. Тег `GPSCoordinates` получает группу `UserData`.
