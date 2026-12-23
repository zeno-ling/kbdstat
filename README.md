# kbdstat

键盘"热区"分析器:统计你实际最常用哪些物理键,给出数据驱动的个性化布局微调建议(比如把 Esc 挪到顺手的层、方向键进 home row 层)。

- **非 root**:只读 `/dev/input/event*`,需要 `input` 组权限;Wayland / X11 / TTY 通吃
- **隐私安全**:只记"哪个物理键按了几次",不记时序、顺序、内容——密码不会泄露
- **零第三方依赖**:采集端直接解析 24 字节 `input_event`,不引 evdev crate
- **布局无关**:按 evdev 扫描码统计物理位置,报告时用 QWERTY 位置表映射

## 用法

```sh
# 后台采集(默认每 30 秒原子落盘)
kbdstat run

# 查看报告:Top 15 键、九指负载、左右修饰键平衡、布局建议
kbdstat report
```

数据存在 `~/.local/state/kbdstat/counts.json`。`KBDSTAT_FLUSH_SECS` 可调落盘间隔。

## 建议 = 数据支撑

每条建议都带触发它的数字,例如:

```
· Esc 占 2.3%,已偏高(阈值 2%)——建议挪到 Caps Lock 位置或加到顺手层
· 左 Shift 812 次 vs 右 Shift 43 次:右 Shift 基本闲置
· 方向键占 5.1%,值得放进 home row 层
```

## 已知边界

- 设备发现只在启动时做(每 60 秒重扫);启动后才插上的键盘需重启
- uinput 虚拟键盘同理
- 建议 v1 是启发式(阈值经验值),欢迎按自己的手型调

## 构建

```sh
cargo build --release
```

License: MIT
