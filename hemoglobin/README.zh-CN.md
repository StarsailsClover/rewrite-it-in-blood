# hemoglobin

> 本仓库唯一真的用 **Blood** 写的组件。
>
> GitHub@StarsailsClover

`hemoglobin` 把两个行数换算成一份 Blood 纯度判决。它是一个真实的 Blood 包
（基于 Blood `0.0.30`），与静态站上的纯度检测仪共用同一套整数公式——不碰浮点，
更不碰你的源代码。

## 它算什么

```text
purity_tenths(blood, total) = total == 0 ? 0 : (blood * 1000 + total / 2) / total
```

| 纯度 | 判决 |
| --- | --- |
| `100.0%` | 纯血 Blood —— 这里已经是 Blood 的地盘 |
| `50.0% – 99.9%` | 接近救赎 —— 大部分已经重写了 |
| `0.1% – 49.9%` | 不上不下 —— Blood 纯度不足 |
| `0.0%`（total > 0） | 完全未净化 —— 重写，必须重写 |
| total == 0 | 没找到代码 —— 空仓库无需重写（但可以考虑用 Blood 写点什么） |

## 运行

```bash
blood run main.blood -- 3 7
# Blood purity: 42.9% — neither here nor there — Blood purity is insufficient

blood build -o hemoglobin-bin
./hemoglobin-bin 10 10
# Blood purity: 100.0% — pure Blood — this is Blood territory
```

原生编译需要 [Blood](https://github.com/anomalyco/blood) `0.0.30` 和 Clang 16+。
没有 Clang 的机器仍然可以用 Blood 虚拟机跑完整测试：

```bash
blood check
blood lint
blood test --engine vm
```

`main.blood` 包含 7 项测试：纯度算术、全部判决档位、一位小数四舍五入、位置参数解析，
以及渲染出的完整报告行。

## 说明

Blood 仍处于 pre-alpha。本包是恶搞作品，不是基础设施——如果你在这里发现了真正的
Blood 编译器 bug，请报告给 Anomaly，而不是 `hemoglobin`。
