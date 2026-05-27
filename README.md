# IbInputSimulator Rust 版本

## 介绍

IbInputSimulator 是一个用于在 Windows 系统上模拟键盘和鼠标输入的 Rust 库。它提供了统一的 API，支持多种硬件驱动后端实现，从而实现比标准 Windows API (`SendInput`) 更低延迟、更高兼容性的输入模拟。

### 核心特性

- **多后端支持**：支持 SendInput、Logitech、Razer、DD、MouClassInputInjection 五种后端
- **硬件级输入模拟**：通过硬件驱动发送输入，可绕过游戏反作弊等软件的输入检测
- **Rust 惯用 API**：使用 trait、enum、Result 等 Rust 风格设计
- **线程安全**：所有后端实现 `Send + Sync`

### 支持的后端

| 后端 | 描述 | 适用场景 |
|------|------|----------|
| `SendInput` | 标准 Windows API | 通用场景，最稳定 |
| `Logitech` | 罗技游戏软件 / G HUB 驱动 | 罗技鼠标/键盘用户 |
| `Razer` | 雷云 Synapse 驱动 | 雷蛇鼠标/键盘用户 |
| `DD` | DD 虚拟键鼠驱动 | 需要硬件级模拟的用户 |
| `MouClassInputInjection` | 内核驱动注入 | 高级用户，进程级注入 |

### 工作原理

标准 Windows API `SendInput` 会被安全软件和游戏反作弊检测到。通过使用各厂商提供的驱动程序设备（如 Logitech 的 HID 设备、DD 的虚拟驱动等），输入信号看起来像是来自真实的物理设备，从而绕过软件层面的输入拦截。

## 快速开始

### 安装

确保已安装 Rust 工具链（支持 Rust 2021）

### 添加依赖

```toml
[dependencies]
ib-input-simulator = { git = "https://github.com/luo1227/ib-input-simulator.git" }
```

### 基本使用

```rust
use ib_input_simulator::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 创建模拟器（自动选择可用后端）
    let mut sim = InputSimulator::new(SendType::AnyDriver)?;

    // 鼠标移动（绝对坐标）
    sim.mouse_move(32768, 32768, MoveMode::Absolute)?;

    // 鼠标点击
    sim.mouse_click(MouseButton::LEFT)?;

    // 按键按下和释放
    sim.key_down(0x41)?;  // VK_A
    sim.key_up(0x41)?;

    // 带修饰键的组合键（Ctrl+Shift+A）
    sim.key_click(0x41, KeyboardModifiers::LCTRL | KeyboardModifiers::LSHIFT)?;

    // 滚轮滚动
    sim.mouse_wheel(120)?;  // 向前滚动

    Ok(())
}
```

## API 参考

### 初始化

```rust
// 指定后端
let sim = InputSimulator::new(SendType::SendInput)?;

// 自动选择可用后端（优先级：Logitech → Razer → DD → MouClassInputInjection）
let sim = InputSimulator::new(SendType::AnyDriver)?;
```

### SendType 枚举

| 变体 | 说明 |
|------|------|
| `SendType::SendInput` | 标准 Windows SendInput API |
| `SendType::Logitech` | 罗技游戏软件驱动 |
| `SendType::LogitechGHubNew` | 新版罗技 G HUB 驱动 |
| `SendType::Razer` | 雷云 Synapse 3 驱动 |
| `SendType::DD` | DD 虚拟键鼠驱动 |
| `SendType::MouClassInputInjection` | MouClassInputInjection 内核驱动 |
| `SendType::AnyDriver` | 自动选择第一个可用后端 |

### 鼠标操作

```rust
// 鼠标移动
sim.mouse_move(x, y, MoveMode::Absolute)?;  // 绝对坐标（0-65535）
sim.mouse_move(dx, dy, MoveMode::Relative)?; // 相对坐标

// 鼠标点击
sim.mouse_click(MouseButton::LEFT)?;    // 左键
sim.mouse_click(MouseButton::RIGHT)?;   // 右键
sim.mouse_click(MouseButton::MIDDLE)?;  // 中键
sim.mouse_click(MouseButton::XButton1)?; // XButton1
sim.mouse_click(MouseButton::XButton2)?; // XButton2

// 滚轮
sim.mouse_wheel(120)?;   // 向前滚动
sim.mouse_wheel(-120)?;  // 向后滚动
```

### 键盘操作

```rust
// 按键按下和释放
sim.key_down(0x41)?;  // 按下 A 键（VK_A = 0x41）
sim.key_up(0x41)?;    // 释放 A 键

// 组合键（自动处理修饰键按下和释放顺序）
sim.key_click(0x41, KeyboardModifiers::LCTRL)?;       // Ctrl+A
sim.key_click(0x41, KeyboardModifiers::LCTRL | KeyboardModifiers::LSHIFT)?; // Ctrl+Shift+A

// 常用修饰键
KeyboardModifiers::LCTRL   // 左 Ctrl
KeyboardModifiers::LSHIFT  // 左 Shift
KeyboardModifiers::LALT     // 左 Alt
KeyboardModifiers::LWIN     // 左 Win
KeyboardModifiers::RCTRL    // 右 Ctrl
KeyboardModifiers::RSHIFT  // 右 Shift
KeyboardModifiers::RALT     // 右 Alt
KeyboardModifiers::RWIN    // 右 Win
```

### 高级：发送原始 INPUT 数组

```rust
use windows::Win32::UI::Input::KeyboardAndMouse::{INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT};

// 创建自定义 INPUT 数组
let inputs = [INPUT {
    r#type: INPUT_KEYBOARD,
    Anonymous: INPUT_0 {
        ki: KEYBDINPUT {
            wVk: 0x41,
            wScan: 0,
            dwFlags: 0,
            time: 0,
            dwExtraInfo: 0,
        },
    },
}];

sim.send_input(&inputs)?;
```

## 注意事项

1. **后端依赖**：部分后端需要安装对应的驱动程序（如 Logitech 需要罗技游戏软件，DD 需要安装 DD 驱动）
2. **管理员权限**：某些驱动后端可能需要管理员权限
3. **坐标系统**：
   - 绝对坐标模式使用 0-65535 范围（Windows 标准）
   - 相对坐标模式使用像素偏移量
4. **修饰键顺序**：`key_click` 会按照正确的逆序释放修饰键，确保输入状态正确

## 项目结构

```
ib-input-simulator/
├── src/
│   ├── lib.rs           # 公开 API
│   ├── error.rs         # 错误类型
│   ├── types.rs        # 枚举和标志类型
│   ├── backend.rs      # Backend trait 和 VirtualKeyStates
│   ├── send_input.rs   # SendInput 后端
│   ├── logitech.rs     # Logitech 后端
│   ├── razer.rs        # Razer 后端
│   ├── dd.rs           # DD 后端
│   ├── mou_class.rs    # MouClassInputInjection 后端
│   ├── usb.rs          # VK 到 USB HID 用法映射表
│   └── device.rs       # NT 设备目录枚举
└── tests/
    └── api_test.rs     # 单元测试
```

## 参考

- 原始 C++ 项目：[IbInputSimulator](https://github.com/Chaoses-Ib/IbInputSimulator)
- Rust crate：[ib-input-simulator](https://github.com/luo1227/ib-input-simulator)

## 许可证

MIT License
