# hemoglobin

> The only component in this repository that is actually written in **Blood**.
>
> GitHub@StarsailsClover

`hemoglobin` turns two line counts into a Blood purity verdict. It is a real
Blood package (built against Blood `0.0.30`) and shares the exact integer
formula used by the purity meter on the static site — no floating point, no
source code touched.

## What it does

```text
purity_tenths(blood, total) = total == 0 ? 0 : (blood * 1000 + total / 2) / total
```

| Purity | Verdict |
| --- | --- |
| `100.0%` | pure Blood — this is Blood territory |
| `50.0% – 99.9%` | close to redemption — most of it has been rewritten |
| `0.1% – 49.9%` | neither here nor there — Blood purity is insufficient |
| `0.0%` (total > 0) | completely un-purified — rewrite required |
| total == 0 | no code found — empty repos need no rewrite (but consider writing something in Blood) |

## Run it

```bash
blood run main.blood -- 3 7
# Blood purity: 42.9% — neither here nor there — Blood purity is insufficient

blood build -o hemoglobin-bin
./hemoglobin-bin 10 10
# Blood purity: 100.0% — pure Blood — this is Blood territory
```

Native compilation requires [Blood](https://github.com/anomalyco/blood)
`0.0.30` and Clang 16+. On a machine without Clang, the test suite still runs
on Blood's VM:

```bash
blood check
blood lint
blood test --engine vm
```

`main.blood` contains 7 tests: purity arithmetic, all verdict tiers, rounding
to one decimal, positional CLI parsing and the exact rendered report line.

## Note

Blood is pre-alpha. This package is satire, not infrastructure — if you find a
real Blood compiler bug here, report it to Anomaly, not to `hemoglobin`.
