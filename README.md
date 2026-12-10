# zillion

A small crate for generating names of the nth -illion number according to a simplified Conway-Wechsler system:

| **N** | **units**                   | **tens**     | **hundreds**                    |
| ----- | --------------------------- | ------------ | ------------------------------- |
| 1     | un                          | deci         | centi                           |
| 2     | duo                         | viginti      | ducenti                         |
| 3     | tre                         | triginta     | tregenti<sup>[1](#note-1)</sup> |
| 4     | quattuor                    | quadraginta  | quadringenti                    |
| 5     | quin                        | quinquaginta | quingenti                       |
| 6     | sex                         | sexaginta    | sescenti                        |
| 7     | septen                      | septuaginta  | septingenti                     |
| 8     | octo                        | octoginta    | octingenti                      |
| 9     | nove<sup>[2](#note-2)</sup> | nonaginta    | nongenti                        |

1. <a id="note-1"></a> Originally trecenti, but tre + centi (N=103) is the same as trecenti (N=300).
2. <a id="note-2"></a> Originally novem.
