# zillion

A small crate for generating names of the nth zillion according to a simplified Conway-Wechsler system:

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

## What?

Quoting from [here](https://kyodaisuu.github.io/illion):

> You can find a name for any zillion from the 10th to the 999th by combining parts from the appropriate columns of the [preceeding] table, and then replacing the final vowel by "illion".

For $N\geq1000$:

> \<...\> extend this system indefinitely by combining these [groups of prefixes] according to the convention that "XilliYilliZillion" (say) denotes the (1,000,000X + 1,000Y + Z)th zillion, using "nillion" for the zeroth "zillion" when this is needed as a placeholder. So for example the million-and-third zillion is a "millinillitrillion".

TL;DR: the nth zillion is defined as $1000^{n+1}$ and its name consists of the corresponding prefixes from the table with "illion" in the end.
